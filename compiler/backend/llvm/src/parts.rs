// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A large program in parts: `opt` and `llc` take far longer than the
//! size of the IR they get, so a program's functions are split into parts
//! of about the same size, and LLVM optimizes and compiles every part at
//! the same time (`lib.rs`). A program using Roop, 1.2 million lines, took
//! LLVM 40 s as one part and 4 s as 16 (2026-12-23).
//! There are no more parts than the machine runs processes at once, and
//! at most 16 ([decision 0319](../../../../docs/decisions/0319-a-large-program-built-in-parts.md)).
//!
//! Each part defines its own share of the functions, and declares the
//! others. A small function is also copied into every other part as
//! `available_externally`, so LLVM can still inline it there. A variable
//! that only the program sees is defined in the first part, and declared
//! in the others; a constant, and a helper only the program sees, are in
//! every part, where LLVM drops them if unused. A program smaller than two
//! parts is one, as before.
//!
//! A function in more than one part can't stay private to a part, so the
//! linker sees its name: each is named `kv.<name>`, which no C function can
//! be. Named `connect`, a program's function took the place of the C
//! library's, and the program crashed (2026-12-23).

use std::borrow::Cow;
use std::collections::HashSet;

/// The lines of IR in a part.
const LINES_PER_PART: usize = 50_000;

/// The most parts.
const MOST_PARTS: usize = 16;

/// A function this short is copied into the other parts too.
const COPIED: usize = 60;

/// One part of the IR: a line outside the functions, or a function.
enum Item<'a> {
    Line(&'a str),
    Function(&'a [&'a str]),
}

/// The program's IR `ir` as parts, each a whole module: no more than
/// `cores`, the processes the machine runs at once, so a laptop of four
/// runs four `opt`s, not sixteen.
pub(crate) fn split(ir: &str, cores: usize) -> Vec<String> {
    let lines: Vec<&str> = ir.lines().collect();
    let n = (lines.len() / LINES_PER_PART).clamp(1, cores.clamp(1, MOST_PARTS));
    if n == 1 {
        return vec![ir.to_string()];
    }
    let mut items = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        if lines[i].starts_with("define ") {
            let end = (i..lines.len())
                .find(|&j| lines[j] == "}")
                .unwrap_or(lines.len() - 1);
            items.push(Item::Function(&lines[i..=end]));
            i = end + 1;
        } else {
            items.push(Item::Line(lines[i]));
            i += 1;
        }
    }
    let owners = owners(&items, n);
    let names: HashSet<&str> = (items.iter())
        .filter_map(|item| match item {
            Item::Function(lines) => program_function(lines[0]).map(|(_, name, _)| name),
            Item::Line(_) => None,
        })
        .collect();
    let mut parts = vec![String::with_capacity(ir.len() / n); n];
    for (k, part) in parts.iter_mut().enumerate() {
        for (item, owner) in items.iter().zip(&owners) {
            write_item(&mut Out(part, &names), item, *owner, k);
        }
    }
    parts
}

/// A part being written, and the program's function names (`"fib"`),
/// which each line it gets names `"kv.fib"`.
struct Out<'a>(&'a mut String, &'a HashSet<&'a str>);

impl Out<'_> {
    fn line(&mut self, line: &str) {
        self.0.push_str(&renamed(line, self.1));
        self.0.push('\n');
    }
}

/// `line` with each program function's name `@"fib"` as `@"kv.fib"`.
fn renamed<'a>(line: &'a str, names: &HashSet<&str>) -> Cow<'a, str> {
    if !line.contains("@\"") {
        return Cow::Borrowed(line);
    }
    let mut out = String::with_capacity(line.len() + 16);
    let mut rest = line;
    while let Some(at) = rest.find("@\"") {
        out.push_str(&rest[..=at]);
        let tail = &rest[at + 1..];
        let end = tail[1..].find('"').map_or(tail.len(), |e| e + 2);
        match names.contains(&tail[..end]) {
            true => out.push_str(&format!("\"kv.{}", &tail[1..end])),
            false => out.push_str(&tail[..end]),
        }
        rest = &tail[end..];
    }
    out.push_str(rest);
    Cow::Owned(out)
}

/// The part each program function is in, the largest placed first, each
/// in the smallest part so far; `None` for the other items.
fn owners(items: &[Item], n: usize) -> Vec<Option<usize>> {
    let mut sizes: Vec<(usize, usize)> = (items.iter().enumerate())
        .filter_map(|(i, item)| match item {
            Item::Function(lines) if program_function(lines[0]).is_some() => Some((lines.len(), i)),
            _ => None,
        })
        .collect();
    sizes.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    let mut load = vec![0; n];
    let mut owners = vec![None; items.len()];
    for (size, i) in sizes {
        let k = (0..n).min_by_key(|&k| load[k]).unwrap_or(0);
        load[k] += size;
        owners[i] = Some(k);
    }
    owners
}

/// The return type, name and parameters of a program function's `define`
/// line, `define internal <ret> @"<name>"(<params>) …`: `debug.rs` names
/// each `kv_fn_<n>` as the program does, quoted.
fn program_function(line: &str) -> Option<(&str, &str, &str)> {
    let rest = line.strip_prefix("define internal ")?;
    let at = rest.find(" @\"")?;
    let name_end = at + 4 + rest[at + 3..].find('"')?;
    let params = balanced(rest.get(name_end..).filter(|p| p.starts_with('('))?)?;
    Some((&rest[..at], &rest[at + 2..name_end], params))
}

