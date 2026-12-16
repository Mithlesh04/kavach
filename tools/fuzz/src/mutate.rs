// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Ill-typed programs made from well-typed ones, for `kavach-fuzz
//! refuse`: one statement with a mistake of one kind is put at a place
//! a generated program has a statement, and beside it its twin, the same
//! statement written right. The checker must refuse the first with the
//! kind's code (spec 13.6) and accept the second, so the refusal comes
//! from the mistake and nothing else.

use crate::forms;
use crate::program::{Fn, Gen, Slot, generate_full};
use crate::rng::Rng;

/// The kinds of mistake.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// A value of the wrong type: an argument, a variable, a return.
    Type,
    /// A private field of another module's record used (spec 10.1).
    Private,
    /// A `pub(read)` field changed outside its module (spec 10.1).
    PubRead,
    /// A capability used that the function may not use (spec 8.1).
    Capability,
    /// A secret flowing to `print` or a parameter that isn't secret (8.7).
    Secret,
    /// A variant of the wrong union, or one that doesn't exist (2.6).
    Variant,
    /// A path that comes to a function's end without its value (4.1).
    Ending,
    /// A method that changes `self` (2.5).
    SelfChange,
    /// Two number types mixed with no conversion (1.7, 2.1).
    Number,
}

pub const KINDS: [Kind; 9] = [
    Kind::Type,
    Kind::Private,
    Kind::PubRead,
    Kind::Capability,
    Kind::Secret,
    Kind::Variant,
    Kind::Ending,
    Kind::SelfChange,
    Kind::Number,
];

impl Kind {
    pub fn name(self) -> &'static str {
        match self {
            Kind::Type => "type",
            Kind::Private => "private",
            Kind::PubRead => "pub-read",
            Kind::Capability => "capability",
            Kind::Secret => "secret",
            Kind::Variant => "variant",
            Kind::Ending => "ending",
            Kind::SelfChange => "self",
            Kind::Number => "number",
        }
    }

    /// Whether the program has a second module, `acct.kav`.
    fn has_module(self) -> bool {
        matches!(self, Kind::Private | Kind::PubRead)
    }
}

/// One program: its entry file, and `acct.kav` for the module kinds.
pub struct Program {
    pub main: String,
    pub acct: Option<String>,
}

/// A mistake and its twin.
pub struct Mutant {
    pub kind: Kind,
    pub form: &'static str,
    /// The code the checker must refuse `bad` with (spec 13.6), or two
    /// joined by ` or `, where the message depends on what is around.
    pub code: &'static str,
    pub bad: Program,
    pub good: Program,
}

/// What a form puts at its place: the statements with the mistake, and
/// the twin's.
pub(crate) struct Form {
    pub name: &'static str,
    pub code: &'static str,
    pub bad: Vec<String>,
    pub good: Vec<String>,
    /// Declarations each side needs of its own, where the mistake is in
    /// a function's body rather than in the statements.
    pub decls: Option<(String, String)>,
}

/// The mutant for `seed`, made from the program `generate(seed)`; `None`
/// when that program has no place for the chosen kind.
pub fn mutant(seed: u64) -> Option<Mutant> {
    let g = generate_full(seed);
    let mut rng = Rng::new(seed ^ 0x6D75_7461_6E74);
    let kind = KINDS[rng.below(KINDS.len())];
    // A capability needs a function other than `main`, which has them all.
    let slots: Vec<&Slot> = (g.slots.iter())
        .filter(|s| kind != Kind::Capability || s.func.is_some())
        .collect();
    if slots.is_empty() {
        return None;
    }
    let slot = slots[rng.below(slots.len())];
    let mut at = gen_at(rng.next(), slot, &g.fns);
    let form = forms::make(kind, &mut at, slot, &g.fns)?;
    let header = match kind {
        Kind::Capability => {
            let f = &g.fns[slot.func?];
            let (bad, good) = cap_headers(&mut rng);
            Some((f.name.clone(), bad, good))
        }
        _ => None,
    };
    let (bad_decls, good_decls) = form.decls.clone().unwrap_or_default();
    let build = |lines: &[String], uses: Option<&str>, decls: &str| {
        let mut main = put(g.source(), slot, lines);
        if let (Some((name, ..)), Some(uses)) = (&header, uses) {
            main = rewrite_header(&main, name, uses);
        }
        Program {
            main: with_fixtures(&main, kind) + decls,
            acct: kind.has_module().then(|| ACCT.to_string()),
        }
    };
    let (bad_uses, good_uses) = match &header {
        Some((_, b, g)) => (Some(*b), Some(*g)),
        None => (None, None),
    };
    Some(Mutant {
        kind,
        form: form.name,
        code: form.code,
        bad: build(&form.bad, bad_uses, &bad_decls),
        good: build(&form.good, good_uses, &good_decls),
    })
}

