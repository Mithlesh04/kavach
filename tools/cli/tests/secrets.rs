// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! No secret reaches plain output (spec 8.7, decision 0292). Programs are
//! made from every way to wrap a record with a secret field and every
//! place a value's type can change: each change that would make the
//! secret plain is refused, and the same program with a plain field
//! compiles. Programs that show such records every way there is run in
//! the interpreter, with `run --native` and as an executable, and the
//! secret's text is looked for in all they write.

use std::path::PathBuf;
use std::process::Command;

/// The made-up secret every program here holds.
const MARK: &str = "MARK-7731";

const USER: &str = "
use std.json
use std.log
use std.table

type User {
    name: String
    secret password: String
}

type Box<T> {
    v: T
}

fn user() -> User {
    User(name: \"anna\", password: \"MARK-7731\")
}
";

/// The codes of the errors in `src`, and the errors as shown.
fn errors(src: &str) -> (Vec<String>, String) {
    let path = std::path::Path::new("t.kav");
    let c = kavach_pipeline::check(path, src, kavach_driver::Options::default());
    let errors = (c.messages.iter()).filter(|m| m.severity == kavach_driver::Severity::Error);
    let (mut codes, mut shown) = (Vec::new(), String::new());
    for m in errors {
        codes.push(m.code.to_string());
        shown += &format!("[{}] {}\n", m.code, m.text);
    }
    (codes, shown)
}

/// Checks that `program` is refused with `{F}` as the secret field and
/// `{S}` as `secret `, for being about a secret, and compiles with the
/// plain field and no `secret`.
fn refused_only_for_the_secret(name: &str, program: &str, problems: &mut Vec<String>) {
    let with = |field: &str, secret: &str| {
        USER.to_string() + &program.replace("{F}", field).replace("{S}", secret)
    };
    let (codes, shown) = errors(&with("name", ""));
    if !codes.is_empty() {
        problems.push(format!("{name}: the plain twin is refused:\n{shown}"));
    }
    let (codes, shown) = errors(&with("password", "secret "));
    if codes.is_empty() {
        problems.push(format!("{name}: accepted with the secret"));
    } else if !shown.contains("secret") {
        problems.push(format!("{name}: refused for something else:\n{shown}"));
    }
}

/// The ways to wrap a value: the type around `{T}`, and the value around
/// `{E}`.
const WRAPS: &[(&str, &str, &str)] = &[
    ("itself", "{T}", "{E}"),
    ("list", "[{T}]", "[{E}]"),
    ("dict", "{String: {T}}", "{\"k\": {E}}"),
    ("set", "Set<{T}>", "Set.of({E})"),
    ("optional", "{T}?", "{E}"),
    ("tuple", "({T}, Int)", "({E}, 1)"),
    ("record", "(inner: {T})", "(inner: {E})"),
    ("union", "({T} | Int)", "{E}"),
    ("generic", "Box<{T}>", "Box(v: {E})"),
    ("shared", "Shared<{T}>", "Shared({E})"),
    ("task", "Task<{T}>", "spawn {E}"),
    ("function", "(fn() -> {T})", "() => {E}"),
];

/// The places a value's type is written apart from the value.
const PLACES: &[(&str, &str)] = &[
    (
        "const",
        "fn main() {\n    const v = {E}\n    const x: {T} = v\n    print(x)\n}\n",
    ),
    (
        "parameter",
        "fn take(x: {T}) {\n    print(x)\n}\n\nfn main() {\n    const v = {E}\n    take(v)\n}\n",
    ),
    (
        "result",
        "fn give() -> {T} {\n    const v = {E}\n    v\n}\n\nfn main() {\n    print(give())\n}\n",
    ),
    (
        "field",
        "type Held {\n    x: {T}\n}\n\nfn main() {\n    const v = {E}\n    print(Held(x: v))\n}\n",
    ),
    (
        "variant",
        "type Held = Full(x: {T}) | Empty\n\nfn main() {\n    const v = {E}\n    print(Held.Full(x: v))\n    print(Held.Empty)\n}\n",
    ),
    (
        "type argument",
        "fn same<T>(x: T) -> T {\n    x\n}\n\nfn main() {\n    const v = {E}\n    print(same<{T}>(v))\n}\n",
    ),
    (
        "push",
        "fn main() {\n    let xs: [{T}] = []\n    const v = {E}\n    xs.push(v)\n    print(xs)\n}\n",
    ),
    (
        "channel",
        "fn main() {\n    const (send, receive) = Channel<{T}>(capacity: 1)\n    const v = {E}\n    send.put(v)\n    print(receive.take())\n}\n",
    ),
    (
        "function value",
        "fn main() {\n    const f: fn({T}) = x => print(x)\n    const v = {E}\n    f(v)\n}\n",
    ),
];

#[test]
fn no_place_takes_a_secret_field_as_a_plain_one() {
    let mut problems = Vec::new();
    for (wrap, ty, value) in WRAPS {
        let ty = ty.replace("{T}", "({F}: String)");
        let value = value.replace("{E}", "user().only({F})");
        for (place, program) in PLACES {
            let program = program.replace("{T}", &ty).replace("{E}", &value);
            refused_only_for_the_secret(&format!("{wrap} as a {place}"), &program, &mut problems);
        }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

/// The other ways a secret could come out plain. `{F}` is the secret
/// field or the plain one, and `{S}` is `secret ` or nothing.
const FLOWS: &[(&str, &str)] = &[
    (
        "a pattern",
        "fn main() {\n    const {{F}: taken} = user().only({F})\n    print(taken)\n}\n",
    ),
    (
        "a default in a pattern",
        "fn main() {\n    const {\"k\": taken = user().{F}} = {\"a\": \"b\"}\n    print(taken)\n}\n",
    ),
    (
        "changes",
        "fn main() {\n    const changes: (partial User only {F}) = ({F}: \"new\")\n    const plain = ({F}: \"old\")\n    print(plain with changes)\n}\n",
    ),
    (
        "values in a list",
        "fn main() {\n    print([({F}: \"plain\"), user().only({F})])\n}\n",
    ),
    (
        "branches",
        "fn main() {\n    const u = user()\n    print(if u.name == \"anna\" { u.only({F}) } else { ({F}: \"plain\") })\n}\n",
    ),
    (
        "a method of the program",
        "extend String {\n    fn shout(self) {\n        print(self)\n    }\n}\n\nfn main() {\n    user().{F}.shout()\n}\n",
    ),
    (
        "a method calling another",
        "extend String {\n    fn shout(self) {\n        const held = self.trim()\n        held.loud()\n    }\n\n    fn loud(self) {\n        print(self)\n    }\n}\n\nfn main() {\n    user().{F}.shout()\n}\n",
    ),
    (
        "a method through an interface",
        "interface Shown {\n    fn show(self)\n}\n\ntype Key: Shown {\n    v: String\n\n    fn show(self) {\n        print(self.v)\n    }\n}\n\ntype Account {\n    {S}key: Shown\n}\n\nfn main() {\n    Account(key: Key(v: \"k\")).key.show()\n}\n",
    ),
    (
        "a value dropped",
        "type Key: Drop {\n    v: String\n\n    fn drop(self) {\n        print(self.v)\n    }\n}\n\ntype Account {\n    {S}key: Key\n}\n\nfn main() {\n    const _account = Account(key: Key(v: \"k\"))\n}\n",
    ),
    (
        "an interface's parameter",
        "interface Sink {\n    fn put(self, {S}text: String)\n}\n\ntype Printed: Sink {\n    n: Int = 0\n\n    fn put(self, text: String) {\n        print(text)\n    }\n}\n\nfn main() {\n    const s: Sink = Printed()\n    s.put(user().{F})\n}\n",
    ),
    (
        "a function value",
        "fn get() -> {S}String {\n    user().{F}\n}\n\nfn main() {\n    const f = get\n    print(f())\n}\n",
    ),
    (
        "the error of a conversion",
        "fn main() {\n    const n = Int(user().{F}) catch e => {\n        print(e)\n        0\n    }\n    print(reveal(n))\n}\n",
    ),
    (
        "a conversion's error passed on",
        "fn read({S}text: String) -> {S}Int ! Error {\n    try Int(text)\n}\n\nfn main() {\n    const n = read(user().{F}) catch e => {\n        print(e)\n        0\n    }\n    print(reveal(n))\n}\n",
    ),
    (
        "a task's error",
        "fn main() {\n    const u = user()\n    const t = spawn Int(u.{F})\n    const n = t.wait() catch e => {\n        print(e)\n        0\n    }\n    print(reveal(n))\n}\n",
    ),
    (
        "fail",
        "fn read() -> Int ! String {\n    fail user().{F}\n}\n\nfn main() {\n    const n = read() catch e => {\n        print(e)\n        0\n    }\n    print(n)\n}\n",
    ),
    (
        "context",
        "fn read(text: String) -> Int ! Error {\n    try Int(text) context user().{F}\n}\n\nfn main() {\n    const n = read(\"x\") catch e => {\n        print(e)\n        0\n    }\n    print(n)\n}\n",
    ),
    (
        "a table's column",
        "fn main() {\n    print(table.of([user()])[\"{F}\"])\n}\n",
    ),
    (
        "a field's default",
        "type Note {\n    text: String = user().{F}\n}\n\nfn main() {\n    print(Note())\n}\n",
    ),
    (
        "a parameter's default",
        "fn note(text: String = user().{F}) {\n    print(text)\n}\n\nfn main() {\n    note()\n}\n",
    ),
    (
        "a log event",
        "type Seen: LogEvent {\n    who: ({F}: String)\n}\n\nfn main() {\n    log.info(Seen(who: user().only({F})))\n}\n",
    ),
];

#[test]
fn no_flow_makes_a_secret_plain() {
    let mut problems = Vec::new();
    for (name, program) in FLOWS {
        refused_only_for_the_secret(name, program, &mut problems);
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

/// Runs `src` with `args` in each engine, in a folder of its own, and
/// gives what each wrote to standard output. The secret is in none of
/// it, nor in the error output or the files the program wrote.
fn quiet(name: &str, src: &str, args: &[&str]) -> Vec<String> {
    let mut outs = Vec::new();
    for mode in ["run", "native", "build"] {
        let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
            .join(format!("kavach-secrets-{}", std::process::id()))
            .join(format!("{name}-{mode}"));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("p.kav"), src).unwrap();
        let kavach = || {
            let mut c = Command::new(env!("CARGO_BIN_EXE_kavach"));
            c.current_dir(&dir);
            c
        };
        let mut command = kavach();
        match mode {
            "run" => command.args(["run", "p.kav"]),
            "native" => command.args(["run", "--native", "p.kav"]),
            _ => {
                let exe = format!("p{}", std::env::consts::EXE_SUFFIX);
                let built = kavach().args(["build", "p.kav", "-o", &exe]).output();
                let built = built.unwrap();
                let why = String::from_utf8_lossy(&built.stderr).to_string();
                assert!(built.status.success(), "{name}: {why}");
                command = Command::new(dir.join(exe));
                command.current_dir(&dir)
            }
        };
        let out = command.args(args).output().unwrap();
        let stdout = String::from_utf8_lossy(&out.stdout).to_string();
        // Without the lines of the program a warning quotes: `12 | …`.
        let own = |l: &&str| {
            let l = l.trim_start_matches(|c: char| c == ' ' || c.is_ascii_digit());
            !l.starts_with('|')
        };
        let stderr = String::from_utf8_lossy(&out.stderr).to_string();
        let stderr: Vec<&str> = stderr.lines().filter(own).collect();
        let mut all = stdout.clone() + &stderr.join("\n");
        if let Ok(log) = std::fs::read_to_string(dir.join("audit.log")) {
            all += &log;
        }
        assert!(
            !all.contains(MARK),
            "{name}, {mode} shows the secret:\n{all}"
        );
        assert!(
            all.contains("<secret>"),
            "{name}, {mode} shows nothing:\n{all}"
        );
        outs.push(stdout);
    }
    assert_eq!(outs[0], outs[1], "{name}: run --native differs");
    assert_eq!(outs[0], outs[2], "{name}: the executable differs");
    outs
}

#[test]
fn every_wrapped_record_is_shown_hidden() {
    let mut program = USER.to_string()
        + "
type Pay = Cash | Card(holder: String, secret number: String)

type Seen<T>: LogEvent {
    what: T
}

fn show<T>(x: T) {
    print(x)
    debug(x)
    print(`text {x}`)
    print(json.stringify(x))
    print(json.of(x))
    log.info(Seen(what: x))
    const any: Unknown = x
    print(any)
}

fn maybe<T>(x: T) -> T? {
    x
}

fn main() {
    const u = user()
    const pay = Pay.Card(holder: \"anna\", number: u.password)
    const part: (partial User) = (password: \"MARK-7731\")
    const literal: User only password = (password: \"MARK-7731\")
    const seen = () => show(u.only(password))
    seen()
    print(u with part)
    print(u.freeze())
    const t = table.of([u])
    print(t)
    print(t.to_csv())
    print(t.describe())
    print(json.encode_texts(u.only(password)))
    print(json.schema<User only password>())
    print((spawn u.only(password)).wait() catch _ => literal)
";
    let values = [
        "u",
        "u.only(password)",
        "u.without(name)",
        "pay",
        "part",
        "literal",
    ];
    for v in values {
        for wrapped in [
            "{E}",
            "[{E}]",
            "{\"k\": {E}}",
            "({E}, 1)",
            "(inner: {E})",
            "Box(v: {E})",
            "maybe({E})",
        ] {
            program += &format!("    show({})\n", wrapped.replace("{E}", v));
        }
    }
    quiet("wrapped", &(program + "}\n"), &[]);
}

/// Programs that stop with a message that could show the secret, each
/// with its arguments.
const ENDS: &[(&str, &str, &[&str])] = &[
    (
        "panic",
        "fn main() {\n    panic(`{user()} {[user().only(password)]}`)\n}\n",
        &[],
    ),
    (
        "assert",
        "fn main() {\n    const pass = user().password\n    assert pass == \"x\"\n}\n",
        &[],
    ),
    (
        "assert-in-a-method",
        "extend String {\n    fn check(self) {\n        const held = self.trim()\n        assert held == \"x\"\n    }\n}\n\nfn main() {\n    user().password.check()\n}\n",
        &[],
    ),
    (
        "assert-record",
        "fn main() {\n    assert user().only(password) == (password: \"x\")\n}\n",
        &[],
    ),
    (
        "error",
        "type Refused = Wrong(who: User, secret pass: String)\n\nfn main() ! Refused {\n    const u = user()\n    fail Refused.Wrong(who: u, pass: u.password)\n}\n",
        &[],
    ),
    (
        "cli-value",
        "use std.cli\n\ntype Args {\n    secret pin: Int\n}\n\nfn main() ! CliError {\n    print(user())\n    print(try cli.parse<Args>())\n}\n",
        &["--pin", MARK],
    ),
    (
        "cli-help",
        "use std.cli\n\ntype Args {\n    secret key: String = \"MARK-7731\"\n}\n\nfn main() ! CliError {\n    print(user())\n    print(try cli.parse<Args>())\n}\n",
        &["--help"],
    ),
    (
        "csv",
        "type Row {\n    id: Int\n    secret pin: Int\n}\n\nfn main() ! CsvError {\n    print(try table.parse_csv<Row>(`id,pin\\n1,MARK-7731\\n`))\n}\n",
        &[],
    ),
    (
        "csv-row",
        "type Row {\n    id: Int\n    secret pin: String\n\n    invariant id > 1\n}\n\nfn main() ! CsvError {\n    print(try table.parse_csv<Row>(`id,pin\\n1,MARK-7731\\n`))\n}\n",
        &[],
    ),
    ("audit", AGENT, &[]),
    ("header", HEADER, &[]),
];

/// A credential in a `Header` (spec 14.11.11), in every place one is
/// shown: printed, logged, in the audit log and in the last error.
const HEADER: &str = "use std.http

type Refused = Bounced(sent: Header) | Denied(reason: String)

type Asked: LogEvent {
    request: Request
}

capability Mail {
    fn send(to: String, sent: Header) -> Header ! Refused
}

type Post: Mail {
    fn send(self, to: String, sent: Header) -> Header ! Refused {
        if to.is_empty() { fail Refused.Bounced(sent: sent) }
        sent
    }
}

agent Clerk {
    settings AgentSettings(audit: Audit(file: \"audit.log\"))
    can Mail.send

    on pass(to: String, secret token: String) -> Int ! Refused {
        (try Mail.send(to, http.bearer(token))).value.len()
    }
}

fn main() ! Error {
    const u = user()
    const sent = [http.bearer(u.password), http.basic(u.name, u.password)]
    print(sent, `{sent}`)
    debug(sent)
    const r = Request(method: \"GET\", path: \"/\", headers: sent, body: Bytes([]))
    print(r, Response(status: 200, headers: sent, body: Bytes([])))
    log.info(Asked(request: r))
    const clerk = Clerk.start(Mail: Post())
    print(try clerk.pass(\"anna\", u.password))
    print(try clerk.pass(\"\", u.password))
}
";

const AGENT: &str = "
type VaultError = Missing | Denied(reason: String)

capability Vault {
    fn read(name: String) -> secret String ! VaultError
    fn check(secret pass: String, who: User) -> User ! VaultError
}

type Held: Vault {
    fn read(self, name: String) -> secret String ! VaultError {
        if name.is_empty() {
            fail VaultError.Missing
        }
        user().password
    }

    fn check(self, secret pass: String, who: User) -> User ! VaultError {
        if pass.is_empty() {
            fail VaultError.Missing
        }
        who
    }
}

agent Keeper {
    settings AgentSettings(audit: Audit(file: \"audit.log\"))
    can Vault.read, Vault.check

    on ask(name: String) -> String ! Error {
        const pass = try Vault.read(name)
        (try Vault.check(pass, user())).name
    }
}

fn main() ! Error {
    const keeper = Keeper.start(Vault: Held())
    print(try keeper.ask(\"anna\"))
}
";

#[test]
fn no_message_shows_a_secret() {
    for (name, program, args) in ENDS {
        quiet(name, &(USER.to_string() + program), args);
    }
}
