// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Java bindings, through the FFM API (`java.lang.foreign`, Java 22 or
//! later): `<Package>.java`, a class of the package's name that finds the
//! library as the system finds libraries (`System.mapLibraryName`). Java
//! has no JSON of its own: a value that crosses as JSON is its text.

use crate::{Kind, camel, doc_lines, error_name, errors, kind, pascal, variant_list};
use kavach_lower::{Crossing, Export, Library};
use std::fmt::Write;

/// Java's type and FFM's layout of C type `c`.
fn types(c: &str) -> (&'static str, &'static str) {
    match c {
        "int64_t" | "uint64_t" => ("long", "JAVA_LONG"),
        "int32_t" | "uint32_t" => ("int", "JAVA_INT"),
        "int16_t" | "uint16_t" => ("short", "JAVA_SHORT"),
        "int8_t" | "uint8_t" => ("byte", "JAVA_BYTE"),
        "double" => ("double", "JAVA_DOUBLE"),
        "bool" => ("boolean", "JAVA_BOOLEAN"),
        _ => ("MemorySegment", "ADDRESS"),
    }
}

/// Java's type of a parameter or result, as the class offers it.
fn public(c: &Crossing) -> &'static str {
    match kind(c) {
        Kind::Text | Kind::Json => "String",
        Kind::Plain | Kind::Ptr => types(&c.c).0,
    }
}

pub(crate) fn write(lib: &Library) -> String {
    let p = &lib.prefix;
    let class = pascal(p);
    let mut out = format!(
        "// {class}.java: Java bindings of the Kavach library `{p}`, made by\n\
         // `kavach build --lib --bind java` (spec 10.10). Uses the FFM API (Java 22 or later).\n\n\
         import java.lang.foreign.*;\nimport java.lang.invoke.MethodHandle;\n\
         import static java.lang.foreign.ValueLayout.*;\n\n\
         /** The Kavach library `{p}`. */\npublic final class {class} {{\n    private {class}() {{}}\n\n\
         \x20   /** An error a function of `{p}` failed with: variant names it. */\n\
         \x20   public static class KavachException extends RuntimeException {{\n\
         \x20       public final String variant;\n\n\
         \x20       public KavachException(String variant, String message) {{\n\
         \x20           super(message);\n            this.variant = variant;\n        }}\n    }}\n\n\
         \x20   /** A panic in a function that can fail: a bug in the library. */\n\
         \x20   public static final class Panicked extends KavachException {{\n\
         \x20       public Panicked(String variant, String message) {{ super(variant, message); }}\n    }}\n"
    );
    let mut arms = String::new();
    for (name, _) in errors(lib) {
        let _ = write!(
            out,
            "\n    /** `{name}`, an error of `{p}`. */\n\
             \x20   public static final class {name} extends KavachException {{\n\
             \x20       public {name}(String variant, String message) {{ super(variant, message); }}\n    }}\n"
        );
        let _ = writeln!(
            arms,
            "            case \"{name}\" -> new {name}(variant, text);"
        );
    }
    let _ = write!(
        out,
        "\n    private static final Linker LINKER = Linker.nativeLinker();\n\
         \x20   private static final SymbolLookup LIB =\n\
         \x20       SymbolLookup.libraryLookup(System.mapLibraryName(\"{p}\"), Arena.global());\n\n\
         \x20   private static MethodHandle fn(String name, FunctionDescriptor d) {{\n\
         \x20       return LINKER.downcallHandle(LIB.find(name).orElseThrow(), d);\n    }}\n\n\
         \x20   private static final MethodHandle FREE = fn(\"{p}_free\", FunctionDescriptor.ofVoid(ADDRESS));\n\
         \x20   private static final MethodHandle LAST_ERROR = fn(\"{p}_last_error\", FunctionDescriptor.of(ADDRESS));\n\n\
         \x20   /** Text the library gave, as a String; its C copy freed. */\n\
         \x20   private static String take(MemorySegment p) throws Throwable {{\n\
         \x20       try {{\n            return p.reinterpret(Long.MAX_VALUE).getString(0);\n\
         \x20       }} finally {{\n            FREE.invokeExact(p);\n        }}\n    }}\n\n\
         \x20   private static KavachException fail(int code, String kind, String[] variants) throws Throwable {{\n\
         \x20       String text = take((MemorySegment) LAST_ERROR.invokeExact());\n\
         \x20       if (code == -1) return new Panicked(\"Panicked\", text);\n\
         \x20       String variant = code > 0 && code <= variants.length ? variants[code - 1] : kind;\n\
         \x20       return switch (kind) {{\n{arms}            default -> new KavachException(variant, text);\n        }};\n    }}\n"
    );
    for e in &lib.items {
        out.push_str(&function(e));
    }
    out.push_str("}\n");
    out
}

