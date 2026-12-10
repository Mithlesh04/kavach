// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! C# bindings, through `DllImport`: `<Package>.cs`, a static class of
//! the package's name in the namespace `Kavach`. JSON crosses through
//! `System.Text.Json`, which .NET ships with. A record by value is a
//! `struct` laid out as C's (`LayoutKind.Sequential`).

use crate::{Kind, doc_lines, error_name, errors, kind, pascal, record_name, variant_list};
use kavach_lower::{Crossing, Export, Library};
use std::fmt::Write;

/// C#'s type of C type `c`, as the import declares it.
fn native(c: &str) -> &'static str {
    match c {
        "int64_t" => "long",
        "int32_t" => "int",
        "int16_t" => "short",
        "int8_t" => "sbyte",
        "uint64_t" => "ulong",
        "uint32_t" => "uint",
        "uint16_t" => "ushort",
        "uint8_t" => "byte",
        "double" => "double",
        "float" => "float",
        "bool" => "bool",
        "const char*" => "byte[]",
        _ => "IntPtr",
    }
}

/// C#'s type of a parameter or result, as the import declares it.
fn native_of(c: &Crossing) -> String {
    match c.record {
        true => c.kavach.clone(),
        false => native(&c.c).into(),
    }
}

/// C#'s type of a parameter or result, as the class offers it.
fn public(c: &Crossing, out: bool) -> String {
    match kind(c) {
        Kind::Json if out => "JsonNode?".into(),
        Kind::Json => "object?".into(),
        Kind::Text => "string".into(),
        Kind::Plain | Kind::Ptr | Kind::Record => native_of(c),
    }
}

/// `bool` crosses as one byte, as C's does.
fn marshal(c: &str) -> &'static str {
    if c == "bool" {
        "[MarshalAs(UnmanagedType.U1)] "
    } else {
        ""
    }
}

pub(crate) fn write(lib: &Library) -> String {
    let p = &lib.prefix;
    let class = pascal(p);
    let mut out = format!(
        "// {class}.cs: C# bindings of the Kavach library `{p}`, made by\n\
         // `kavach build --lib --bind csharp` (spec 10.10). Uses DllImport only.\n\
         #nullable enable\nusing System;\nusing System.Runtime.InteropServices;\nusing System.Text;\n\
         using System.Text.Json;\nusing System.Text.Json.Nodes;\n\n\
         namespace Kavach\n{{\n\
         \x20   /// <summary>The Kavach library `{p}`.</summary>\n\
         \x20   public static class {class}\n    {{\n\
         \x20       /// <summary>An error a function of `{p}` failed with: Variant names it.</summary>\n\
         \x20       public class KavachException : Exception\n        {{\n\
         \x20           public string Variant {{ get; }}\n\
         \x20           public KavachException(string variant, string message) : base(message) {{ Variant = variant; }}\n        }}\n\n\
         \x20       /// <summary>A panic in a function that can fail: a bug in the library.</summary>\n\
         \x20       public sealed class Panicked : KavachException\n        {{\n\
         \x20           public Panicked(string variant, string message) : base(variant, message) {{ }}\n        }}\n"
    );
    for st in &lib.structs {
        let _ = write!(
            out,
            "\n        /// <summary>The Kavach record `{0}`, as C lays it out.</summary>\n\
             \x20       [StructLayout(LayoutKind.Sequential)]\n        public struct {0}\n        {{\n",
            st.name
        );
        for f in &st.fields {
            let ty = match f.record {
                true => record_name(&lib.structs, &f.c),
                false => native(&f.c),
            };
            let _ = writeln!(
                out,
                "            {}public {ty} {};",
                marshal(&f.c),
                pascal(&f.name)
            );
        }
        out.push_str("        }\n");
    }
    let mut arms = String::new();
    for (name, _) in errors(lib) {
        let _ = write!(
            out,
            "\n        /// <summary>`{name}`, an error of `{p}`.</summary>\n\
             \x20       public sealed class {name} : KavachException\n        {{\n\
             \x20           public {name}(string variant, string message) : base(variant, message) {{ }}\n        }}\n"
        );
        let _ = write!(arms, "\"{name}\" => new {name}(variant, text), ");
    }
    let _ = write!(
        out,
        "\n        const string Lib = \"{p}\";\n\n\
         \x20       [DllImport(Lib)] static extern void {p}_free(IntPtr text);\n\
         \x20       [DllImport(Lib)] static extern IntPtr {p}_last_error();\n\n\
         \x20       static byte[] In(string s) => Encoding.UTF8.GetBytes(s + \"\\0\");\n\n\
         \x20       static string Take(IntPtr p)\n        {{\n\
         \x20           try {{ return Marshal.PtrToStringUTF8(p) ?? \"\"; }} finally {{ {p}_free(p); }}\n        }}\n\n\
         \x20       static Exception Fail(int code, string kind, string[] variants)\n        {{\n\
         \x20           string text = Take({p}_last_error());\n\
         \x20           if (code == -1) return new Panicked(\"Panicked\", text);\n\
         \x20           string variant = code > 0 && code <= variants.Length ? variants[code - 1] : kind;\n\
         \x20           return kind switch {{ {arms}_ => new KavachException(variant, text) }};\n        }}\n"
    );
    for e in &lib.items {
        out.push_str(&function(e));
    }
    out.push_str("    }\n}\n");
    out
}