/// The bracketed text at the start of `s`: `(…)`, `[…]`, `{…}` or `<…>`.
fn balanced(s: &str) -> Option<&str> {
    let mut depth = 0;
    for (i, c) in s.char_indices() {
        match c {
            '(' | '[' | '{' | '<' => depth += 1,
            ')' | ']' | '}' | '>' => depth -= 1,
            _ => {}
        }
        if depth == 0 {
            return Some(&s[..=i]);
        }
    }
    None
}

/// Writes `item`, whose function is in part `owner`, as part `k` has it.
fn write_item(out: &mut Out, item: &Item, owner: Option<usize>, k: usize) {
    let lines = match item {
        Item::Line(line) => {
            return out.line(&variable(line, k).unwrap_or_else(|| line.to_string()));
        }
        Item::Function(lines) => lines,
    };
    let head = lines[0];
    let copy = |out: &mut Out, head: &str| {
        out.line(head);
        for line in &lines[1..] {
            out.line(line);
        }
    };
    match (owner, program_function(head)) {
        (Some(owner), _) if owner == k => copy(out, &head.replacen("internal", "hidden", 1)),
        (_, Some(_)) if lines.len() < COPIED => {
            copy(
                out,
                &head.replacen("internal", "available_externally hidden", 1),
            );
        }
        (_, Some((ret, name, params))) => {
            out.line(&format!("declare hidden {ret} @{name}{params}"));
        }
        // The C `main`: in the first part only.
        _ if !head.starts_with("define internal ") => {
            if k == 0 {
                copy(out, head);
            }
        }
        _ => copy(out, head),
    }
}

/// A variable only the program sees, `@x = internal [thread_local(…)]
/// global <type> <value>`, as part `k` has it: defined in the first part,
/// declared in the others.
fn variable(line: &str, k: usize) -> Option<String> {
    let (name, rest) = line.split_once(" = internal ")?;
    let at = rest.find("global ")?;
    // A constant's text may say "global ".
    let words = &rest[..at];
    if words.contains("constant") || words.contains('"') {
        return None;
    }
    if k == 0 {
        return Some(format!("{name} = hidden {rest}"));
    }
    let tls = if words.contains("thread_local") {
        words
    } else {
        ""
    };
    let ty = &rest[at + "global ".len()..];
    let ty = match ty.starts_with(['[', '{', '<']) {
        true => balanced(ty)?,
        false => ty.split(' ').next()?,
    };
    Some(format!("{name} = external hidden {tls}global {ty}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A program of functions of `sizes` lines.
    fn program(sizes: &[usize]) -> String {
        let mut ir =
            "@kv_tls_inout = internal thread_local(localexec) global [8 x i64] zeroinitializer
@.text0 = private unnamed_addr constant [3 x i8] c\"hi\\00\"
define internal i64 @kv_helper(i64 %a) {
  ret i64 %a
}
"
            .to_string();
        for (i, size) in sizes.iter().enumerate() {
            ir += &format!("define internal i64 @\"f.{i}\"(i64 %p0, double %p1) uwtable {{\n");
            ir += &"  %v = add i64 %p0, 1\n".repeat(*size);
            ir += "  ret i64 %p0\n}\n";
        }
        ir + "define i32 @main(i32 %argc, ptr %argv) {\n  %x = call i64 @\"f.0\"(i64 0, double 0.0)\n  ret i32 0\n}\n!0 = !{!\"rsp\"}\n"
    }

    #[test]
    fn a_small_program_is_one_part() {
        let ir = program(&[100; 10]);
        assert_eq!(split(&ir, 16), vec![ir]);
    }

    /// Every function is defined in one part, of about the same size, and
    /// declared in the others, or copied when small; the variable is in
    /// the first part, the constants and helpers in each.
    #[test]
    fn a_large_program_is_split_evenly() {
        let mut sizes = vec![5_000; 40];
        sizes.push(10);
        let parts = split(&program(&sizes), 16);
        assert_eq!(parts.len(), 4);
        for (k, part) in parts.iter().enumerate() {
            let small = part.contains("define hidden i64 @\"kv.f.40\"(");
            let defined = part.matches("define hidden i64 @\"kv.f.").count();
            assert_eq!(defined, 10 + usize::from(small), "part {k}");
            assert_eq!(part.matches("declare hidden i64 @\"kv.f.").count(), 30);
            let copied = "define available_externally hidden i64 @\"kv.f.40\"(";
            assert_eq!(part.contains(copied), !small);
            let variable = part.lines().next().unwrap();
            let want = match k {
                0 => {
                    "@kv_tls_inout = hidden thread_local(localexec) global [8 x i64] zeroinitializer"
                }
                _ => "@kv_tls_inout = external hidden thread_local(localexec) global [8 x i64]",
            };
            assert_eq!(variable, want);
            assert!(part.contains("@.text0 = private unnamed_addr constant"));
            assert!(part.contains("define internal i64 @kv_helper(i64 %a)"));
            assert_eq!(part.contains("define i32 @main("), k == 0);
            assert_eq!(part.contains("call i64 @\"kv.f.0\"(i64 0"), k == 0);
            assert!(part.ends_with("!0 = !{!\"rsp\"}\n"));
        }
        let declared = "declare hidden i64 @\"kv.f.0\"(i64 %p0, double %p1)\n";
        assert_eq!(parts.iter().filter(|p| p.contains(declared)).count(), 3);
    }

    /// No more parts than the machine has cores, and at least one.
    #[test]
    fn parts_are_no_more_than_the_cores() {
        let ir = program(&[5_000; 40]);
        assert_eq!(split(&ir, 2).len(), 2);
        assert_eq!(split(&ir, 0), vec![ir]);
    }
}