/// Java's value of `name`, a parameter, as C takes it.
fn arg(name: &str, c: &Crossing) -> String {
    match kind(c) {
        Kind::Text | Kind::Json => format!("arena.allocateFrom({name})"),
        Kind::Plain | Kind::Ptr => name.to_string(),
    }
}

/// The value C gave, `v`, as Java's.
fn back(v: &str, c: &Crossing) -> String {
    match kind(c) {
        Kind::Text | Kind::Json => format!("take({v})"),
        Kind::Plain | Kind::Ptr => v.to_string(),
    }
}

fn function(e: &Export) -> String {
    let c = &e.c_name;
    let fails = e.fails.is_some();
    let handle = e.name.to_uppercase();
    let mut layouts: Vec<&str> = e.params.iter().map(|p| types(&p.crossing.c).1).collect();
    if fails && e.ret.is_some() {
        layouts.push("ADDRESS");
    }
    let value = e.ret.as_ref().map(|r| types(&r.c));
    let descriptor = match (fails, value) {
        (true, _) => format!("FunctionDescriptor.of(JAVA_INT{})", lead(&layouts)),
        (false, Some((_, l))) => format!("FunctionDescriptor.of({l}{})", lead(&layouts)),
        (false, None) => format!("FunctionDescriptor.ofVoid({})", layouts.join(", ")),
    };
    let mut out =
        format!("\n    private static final MethodHandle {handle} = fn(\"{c}\", {descriptor});\n");
    let docs = doc_lines(e);
    if !docs.is_empty() {
        let _ = writeln!(out, "\n    /** {} */", docs.join(" "));
    }
    let shown = e.ret.as_ref().map_or("void", public);
    let params: Vec<String> = (e.params.iter())
        .map(|p| format!("{} {}", public(&p.crossing), p.name))
        .collect();
    let _ = writeln!(
        out,
        "    public static {shown} {}({}) {{\n        try (Arena arena = Arena.ofConfined()) {{",
        camel(&e.name),
        params.join(", ")
    );
    let mut args: Vec<String> = (e.params.iter())
        .map(|p| arg(&p.name, &p.crossing))
        .collect();
    let body = "            ";
    if !fails {
        let call = format!("{handle}.invokeExact({})", args.join(", "));
        match (&e.ret, value) {
            (Some(r), Some((t, _))) => {
                let _ = writeln!(out, "{body}{t} r = ({t}) {call};");
                let _ = writeln!(out, "{body}return {};", back("r", r));
            }
            _ => {
                let _ = writeln!(out, "{body}{call};");
            }
        }
    } else {
        if let Some((_, l)) = value {
            let _ = writeln!(out, "{body}MemorySegment result = arena.allocate({l});");
            args.push("result".into());
        }
        let _ = writeln!(
            out,
            "{body}int code = (int) {handle}.invokeExact({});",
            args.join(", ")
        );
        let _ = writeln!(
            out,
            "{body}if (code != 0) throw fail(code, \"{}\", new String[] {{{}}});",
            error_name(e),
            variant_list(e)
        );
        if let (Some(r), Some((_, l))) = (&e.ret, value) {
            let _ = writeln!(
                out,
                "{body}return {};",
                back(&format!("result.get({l}, 0)"), r)
            );
        }
    }
    out.push_str(
        "        } catch (RuntimeException | Error e) {\n            throw e;\n        } catch (Throwable t) {\n\
         \x20           throw new IllegalStateException(t);\n        }\n    }\n",
    );
    out
}

/// `, a, b` for layouts after a result's.
fn lead(layouts: &[&str]) -> String {
    layouts.iter().map(|l| format!(", {l}")).collect()
}