/// C#'s value of `name`, a parameter, as C takes it.
fn arg(name: &str, c: &Crossing) -> String {
    match kind(c) {
        Kind::Text => format!("In({name})"),
        Kind::Json => format!("In(JsonSerializer.Serialize({name}))"),
        Kind::Plain | Kind::Ptr | Kind::Record => name.to_string(),
    }
}

/// The value C gave, `v`, as C#'s.
fn back(v: &str, c: &Crossing) -> String {
    match kind(c) {
        Kind::Text => format!("Take({v})"),
        Kind::Json => format!("JsonNode.Parse(Take({v}))"),
        Kind::Plain | Kind::Ptr | Kind::Record => v.to_string(),
    }
}

fn function(e: &Export) -> String {
    let c = &e.c_name;
    let fails = e.fails.is_some();
    let mut natives: Vec<String> = (e.params.iter())
        .map(|p| {
            format!(
                "{}{} {}",
                marshal(&p.crossing.c),
                native_of(&p.crossing),
                p.name
            )
        })
        .collect();
    if fails && let Some(r) = &e.ret {
        natives.push(format!("{}out {} result", marshal(&r.c), native_of(r)));
    }
    let value = e.ret.as_ref().map_or("void".into(), native_of);
    let (ret, ret_mark) = if fails {
        ("int".into(), "")
    } else if value == "bool" {
        (value, "[return: MarshalAs(UnmanagedType.U1)] ")
    } else {
        (value, "")
    };
    let mut out = format!(
        "\n        [DllImport(Lib)] {ret_mark}static extern {ret} {c}({});\n",
        natives.join(", ")
    );
    let docs = doc_lines(e);
    if !docs.is_empty() {
        let _ = writeln!(out, "        /// <summary>{}</summary>", docs.join(" "));
    }
    let shown = e
        .ret
        .as_ref()
        .map_or("void".to_string(), |r| public(r, true));
    let params: Vec<String> = (e.params.iter())
        .map(|p| format!("{} {}", public(&p.crossing, false), p.name))
        .collect();
    let _ = writeln!(
        out,
        "        public static {shown} {}({})\n        {{",
        pascal(&e.name),
        params.join(", ")
    );
    let mut args: Vec<String> = (e.params.iter())
        .map(|p| arg(&p.name, &p.crossing))
        .collect();
    if !fails {
        let call = format!("{c}({})", args.join(", "));
        match &e.ret {
            Some(r) => {
                let _ = writeln!(out, "            return {};", back(&call, r));
            }
            None => {
                let _ = writeln!(out, "            {call};");
            }
        }
        out.push_str("        }\n");
        return out;
    }
    if e.ret.is_some() {
        args.push("out var result".into());
    }
    let _ = writeln!(out, "            int code = {c}({});", args.join(", "));
    let _ = writeln!(
        out,
        "            if (code != 0) throw Fail(code, \"{}\", new string[] {{ {} }});",
        error_name(e),
        variant_list(e)
    );
    if let Some(r) = &e.ret {
        let _ = writeln!(out, "            return {};", back("result", r));
    }
    out.push_str("        }\n");
    out
}
