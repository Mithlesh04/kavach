// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The built-in catalog's lines (decision 0168), read by `build.rs`: a
//! built-in as Kavach writes its types, `[T].get(Int) -> T?`, made into
//! the table `src/catalog.rs` includes.

/// A type as a catalog line writes it.
enum Ty {
    /// `Int`, `Shared<T>`: a name and its arguments.
    Named(String, Vec<Ty>),
    /// `T`: one capital letter.
    Var(char),
    List(Box<Ty>),
    Map(Box<Ty>, Box<Ty>),
    Optional(Box<Ty>),
    Tuple(Vec<Ty>),
    Fn(Vec<Ty>, Box<Ty>),
    Fails(Box<Ty>, Box<Ty>),
}

/// One built-in: `recv.name(params) -> ret`, carried out by `op`.
pub struct Builtin {
    recv: String,
    /// The letters the receiver's type arguments bind, in order.
    binds: Vec<char>,
    name: String,
    /// Each parameter: its name, if it has one, its type, and whether it
    /// has a default (`= default`).
    params: Vec<(Option<String>, Ty, bool)>,
    ret: Option<Ty>,
    op: Option<String>,
    /// Whether it changes its receiver in place: `inout` before the line.
    changes: bool,
    /// Whether only the standard library may call it: `std` before the line.
    std_only: bool,
    /// Whether it waits: `wait` before the line.
    waits: bool,
    /// The op of its `.timeout(d)` form: `wait(Op)` before the line.
    timed: Option<String>,
}

/// Reads one catalog line; `op` is the op line it is under.
pub fn parse(line: &str, op: Option<String>) -> Result<Builtin, String> {
    let mut p = Parser {
        tokens: tokens(line)?,
        at: 0,
    };
    let std_only = p.eat("std");
    let changes = p.eat("inout");
    let waits = p.eat("wait");
    let timed = if waits && p.eat("(") {
        let op = p.word()?;
        p.expect(")")?;
        Some(op)
    } else {
        None
    };
    let recv = p.ty()?;
    let (recv, binds) = match recv {
        Ty::List(t) => ("List".to_string(), vec![var(&t)?]),
        Ty::Map(k, v) => ("Map".to_string(), vec![var(&k)?, var(&v)?]),
        Ty::Optional(t) => ("Optional".to_string(), vec![var(&t)?]),
        Ty::Named(n, args) => (n, args.iter().map(var).collect::<Result<_, _>>()?),
        _ => return Err("a receiver is a type's name".into()),
    };
    p.expect(".")?;
    let name = p.word()?;
    p.expect("(")?;
    let mut params = Vec::new();
    while !p.eat(")") {
        if !params.is_empty() {
            p.expect(",")?;
        }
        let named = match (p.peek(0), p.peek(1)) {
            (Some(n), Some(":")) if n.starts_with(char::is_lowercase) => {
                let n = p.word()?;
                p.expect(":")?;
                Some(n)
            }
            _ => None,
        };
        let ty = p.ty()?;
        let default = p.eat("=");
        if default && p.word()? != "default" {
            return Err("a default is written `= default`".into());
        }
        params.push((named, ty, default));
    }
    // A module's function (`fs.read_text(path: String)`) names each of
    // its parameters; a method's named parameters have defaults.
    let function = recv.starts_with(char::is_lowercase);
    if function && changes {
        return Err("a function has no receiver to change: `inout` is for a method".into());
    }
    if std_only && !function {
        return Err("`std` marks a standard library function, not a method".into());
    }
    for (n, _, default) in &params {
        match (function, n, default) {
            (true, None, _) => return Err("a function's parameters have names".into()),
            (false, Some(_), false) => {
                return Err("a method's named parameter has a default".into());
            }
            (false, None, true) => return Err("a method's default is given by name".into()),
            _ => {}
        }
    }
    let ret = if p.eat("->") { Some(p.ty()?) } else { None };
    if p.at != p.tokens.len() {
        return Err(format!("`{}` after the built-in", p.tokens[p.at]));
    }
    Ok(Builtin {
        recv,
        binds,
        name,
        params,
        ret,
        op,
        changes,
        std_only,
        waits,
        timed,
    })
}

