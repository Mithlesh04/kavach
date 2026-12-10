// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Java bindings, through the FFM API (`java.lang.foreign`, Java 22 or
//! later): `<Package>.java`, a class of the package's name that finds the
//! library as the system finds libraries (`System.mapLibraryName`). Java
//! has no JSON of its own: a value that crosses as JSON is its text. A
//! record by value is a Java `record` with its C struct's layout.

use crate::{Kind, camel, doc_lines, error_name, errors, kind, pascal, record_name, variant_list};
use kavach_lower::CStruct;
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
        "float" => ("float", "JAVA_FLOAT"),
        "bool" => ("boolean", "JAVA_BOOLEAN"),
        _ => ("MemorySegment", "ADDRESS"),
    }
}

/// Java's type and FFM's layout of a parameter or result, as C has it.
fn types_of(c: &Crossing) -> (String, String) {
    match c.record {
        true => ("MemorySegment".into(), format!("{}.LAYOUT", c.kavach)),
        false => {
            let (t, l) = types(&c.c);
            (t.into(), l.into())
        }
    }
}

/// Java's type of a parameter or result, as the class offers it.
fn public(c: &Crossing) -> String {
    match kind(c) {
        Kind::Text | Kind::Json => "String".into(),
        Kind::Record => c.kavach.clone(),
        Kind::Plain | Kind::Ptr => types(&c.c).0.into(),
    }
}

/// The `record` of struct `st`: its layout, reading it from C memory
/// (`of`) and writing it there (`put`, `toSegment`).
fn record(st: &CStruct, structs: &[CStruct]) -> String {
    let (mut comps, mut layout, mut reads, mut writes) = (vec![], vec![], vec![], vec![]);
    let mut end = 0;
    for f in &st.fields {
        if f.offset > end {
            layout.push(format!("MemoryLayout.paddingLayout({})", f.offset - end));
        }
        let at = format!("at + {}", f.offset);
        if f.record {
            let inner = record_name(structs, &f.c);
            let size = structs
                .iter()
                .find(|s| s.c_name == f.c)
                .map_or(0, |s| s.size);
            end = f.offset + size;
            comps.push(format!("{inner} {}", f.name));
            layout.push(format!("{inner}.LAYOUT.withName(\"{}\")", f.name));
            reads.push(format!("{inner}.of(s, {at})"));
            writes.push(format!("{}.put(s, {at});", f.name));
        } else {
            let (t, l) = types(&f.c);
            end = f.offset + size(&f.c);
            comps.push(format!("{t} {}", f.name));
            layout.push(format!("{l}.withName(\"{}\")", f.name));
            reads.push(format!("s.get({l}, {at})"));
            writes.push(format!("s.set({l}, {at}, {});", f.name));
        }
    }
    if st.size > end {
        layout.push(format!("MemoryLayout.paddingLayout({})", st.size - end));
    }
    let n = &st.name;
    format!(
        "\n    /** The Kavach record `{n}`, as C lays it out. */\n\
         \x20   public record {n}({}) {{\n\
         \x20       static final StructLayout LAYOUT = MemoryLayout.structLayout({});\n\n\
         \x20       static {n} of(MemorySegment s, long at) {{\n            return new {n}({});\n        }}\n\n\
         \x20       void put(MemorySegment s, long at) {{\n            {}\n        }}\n\n\
         \x20       MemorySegment toSegment(Arena arena) {{\n\
         \x20           MemorySegment s = arena.allocate(LAYOUT);\n            put(s, 0);\n            return s;\n        }}\n    }}\n",
        comps.join(", "),
        layout.join(", "),
        reads.join(", "),
        writes.join("\n            ")
    )
}

/// The size of C number type `c`.
fn size(c: &str) -> u64 {
    match c {
        "int64_t" | "uint64_t" | "double" => 8,
        "int32_t" | "uint32_t" | "float" => 4,
        "int16_t" | "uint16_t" => 2,
        _ => 1,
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
    for st in &lib.structs {
        out.push_str(&record(st, &lib.structs));
    }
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
        Kind::Record => format!("{name}.toSegment(arena)"),
        Kind::Plain | Kind::Ptr => name.to_string(),
    }
}

/// The value C gave, `v`, as Java's.
fn back(v: &str, c: &Crossing) -> String {
    match kind(c) {
        Kind::Text | Kind::Json => format!("take({v})"),
        Kind::Record => format!("{}.of({v}, 0)", c.kavach),
        Kind::Plain | Kind::Ptr => v.to_string(),
    }
}

fn function(e: &Export) -> String {
    let c = &e.c_name;
    let fails = e.fails.is_some();
    let handle = e.name.to_uppercase();
    let mut layouts: Vec<String> = e.params.iter().map(|p| types_of(&p.crossing).1).collect();
    if fails && e.ret.is_some() {
        layouts.push("ADDRESS".into());
    }
    let value = e.ret.as_ref().map(types_of);
    let descriptor = match (fails, &value) {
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
    let shown = e.ret.as_ref().map_or("void".into(), public);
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
        if e.ret.as_ref().is_some_and(|r| r.record) {
            // A struct result goes in memory the handle's allocator gives.
            args.insert(0, "(SegmentAllocator) arena".into());
        }
        let call = format!("{handle}.invokeExact({})", args.join(", "));
        match (&e.ret, &value) {
            (Some(r), Some((t, _))) => {
                let _ = writeln!(out, "{body}{t} r = ({t}) {call};");
                let _ = writeln!(out, "{body}return {};", back("r", r));
            }
            _ => {
                let _ = writeln!(out, "{body}{call};");
            }
        }
    } else {
        if let Some((_, l)) = &value {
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
        if let (Some(r), Some((_, l))) = (&e.ret, &value) {
            let got = match r.record {
                true => "result".to_string(),
                false => format!("result.get({l}, 0)"),
            };
            let _ = writeln!(out, "{body}return {};", back(&got, r));
        }
    }
    out.push_str(
        "        } catch (RuntimeException | Error e) {\n            throw e;\n        } catch (Throwable t) {\n\
         \x20           throw new IllegalStateException(t);\n        }\n    }\n",
    );
    out
}

/// `, a, b` for layouts after a result's.
fn lead(layouts: &[String]) -> String {
    layouts.iter().map(|l| format!(", {l}")).collect()
}