/// A generator that writes expressions as they could be written at
/// `slot`: its names in scope, and the functions before its own.
fn gen_at(seed: u64, slot: &Slot, fns: &[Fn]) -> Gen {
    let mut g = Gen::new(seed);
    g.scopes = vec![slot.vars.clone()];
    g.fns = fns[..slot.func.unwrap_or(fns.len())].to_vec();
    g
}

/// `src` with `lines` put where `slot` is, at its depth.
fn put(src: &str, slot: &Slot, lines: &[String]) -> String {
    let pad = "    ".repeat(slot.indent);
    let mut out = src[..slot.at].to_string();
    for l in lines {
        out.push_str(&pad);
        out.push_str(l);
        out.push('\n');
    }
    out.push_str(&src[slot.at..]);
    out
}

/// The first line of the function the capability goes in, for the
/// mistake and its twin: `pub` or not, and what its `uses` lists. The
/// twin lists `Random`, which every capability form needs.
fn cap_headers(rng: &mut Rng) -> (&'static str, &'static str) {
    const BAD: [&str; 3] = ["pub", "pub uses Console", "uses Console"];
    let bad = BAD[rng.below(BAD.len())];
    let good = if bad.starts_with("pub") {
        "pub uses Console, Random"
    } else {
        "uses Console, Random"
    };
    (bad, good)
}

/// `src` with the line `fn name(…) … {` made `pub` and given a `uses`
/// clause as `how` says: `pub`, `uses …`, or both.
fn rewrite_header(src: &str, name: &str, how: &str) -> String {
    let head = format!("\nfn {name}(");
    let Some(start) = src.find(&head) else {
        return src.to_string();
    };
    let end = start + src[start + 1..].find('\n').unwrap_or(0) + 1;
    let line = &src[start + 1..end];
    let body = line.strip_suffix(" {").unwrap_or(line);
    let (public, uses) = match how.strip_prefix("pub") {
        Some(rest) => ("pub ", rest.trim()),
        None => ("", how),
    };
    let uses = if uses.is_empty() {
        String::new()
    } else {
        format!(" {uses}")
    };
    format!("{}\n{public}{body}{uses} {{{}", &src[..start], &src[end..])
}

/// `src` with the `use` lines and declarations `kind`'s forms name.
fn with_fixtures(src: &str, kind: Kind) -> String {
    let (uses, decls) = match kind {
        Kind::Type | Kind::Ending | Kind::SelfChange => ("", ""),
        Kind::Private | Kind::PubRead => ("use acct\nuse std.json\n", MODULE_USER),
        Kind::Capability => ("use std.random\n", CAPABILITY),
        Kind::Secret => ("", SECRET),
        Kind::Variant => ("", VARIANT),
        Kind::Number => ("", crate::number_forms::NUMBER),
    };
    let first = src.find('\n').map_or(0, |i| i + 1);
    format!("{}{uses}{}{decls}", &src[..first], &src[first..])
}

/// The second module of the module kinds.
const ACCT: &str = "pub type Account {
    pub name: String
    pub level: Int
    pub marks: [Int]
    pub(read) balance: Int
    pub(read) history: [Int]
    note: String
}

pub fn open(name: String) -> Account {
    Account(name: name, level: 0, marks: [1], balance: 0, history: [1], note: \"\")
}

pub type Vault {
    pub(read) gold: Int
    pub label: String
}

pub fn vault() -> Vault {
    Vault(gold: 0, label: \"\")
}

pub type Tag {
    pub label: String
}
";

const MODULE_USER: &str = "
fn m_bump(inout n: Int) {
    n += 1
}

type MHolder {
    a: acct.Account
}
";

const CAPABILITY: &str = "
fn m_roll() -> Int uses Random {
    random.int(1, 7)
}

fn m_helper() -> Int {
    m_roll() + 1
}

type MDie {
    n: Int = m_roll()
}

interface MRoller {
    fn roll(self) -> Int uses Random
}

type MCup: MRoller {
    n: Int

    fn roll(self) -> Int uses Random {
        random.int(0, self.n + 1)
    }
}

fn m_twice<T: MRoller>(x: T) -> Int {
    x.roll() + x.roll()
}
";

const SECRET: &str = "
type MCard {
    holder: String
    secret number: String
}

type MNote {
    text: String
}

extend String {
    fn m_shout(self) {
        print(self)
    }
}
";

const VARIANT: &str = "
type MShape = Circle(r: Int) | Square(side: Int)

type MLight = Red | Green

fn m_area(s: MShape) -> Int {
    match s {
        MShape.Circle(r) => r,
        MShape.Square(side) => side,
    }
}
";