fn var(t: &Ty) -> Result<char, String> {
    match t {
        Ty::Var(c) => Ok(*c),
        _ => Err("a receiver's type arguments are letters: `[T]`".into()),
    }
}

fn tokens(line: &str) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        if c.is_whitespace() {
            continue;
        }
        if c.is_alphanumeric() || c == '_' {
            let mut word = c.to_string();
            while let Some(&d) = chars.peek().filter(|d| d.is_alphanumeric() || **d == '_') {
                word.push(d);
                chars.next();
            }
            out.push(word);
        } else if c == '-' && chars.next_if_eq(&'>').is_some() {
            out.push("->".into());
        } else if ".(),:[]{}<>?!=".contains(c) {
            out.push(c.to_string());
        } else {
            return Err(format!("`{c}` isn't part of a built-in's line"));
        }
    }
    Ok(out)
}

struct Parser {
    tokens: Vec<String>,
    at: usize,
}

impl Parser {
    fn peek(&self, ahead: usize) -> Option<&str> {
        self.tokens.get(self.at + ahead).map(String::as_str)
    }

    fn eat(&mut self, t: &str) -> bool {
        let found = self.peek(0) == Some(t);
        self.at += usize::from(found);
        found
    }

    fn expect(&mut self, t: &str) -> Result<(), String> {
        match self.eat(t) {
            true => Ok(()),
            false => Err(format!("`{t}` expected, not {:?}", self.peek(0))),
        }
    }

    fn word(&mut self) -> Result<String, String> {
        match self.peek(0).map(str::to_string) {
            Some(w) if w.starts_with(|c: char| c.is_alphanumeric() || c == '_') => {
                self.at += 1;
                Ok(w)
            }
            other => Err(format!("a name expected, not {other:?}")),
        }
    }

    /// `X ! E`, or a type with any number of `?`.
    fn ty(&mut self) -> Result<Ty, String> {
        let t = self.postfix()?;
        if self.eat("!") {
            return Ok(Ty::Fails(Box::new(t), Box::new(self.postfix()?)));
        }
        Ok(t)
    }

    fn postfix(&mut self) -> Result<Ty, String> {
        let mut t = self.primary()?;
        while self.eat("?") {
            t = Ty::Optional(Box::new(t));
        }
        Ok(t)
    }

    fn list(&mut self, close: &str) -> Result<Vec<Ty>, String> {
        let mut out = Vec::new();
        while !self.eat(close) {
            if !out.is_empty() {
                self.expect(",")?;
            }
            out.push(self.ty()?);
        }
        Ok(out)
    }

    fn primary(&mut self) -> Result<Ty, String> {
        if self.eat("[") {
            let t = self.ty()?;
            self.expect("]")?;
            return Ok(Ty::List(Box::new(t)));
        }
        if self.eat("{") {
            let k = self.ty()?;
            self.expect(":")?;
            let v = self.ty()?;
            self.expect("}")?;
            return Ok(Ty::Map(Box::new(k), Box::new(v)));
        }
        if self.eat("(") {
            return Ok(Ty::Tuple(self.list(")")?));
        }
        let name = self.word()?;
        if name == "fn" {
            self.expect("(")?;
            let params = self.list(")")?;
            self.expect("->")?;
            return Ok(Ty::Fn(params, Box::new(self.postfix()?)));
        }
        let mut letters = name.chars();
        if let (Some(c), None) = (letters.next(), letters.next())
            && c.is_ascii_uppercase()
        {
            return Ok(Ty::Var(c));
        }
        let args = if self.eat("<") {
            self.list(">")?
        } else {
            Vec::new()
        };
        Ok(Ty::Named(name, args))
    }
}

