// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Dicts, tuples and JSON names in `ask<T>` (spec 8.4, 2.12): dicts and
//! tuples travel in a wire shape of their own, and the program sees only
//! the dict or the tuple. End to
//! end against a fake server on this machine (`KAVACH_AI_URL`): no real
//! API is called. Each test runs with the interpreter and as native code.

mod ai_fake;

use ai_fake::{MODES, answer, fake_server, run};

/// Runs `program` against answers `answers`: what it printed, and the
/// bodies of the requests it sent.
fn asked(program: &str, answers: &[&str], native: bool) -> (String, Vec<String>) {
    let replies = answers.iter().map(|a| answer(a, "end_turn")).collect();
    let (url, server) = fake_server(replies);
    let out = run(program, &url, "ANTHROPIC_API_KEY", native);
    (out, server.join().unwrap())
}

#[test]
fn a_dict_travels_as_key_value_records() {
    let program = "fn main() {
    const stock = ask<{String: Int}>(\"How many are left?\") catch e => {
        print(`failed: {e}`)
        return
    }
    print(stock[\"pen\"] ?? 0)
    print(stock.len())
}
";
    let a = r#"{"value":[{"key":"pen","value":3},{"key":"ink","value":1}]}"#;
    for native in MODES {
        let (out, sent) = asked(program, &[a], native);
        assert_eq!(out, "3\n2\n", "native: {native}");
        // The first try writes the type into the prompt (decision 0057).
        let short = r#"{\"value\": [{\"key\": string, \"value\": int}, "#;
        assert!(sent[0].contains(short), "native: {native}: {}", sent[0]);
    }
}

#[test]
fn a_dict_in_a_record_comes_back_with_its_keys() {
    let program = "type Shelves {
    names: {Int: String}
    total: Int
}

fn main() {
    const s = ask<Shelves>(\"Name the shelves.\") catch e => {
        print(`failed: {e}`)
        return
    }
    print(s.names[2] ?? \"?\")
    print(s.total)
}
";
    let a = r#"{"names":[{"key":1,"value":"pens"},{"key":2,"value":"ink"}],"total":2}"#;
    for native in MODES {
        let (out, _) = asked(program, &[a], native);
        assert_eq!(out, "ink\n2\n", "native: {native}");
    }
}

#[test]
fn a_tuple_travels_as_a_record_named_by_position() {
    let program = "fn main() {
    const t = ask<(String, Int)>(\"Which item, and how many?\") catch e => {
        print(`failed: {e}`)
        return
    }
    print(t.0)
    print(t.1)
}
";
    let a = r#"{"value":{"0":"pen","1":3}}"#;
    for native in MODES {
        let (out, sent) = asked(program, &[a], native);
        assert_eq!(out, "pen\n3\n", "native: {native}");
        let short = r#"{\"value\": {\"0\": string, \"1\": int}}"#;
        assert!(sent[0].contains(short), "native: {native}: {}", sent[0]);
    }
}

#[test]
fn a_key_given_twice_is_asked_again() {
    let program = "fn main() {
    const stock = ask<{String: Int}>(\"How many are left?\") catch e => {
        print(`failed: {e}`)
        return
    }
    print(stock[\"pen\"] ?? 0)
}
";
    let twice = r#"{"value":[{"key":"pen","value":3},{"key":"pen","value":4}]}"#;
    let once = r#"{"value":[{"key":"pen","value":4}]}"#;
    for native in MODES {
        let (out, sent) = asked(program, &[twice, once], native);
        assert_eq!(out, "4\n", "native: {native}");
        assert_eq!(sent.len(), 2, "native: {native}");
        // Asked again, held to the schema: a dict's entries are closed.
        let entry = r#""items":{"type":"object","properties":{"key":{"type":"string"},"value":{"type":"integer"}},"required":["key","value"],"additionalProperties":false}"#;
        assert!(sent[1].contains(entry), "native: {native}: {}", sent[1]);
        assert!(!sent[1].contains("$wire"), "native: {native}: {}", sent[1]);
        let (out, _) = asked(program, &[twice, twice, twice], native);
        assert!(
            out.starts_with("failed: InvalidOutput("),
            "native: {native}: {out}"
        );
    }
}

#[test]
fn a_number_past_its_limits_is_asked_again() {
    let program = "type Rating {
    stars: Int<range: 1..=5>
    price: Decimal<digits: 6, places: 2>
}

fn main() {
    const r = ask<Rating>(\"Rate it.\") catch e => {
        print(`failed: {e}`)
        return
    }
    print(r.stars)
    print(r.price)
}
";
    // A number past its range, then one with more places than its type.
    let past = r#"{"stars":9,"price":1.5}"#;
    let places = r#"{"stars":4,"price":1.234}"#;
    let fine = r#"{"stars":4,"price":1.25}"#;
    for native in MODES {
        let (out, sent) = asked(program, &[past, places, fine], native);
        assert_eq!(out, "4\n1.25\n", "native: {native}");
        assert_eq!(sent.len(), 3, "native: {native}");
    }
}

/// The prompt, the schema and the answer use the fields' JSON names
/// (spec 2.12).
#[test]
fn an_answer_is_read_by_its_json_names() {
    let program = "type Verdict json camel {
    is_spam: Bool
    kind: String as \"type\"
}

fn main() {
    const v = ask<Verdict>(\"Is it spam?\") catch e => {
        print(`failed: {e}`)
        return
    }
    print(v)
}
";
    let answers = [
        r#"{"is_spam":true,"kind":"ad"}"#,
        r#"{"isSpam":true,"type":"ad"}"#,
    ];
    for native in MODES {
        let (out, sent) = asked(program, &answers, native);
        assert_eq!(
            out, "Verdict(is_spam: true, kind: \"ad\")\n",
            "native: {native}"
        );
        let short = r#"{\"isSpam\": bool, \"type\": string}"#;
        assert!(sent[0].contains(short), "native: {native}: {}", sent[0]);
        let schema = r#""required":["isSpam","type"]"#;
        assert!(sent[1].contains(schema), "native: {native}: {}", sent[1]);
    }
}

/// An answer with a field's own name in place of its JSON name is asked
/// again, though the field may be missing; with several names, the model
/// is told the first and may answer with any (spec 2.12, 8.4).
#[test]
fn an_answer_with_a_fields_own_name_is_asked_again() {
    let program = "type Verdict {
    is_spam: Bool as \"spam\" | \"junk\"
    why: String? as \"reason\"
}

fn main() {
    const v = ask<Verdict>(\"Is it spam?\") catch e => {
        print(`failed: {e}`)
        return
    }
    print(v)
}
";
    let answers = [
        r#"{"spam":true,"why":"an ad"}"#,
        r#"{"junk":true,"reason":"an ad"}"#,
    ];
    for native in MODES {
        let (out, sent) = asked(program, &answers, native);
        assert_eq!(
            out, "Verdict(is_spam: true, why: \"an ad\")\n",
            "native: {native}"
        );
        assert_eq!(sent.len(), 2, "native: {native}");
        let sent = &sent[1];
        assert!(sent.contains(r#""spam":{"type":"boolean"}"#), "{sent}");
        assert!(!sent.contains("x-names"), "{sent}");
    }
}
