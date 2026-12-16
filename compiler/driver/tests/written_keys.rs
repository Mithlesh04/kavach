// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A key written in the program (spec 8.7): which values given to the
//! standard library get the warning, across modules and test files.

use kavach_driver::{Options, Severity, Source};

/// The warnings with the code `secret` of these files, each as the
/// text it is about and the message's first words.
fn warned(files: &[(&str, &str, &str)]) -> Vec<String> {
    let source = |(path, module, text): &(&str, &str, &str)| Source {
        path: path.to_string(),
        module: module.to_string(),
        text: text.to_string(),
        package: String::new(),
    };
    let c = kavach_driver::compile_sources(files.iter().map(source).collect(), Options::default());
    let errors: Vec<_> = (c.messages.iter())
        .filter(|m| m.severity == Severity::Error)
        .map(|m| &m.text)
        .collect();
    assert!(errors.is_empty(), "{errors:?}\n{files:?}");
    (c.messages.iter())
        .filter(|m| m.code == "secret")
        .map(|m| {
            let about = &c.src[m.span.start as usize..m.span.end as usize];
            let words: Vec<&str> = m.text.split(' ').take(4).collect();
            format!("{about}: {}", words.join(" "))
        })
        .collect()
}

#[test]
fn only_values_made_of_literals_are_written() {
    let cases: &[(&str, &[&str])] = &[
        ("\"k\".bytes()", &["\"k\".bytes(): this key is written"]),
        (
            "\"k\".repeat(32).bytes()",
            &["\"k\".repeat(32).bytes(): this key is written"],
        ),
        ("same", &["same: this key is written"]),
        (
            "`{short}-1`.bytes()",
            &["`{short}-1`.bytes(): this key is written"],
        ),
        // Any other part: from outside, or worked out as the program runs.
        ("`{short}-{given}`.bytes()", &[]),
        ("given.bytes()", &[]),
        ("changed.bytes()", &[]),
        ("held.key", &[]),
        ("crypto.token().bytes()", &[]),
        ("crypto.hmac_sha256(made, \"label\".bytes())", &[]),
        ("short.looked_up().bytes()", &[]),
        // No key at all.
        ("\"\".bytes()", &[]),
        ("Bytes([])", &[]),
    ];
    for (key, want) in cases {
        let main = format!(
            "use std.crypto

type Held {{
    secret key: Bytes
}}

extend String {{
    fn looked_up(self) -> String {{
        `{{self}}{{crypto.token()}}`
    }}
}}

fn mac(given: String, held: Held) -> Int {{
    const short = \"k\"
    const same = short.bytes()
    const made = crypto.aes_key()
    let changed = \"\"
    changed = given
    print(short, same.len(), changed, reveal(made.len()))
    crypto.hmac_sha256({key}, \"data\".bytes()).len()
}}

fn main() {{
    print(mac(\"a\", Held(key: crypto.aes_key())))
}}
"
        );
        assert_eq!(warned(&[("src/main.kav", "main", &main)]), *want, "{key}");
    }
}

/// A TLS key is PEM text, so a path or a name is none; a certificate is
/// public.
#[test]
fn a_tls_key_is_a_private_key() {
    let main = "use std.http
use std.net

const pem = \"-----BEGIN PRIVATE KEY----- made up\"

fn main() ! Error uses Net {
    const a = try net.listen_tls(\"127.0.0.1:0\", pem, \"key.pem\")
    const b = try net.listen_tls(\"127.0.0.1:0\", \"made up\", pem)
    const c = try (try a.accept()).accept_tls(pem, pem)
    const d = try net.connect_tls(\"127.0.0.1:1\", cert: pem, key: pem)
    c.close()
    d.close()
    try http.serve(b, r => http.text(200, r.path), cert: pem, key: pem)
    try http.serve(a, r => http.text(200, r.path), key: \"\")
}
";
    assert_eq!(
        warned(&[("src/main.kav", "main", main)]),
        ["pem: this key is written"; 4]
    );
}

/// The keys that sign `std.http`'s cookies (spec 14.11.8) are keys too,
/// and a `test` block may make up its own.
#[test]
fn a_cookies_key_is_one() {
    let main = "use std.http

fn who(r: Request, secret key: String) -> String? {
    http.signed_cookie(r, \"user\", key)
}

fn main() {
    const made_up = \"k\".repeat(32)
    const c = http.sign_cookie(Cookie(name: \"user\", value: \"anna\"), made_up)
    const r = Request(method: \"GET\", path: \"/\", headers: [], body: Bytes([]))
    print(c.name, http.signed_cookie(r, \"user\", key: made_up), who(r, made_up))
}

test \"a cookie's own key\" {
    assert http.sign_cookie(Cookie(name: \"user\", value: \"anna\"), \"k\".repeat(32)).name == \"user\"
}
";
    assert_eq!(
        warned(&[("src/main.kav", "main", main)]),
        ["made_up: this key is written"; 2]
    );
}

/// A constant of another module is followed, and a module's test file
/// may make up its keys.
#[test]
fn modules_are_followed_and_test_files_are_left_out() {
    let keys = "pub const signing = \"made-up\"\n";
    let shop = "use std.crypto
use keys

pub fn mac(data: String) -> Bytes {
    crypto.hmac_sha256(keys.signing.bytes(), data.bytes())
}
";
    let tests = "fn made_up() -> Bytes {
    crypto.hmac_sha256(\"made-up\".bytes(), \"a\".bytes())
}

test \"a mac\" {
    assert mac(\"a\") == made_up()
}
";
    let main = "use shop\n\nfn main() {\n    print(shop.mac(\"a\").len())\n}\n";
    let files = [
        ("src/main.kav", "main", main),
        ("src/keys.kav", "keys", keys),
        ("src/shop.kav", "shop", shop),
        ("src/shop.test.kav", "shop", tests),
    ];
    assert_eq!(
        warned(&files),
        ["keys.signing.bytes(): this key is written"]
    );
}
