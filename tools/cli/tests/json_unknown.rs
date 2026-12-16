// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! What each reader of JSON does with a field's own name, an unknown field
//! and a second name (spec 2.12, *Unknown fields*, decision 0306), for each
//! choice of `JsonUnknown` and each kind of field. One program reads every
//! combination, with the interpreter and as native code.

use std::path::Path;
use std::process::Command;

/// A kind of field: its name, the type read, and the JSON, where `@` is
/// the object that has the field.
const KINDS: [(&str, &str, &str); 14] = [
    ("optional", "Optional", "@"),
    ("default", "Default", "@"),
    ("required", "Required", "@"),
    ("nested", "Nested", r#"{"it": @}"#),
    ("nested optional", "NestedOptional", r#"{"it": @}"#),
    ("list", "Listed", r#"{"it": [{"userId": 1}, @]}"#),
    ("dict", "Dict", r#"{"it": {"a": @}}"#),
    ("generic", "Page<Optional>", r#"{"it": @}"#),
    ("variant", "Event", r#"{"Seen": @}"#),
    ("union", "Either", r#"{"it": @}"#),
    ("required in a union", "EitherRequired", r#"{"it": @}"#),
    ("only", "Optional only user_id", "@"),
    ("partial", "partial Required", "@"),
    ("several names", "Several", "@"),
];

const TYPES: &str = r#"use std.http
use std.json

type Optional json camel {
    user_id?: Int
    note?: String
}

type Default json camel {
    user_id: Int = 5
    note?: String
}

type Required json camel {
    user_id: Int
    note?: String
}

type Several {
    user_id: Int? as "userId" | "uid"
    note?: String
}

type Nested {
    it: Optional
}

type NestedOptional {
    it?: Optional
}

type Listed {
    it: [Optional]
}

type Dict {
    it: {String: Optional}
}

type Page<T> {
    it: T
}

type Event = Seen(user_id: Int? as "userId", note: String?) | Closed

type Other {
    title?: String
}

type Either {
    it: Other | Optional
}

type EitherRequired {
    it: Other | Required
}

/// What `e` says, a word for each problem.
fn said(e: JsonError) -> String {
    match e {
        JsonError.Invalid(problems) => problems.map(p => word(p.expected)).join("+"),
        _ => `{e}`,
    }
}

fn word(want: String) -> String {
    if want.contains("to read both") {
        return "own"
    }
    if want.starts_with("no field") {
        return "refused"
    }
    if want.starts_with("one value for") {
        return "twice"
    }
    if want.starts_with("a field") {
        return "missing"
    }
    if want.starts_with("one of") {
        return "one of"
    }
    want
}

fn result<T>(read: fn() -> T ! JsonError) -> String {
    match read() {
        ok(_) => "read",
        err(e) => said(e),
    }
}

/// The items of `text` in an array, one at a time.
fn item<T>(text: String, unknown: JsonUnknown) -> Int ! JsonError {
    let n = 0
    for _ in try json.items<T>([`[{text}]`.bytes()], unknown: unknown) {
        n += 1
    }
    n
}

fn every<T>(what: String, text: String) ! JsonError {
    const r = Request(method: "POST", path: "/", headers: [], body: text.bytes())
    const j = try json.parse(text)
    const row = j.object() ?? {:}
    print(`{what}|decode|CheckNames|{result(() => try json.decode<T>(text))}`)
    print(`{what}|decode_value|CheckNames|{result(() => try json.decode_value<T>(j))}`)
    print(`{what}|decode_fields|CheckNames|{result(() => try json.decode_fields<T>(row.keys(), row.values()))}`)
    print(`{what}|read_json|CheckNames|{result(() => try http.read_json<T>(r))}`)
    for unknown in [JsonUnknown.CheckNames, JsonUnknown.Ignore, JsonUnknown.Refuse] {
        print(`{what}|decode|{unknown}|{result(() => try json.decode<T>(text, unknown: unknown))}`)
        print(`{what}|decode_value|{unknown}|{result(() => try json.decode_value<T>(j, unknown: unknown))}`)
        print(`{what}|decode_fields|{unknown}|{result(() => try json.decode_fields<T>(row.keys(), row.values(), unknown: unknown))}`)
        print(`{what}|items|{unknown}|{result(() => try item<T>(text, unknown))}`)
    }
}

/// A row of texts refuses, as a CSV does.
fn texts<T>(what: String, names: [String]) {
    let ones: [String?] = []
    for _ in names {
        ones.push("1")
    }
    print(`{what}|decode_texts|Refuse|{result(() => try json.decode_texts<T>(names, ones))}`)
}

"#;

/// The objects read, with their names for `wanted`.
const DATA: [(&str, &[&str]); 5] = [
    ("own", &["user_id"]),
    ("json", &["userId"]),
    ("extra", &["userId", "more"]),
    ("both", &["userId", "user_id"]),
    ("second", &["userId", "uid"]),
];

/// What a reader says of `data` in a field of `kind`, given `choice`.
fn wanted(kind: &str, data: &str, choice: &str) -> &'static str {
    let required = kind.starts_with("required");
    let union = kind.ends_with("union");
    match (data, choice) {
        ("json", _) => "read",
        // Two names at once are never read, whatever the choice.
        ("second", _) if kind == "several names" => "twice",
        ("own", "CheckNames") => "own",
        // The other member fits, with the field skipped.
        ("own", "Ignore") if required && !union => "missing",
        (_, "Refuse") if union => "one of",
        ("own", "Refuse") if required => "refused+missing",
        (_, "Refuse") => "refused",
        _ => "read",
    }
}

#[test]
fn every_reader_does_what_the_choice_says() {
    let mut program = format!("{TYPES}fn main() ! JsonError {{\n");
    for (kind, ty, json) in KINDS {
        let rows = DATA.map(|(data, names)| {
            let fields: Vec<String> = names.iter().map(|n| format!("\"{n}\": 1")).collect();
            let text = json.replace('@', &format!("{{{}}}", fields.join(", ")));
            let text = text.replace('{', "\\{");
            format!("(\"{kind}|{data}\", {names:?}, `{text}`)")
        });
        program += &format!("    for (what, names, text) in [{}] {{\n", rows.join(", "));
        program += &format!("        try every<{ty}>(what, text)\n");
        if ["optional", "default", "required", "several names"].contains(&kind) {
            program += &format!("        texts<{ty}>(what, names)\n");
        }
        program += "    }\n";
    }
    program += "}\n";
    let file = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-json-unknown-{}.kav", std::process::id()));
    std::fs::write(&file, program).unwrap();
    for native in [false, true] {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_kavach"));
        cmd.arg("run");
        if native {
            cmd.arg("--native").env("KAVACH_CHECK_LEAKS", "1");
        }
        let out = cmd.arg(&file).output().unwrap();
        let printed = String::from_utf8_lossy(&out.stdout);
        let errors = String::from_utf8_lossy(&out.stderr);
        assert!(out.status.success(), "native: {native}: {printed}{errors}");
        let mut wrong = Vec::new();
        for line in printed.lines() {
            let parts: Vec<&str> = line.split('|').collect();
            let [kind, data, _, choice, said] = parts[..] else {
                panic!("native: {native}: {line}");
            };
            let want = wanted(kind, data, choice);
            if said != want {
                wrong.push(format!("{line}, wanted {want}"));
            }
        }
        assert!(wrong.is_empty(), "native: {native}:\n{}", wrong.join("\n"));
        // 16 lines for each kind and object, and the 20 rows of texts.
        assert_eq!(printed.lines().count(), KINDS.len() * DATA.len() * 16 + 20);
    }
    let _ = std::fs::remove_file(&file);
}
