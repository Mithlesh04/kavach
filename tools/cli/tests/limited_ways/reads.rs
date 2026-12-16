// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The ways of `limited_ways.rs` to read a number from outside. Each
//! gives a `$N` from the text `s`, or fails; `_path` is a file it may write.

/// A read: its name, its declarations and what gives the number.
pub type Read = (&'static str, &'static str, &'static str);

/// A type, and texts with whether it holds them.
pub struct Case {
    pub ty: &'static str,
    pub texts: &'static [(&'static str, bool)],
}

pub const CASES: &[Case] = &[
    Case {
        ty: "Int<range: 0..=100>",
        texts: &[("0", true), ("100", true), ("101", false), ("-1", false)],
    },
    Case {
        ty: "UInt<bits: 12>",
        texts: &[("4095", true), ("4096", false), ("-1", false)],
    },
    Case {
        ty: "Int<bits: 100>",
        texts: &[
            ("633825300114114700748351602687", true),
            ("633825300114114700748351602688", false),
        ],
    },
    Case {
        ty: "Int8",
        texts: &[("127", true), ("128", false)],
    },
    Case {
        ty: "Decimal<digits: 6, places: 2>",
        texts: &[
            ("9999.99", true),
            ("-0.5", true),
            ("19.999", false),
            ("10000", false),
        ],
    },
];

pub const READS: &[Read] = &[
    ("json.decode", "", "try json.decode<$N>(s)"),
    ("a list", "", "(try json.decode<[$N]>(`[{s}]`))[0]"),
    (
        "a dict",
        "",
        "(try json.decode<{String: $N}>(`\\{\"k\": {s}}`))[\"k\"] ?? 0",
    ),
    ("an optional", "", "(try json.decode<$N?>(s)) ?? 0"),
    (
        "a record",
        "type R$i { n: $N }",
        "(try json.decode<R$i>(`\\{\"n\": {s}}`)).n",
    ),
    (
        "an optional field",
        "type R$i { n: $N? }",
        "(try json.decode<R$i>(`\\{\"n\": {s}}`)).n ?? 0",
    ),
    (
        "a list of records",
        "type R$i { n: $N }",
        "(try json.decode<[R$i]>(`[\\{\"n\": {s}}]`))[0].n",
    ),
    (
        "a generic record",
        "type R$i<T> { n: T }",
        "(try json.decode<R$i<$N>>(`\\{\"n\": {s}}`)).n",
    ),
    (
        "decode_value",
        "",
        "try json.decode_value<$N>(try json.decode<Json>(s))",
    ),
    (
        "items",
        "",
        "{ let got: $N = 0\n for n in try json.items<$N>([`[{s}]`.bytes()]) { got = n }\n got }",
    ),
    (
        "decode_fields",
        "type R$i { n: $N }",
        "(try json.decode_fields<R$i>([\"n\"], [try json.decode<Json>(s)])).n",
    ),
    (
        "a generic function",
        "fn r$i<T>(s: String) -> T ! JsonError { try json.decode<T>(s) }",
        "try r$i<$N>(s)",
    ),
    (
        "a generic function, a list",
        "fn r$i<T>(s: String) -> [T] ! JsonError { try json.decode<[T]>(`[{s}]`) }",
        "(try r$i<$N>(s))[0]",
    ),
    (
        "a generic function given a record",
        "type R$i { n: $N }\nfn r$i<T>(s: String) -> T ! JsonError { try json.decode<T>(s) }",
        "(try r$i<R$i>(`\\{\"n\": {s}}`)).n",
    ),
    (
        "a generic function given a list",
        "fn r$i<T>(s: String) -> T ! JsonError { try json.decode<T>(s) }",
        "(try r$i<[$N]>(`[{s}]`))[0]",
    ),
    (
        "a generic function in another",
        "type R$i { n: $N }\nfn q$i<T>(s: String) -> T ! JsonError { try json.decode<T>(s) }\nfn r$i<T>(s: String) -> T ! JsonError { try q$i<T>(s) }",
        "(try r$i<R$i>(`\\{\"n\": {s}}`)).n",
    ),
    (
        "a generic function in another, a list",
        "type R$i { n: $N }\nfn q$i<T>(s: String) -> T ! JsonError { try json.decode<T>(s) }\nfn r$i<T>(s: String) -> [T] ! JsonError { try q$i<[T]>(s) }",
        "(try r$i<R$i>(`[\\{\"n\": {s}}]`))[0].n",
    ),
    (
        "a generic type's method",
        "type R$i { n: $N }\ntype Q$i<T> { k: T\n fn read(self, s: String) -> T ! JsonError { try json.decode<T>(s) } }",
        "(try Q$i(k: R$i(n: 0)).read(`\\{\"n\": {s}}`)).n",
    ),
    (
        "a generic type's method through an interface",
        "type R$i { n: $N }\ninterface I$i { fn read(self, s: String) -> String ! JsonError }\ntype Q$i<T>: I$i { k: T\n fn read(self, s: String) -> String ! JsonError { const v = try json.decode<T>(s)\n json.stringify(v) } }\nfn via$i(x: I$i, s: String) -> String ! JsonError { try x.read(s) }",
        "(try json.decode<R$i>(try via$i(Q$i(k: R$i(n: 0)), `\\{\"n\": {s}}`))).n",
    ),
    (
        "a generic function as a value",
        "type R$i { n: $N }\nfn r$i<T>(s: String) -> T ! JsonError { try json.decode<T>(s) }",
        "{ const f: fn(String) -> R$i ! JsonError = r$i\n (try f(`\\{\"n\": {s}}`)).n }",
    ),
    (
        "a CSV text",
        "type R$i { who: String\n n: $N }",
        "(try table.parse_csv<R$i>(`who,n\\nAnna,{s}\\n`))[0].n",
    ),
    (
        "a CSV text, an optional",
        "type R$i { who: String\n n: $N? }",
        "(try table.parse_csv<R$i>(`who,n\\nAnna,{s}\\n`))[0].n ?? 0",
    ),
    (
        "a CSV file",
        "type R$i { who: String\n n: $N }",
        "{ try fs.write_text(_path, `who,n\\nAnna,{s}\\n`)\n (try table.read_csv<R$i>(_path))[0].n }",
    ),
];

/// The case's name and its program, given a read's number and a text.
pub fn program(case: &Case) -> (String, String) {
    let mut src = "use std.cli\nuse std.fs\nuse std.json\nuse std.table\n".to_string();
    for (i, (_, with, gives)) in READS.iter().enumerate() {
        let text = format!(
            "{with}\nfn f$i(s: String, _path: String) -> $N ! Error uses Fs {{ {gives} }}\n"
        );
        src += &text.replace("$N", case.ty).replace("$i", &i.to_string());
    }
    src += "fn main() uses Fs, Console {\n    const given = cli.args()\n";
    for i in 0..READS.len() {
        src += &format!(
            "    match f{i}(given[0], given[1]) {{ ok(n) => print(n), err(_) => print(\"refused\") }}\n"
        );
    }
    src += "}\n";
    let name = case
        .ty
        .chars()
        .filter(char::is_ascii_alphanumeric)
        .collect();
    (name, src)
}