/// The table `src/catalog.rs` includes: `BUILTINS`, and `builtin`, which
/// finds one by its receiver and name.
pub fn generate(builtins: &[Builtin]) -> String {
    let mut table = String::new();
    let mut arms = String::new();
    let mut seen = std::collections::HashSet::new();
    for (i, b) in builtins.iter().enumerate() {
        assert!(
            seen.insert((b.recv.as_str(), b.name.as_str())),
            "`{}.{}` is in the catalog twice",
            b.recv,
            b.name
        );
        let mut fresh = Vec::new();
        let mut tpl = |t: &Ty| emit(t, &b.binds, &mut fresh);
        let params: Vec<String> = (b.params.iter())
            .filter(|(n, ..)| n.is_none())
            .map(|(_, t, _)| tpl(t))
            .collect();
        let named: Vec<String> = (b.params.iter())
            .filter_map(|(n, t, d)| Some(format!("({:?}, {}, {d})", n.as_ref()?, tpl(t))))
            .collect();
        let ret = b.ret.as_ref().map_or("Tpl::Unit".to_string(), &mut tpl);
        let op_of = |o: &Option<String>| {
            o.as_ref()
                .map_or("None".into(), |o| format!("Some(RtOp::{o})"))
        };
        let (op, timed) = (op_of(&b.op), op_of(&b.timed));
        let _ = std::fmt::Write::write_fmt(
            &mut table,
            format_args!(
                "    Builtin {{ recv: {:?}, name: {:?}, params: &[{}], named: &[{}], ret: {ret}, fresh: {:?}, op: {op}, changes: {}, std_only: {}, waits: {}, timed: {timed} }},\n",
                b.recv,
                b.name,
                params.join(", "),
                named.join(", "),
                fresh.iter().collect::<String>(),
                b.changes,
                b.std_only,
                b.waits,
            ),
        );
        arms += &format!("        ({:?}, {:?}) => {i},\n", b.recv, b.name);
    }
    format!(
        "/// Every built-in in the catalog, in the order of the op lists.
pub static BUILTINS: [Builtin; {}] = [
{table}];

/// Built-in `name` of a receiver whose type is named `recv` (`String`,
/// `List`, `Map`, `Optional`, `Shared`, …), if the catalog has it.
pub fn builtin(recv: &str, name: &str) -> Option<&'static Builtin> {{
    let i = match (recv, name) {{
{arms}        _ => return None,
    }};
    Some(&BUILTINS[i])
}}
",
        builtins.len()
    )
}

/// `t` as a `Tpl` expression: letters the receiver binds are `Arg`s, the
/// others `Fresh`, numbered as they first appear.
fn emit(t: &Ty, binds: &[char], fresh: &mut Vec<char>) -> String {
    let all = |ts: &[Ty], fresh: &mut Vec<char>| {
        let parts: Vec<String> = ts.iter().map(|t| emit(t, binds, fresh)).collect();
        format!("&[{}]", parts.join(", "))
    };
    match t {
        // What a function without `->` gives (spec 3.1).
        Ty::Named(n, _) if n == "nothing" => "Tpl::Unit".to_string(),
        Ty::Named(n, args) => format!("Tpl::Named({n:?}, {})", all(args, fresh)),
        Ty::Var(c) => match binds.iter().position(|b| b == c) {
            Some(i) => format!("Tpl::Arg({i})"),
            None => {
                if !fresh.contains(c) {
                    fresh.push(*c);
                }
                let i = fresh.iter().position(|f| f == c).unwrap_or(0);
                format!("Tpl::Fresh({i})")
            }
        },
        Ty::List(t) => format!("Tpl::List(&{})", emit(t, binds, fresh)),
        Ty::Map(k, v) => {
            let k = emit(k, binds, fresh);
            format!("Tpl::Map(&{k}, &{})", emit(v, binds, fresh))
        }
        Ty::Optional(t) => format!("Tpl::Optional(&{})", emit(t, binds, fresh)),
        Ty::Tuple(ts) => format!("Tpl::Tuple({})", all(ts, fresh)),
        Ty::Fn(ps, r) => {
            let ps = all(ps, fresh);
            format!("Tpl::Fn({ps}, &{})", emit(r, binds, fresh))
        }
        Ty::Fails(t, e) => {
            let t = emit(t, binds, fresh);
            format!("Tpl::Fails(&{t}, &{})", emit(e, binds, fresh))
        }
    }
}
