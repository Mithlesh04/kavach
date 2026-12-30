// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `cli.parse<T>()` in native code (spec 14.6): reads the arguments and
//! converts each to its field's type. Messages must match the
//! interpreter (`compiler/interp/src/cli.rs`).

use crate::heap::{Data, alloc, alloc_slots, new_str, release, shape, str_of};
use crate::rt::{range, type_of};
use crate::rt_errors::set_error;
use kavach_kir::{Shape, Type};
use kavach_runtime_core::wide::Wide;
use kavach_runtime_core::{AnyDecimal, BigInt, Decimal};

/// One field: its option, whether it is required, whether it is `secret`
/// (spec 8.7), whether it is a flag, the limits of its number type when
/// it has its own (spec 2.1), as `1 6`, `U 100` or `D 6,2`, and its type
/// as written (for messages).
struct Spec {
    option: String,
    required: bool,
    secret: bool,
    flag: bool,
    limits: Option<(String, String)>,
    written: String,
}

fn spec(line: &str) -> Spec {
    let parts: Vec<&str> = line.splitn(4, '|').collect();
    Spec {
        option: parts[0].to_string(),
        required: parts.get(1).is_some_and(|m| m.contains("required")),
        secret: parts.get(1).is_some_and(|m| m.contains("secret")),
        flag: parts.get(2) == Some(&"flag"),
        limits: (parts.get(2).and_then(|k| k.split_once(' ')))
            .map(|(lo, hi)| (lo.to_string(), hi.to_string())),
        written: parts.get(3).unwrap_or(&"").to_string(),
    }
}

/// The groups of options: one unnamed group for a record, or one per
/// command of a union, where each starts with a line `@command`.
fn groups(text: &str) -> Vec<(String, Vec<Spec>)> {
    let mut groups: Vec<(String, Vec<Spec>)> = Vec::new();
    for line in text.lines() {
        if let Some(command) = line.strip_prefix('@') {
            groups.push((command.to_string(), Vec::new()));
            continue;
        }
        if groups.is_empty() {
            groups.push((String::new(), Vec::new()));
        }
        if let Some((_, specs)) = groups.last_mut() {
            specs.push(spec(line));
        }
    }
    groups
}

/// The group the first argument names, or the problem.
fn read_command(args: &[String], groups: &[(String, Vec<Spec>)]) -> Result<usize, String> {
    match args.first().map(String::as_str) {
        None => Err("missing command".into()),
        Some("--help" | "-h") => Err("help:".into()),
        Some(word) => groups
            .iter()
            .position(|(c, _)| c == word)
            .ok_or(format!("unknown command `{word}`")),
    }
}

/// The text given for each field, or the problem.
fn read(args: &[String], specs: &[Spec]) -> Result<Vec<Option<String>>, String> {
    let mut given = vec![None; specs.len()];
    let mut rest = args.iter();
    while let Some(arg) = rest.next() {
        if arg == "--help" || arg == "-h" {
            return Err("help:".into());
        }
        let Some(word) = arg.strip_prefix("--") else {
            return Err(format!(
                "unexpected argument `{arg}`: options start with `--`"
            ));
        };
        let (name, inline) = match word.split_once('=') {
            Some((n, v)) => (n, Some(v.to_string())),
            None => (word, None),
        };
        let Some(i) = specs.iter().position(|s| s.option == name) else {
            return Err(format!("unknown option `--{name}`"));
        };
        given[i] = Some(match (inline, specs[i].flag) {
            (Some(v), _) => v,
            (None, true) => "true".into(),
            (None, false) => rest
                .next()
                .cloned()
                .ok_or(format!("--{name} needs a value"))?,
        });
    }
    Ok(given)
}

/// Whether the whole number `text` is inside `limits`.
fn inside(text: &str, (lo, hi): &(String, String)) -> bool {
    let Ok(n) = text.parse::<BigInt>() else {
        return false;
    };
    match (lo.as_str(), hi.parse()) {
        ("I" | "U", Ok(bits)) => Wide {
            bits,
            signed: lo == "I",
        }
        .fits(&n),
        _ => {
            lo.parse::<BigInt>().is_ok_and(|lo| lo <= n)
                && hi.parse::<BigInt>().is_ok_and(|hi| n <= hi)
        }
    }
}

/// Decimal `text`, one that `limits`, those of a `Decimal<digits: 6,
/// places: 2>`, hold with no rounding.
fn decimal(text: &str, limits: Option<&(String, String)>) -> Option<Decimal> {
    let d = Decimal::parse(text)?;
    let Some((digits, places)) = limits.and_then(|(_, n)| n.split_once(',')) else {
        return Some(d);
    };
    match AnyDecimal::Small(d).holds(digits.parse().ok()?, places.parse().ok()?)? {
        AnyDecimal::Small(d) => Some(d),
        _ => None,
    }
}

/// `text` as a slot of type `t` with `limits`, owned, or `None` if it
/// isn't one.
fn convert(text: &str, t: Type, limits: Option<&(String, String)>) -> Option<i64> {
    Some(match t {
        Type::F64 => text.parse::<f64>().ok()?.to_bits() as i64,
        Type::F32 => crate::display::f32_slot(text.parse::<f32>().ok()?),
        Type::Bool => text.parse::<bool>().ok()? as i64,
        Type::Ref(_) => match shape(t) {
            Shape::Decimal => alloc(t, Data::Decimal(Box::new(decimal(text, limits)?))),
            Shape::BigInt => crate::rt_bigint::new_big(text.parse().ok()?, crate::rt::type_code(t)),
            _ => new_str(text.to_string(), t),
        },
        t => {
            let n: i128 = text.parse().ok()?;
            let (lo, hi) = range(t);
            if n < lo || n > hi {
                return None;
            }
            n as i64
        }
    })
}

/// Fills a tuple (type `code`) of optionals, one per field; for a union
/// of commands, the tuple starts with the index of the command, and only
/// that command's optionals are filled. On a problem, leaves the error
/// (the problem, then the usage) and returns 0.
pub fn cli_parse(spec: i64, usage: i64, code: i64, args: &[String]) -> i64 {
    let (spec_text, usage_text) = (str_of(spec), str_of(usage));
    let str_ty = obj_type(spec);
    release(spec);
    release(usage);
    let groups = groups(&spec_text);
    // The whole usage, then (for a union) each command's.
    let usages: Vec<&str> = usage_text.split('\0').collect();
    let fail = |message: String, usage: &str| {
        let text = if message == "help:" {
            usage.to_string()
        } else {
            format!(
                "{message}
{usage}"
            )
        };
        set_error(new_str(text, str_ty));
        0
    };
    let commands = groups.first().is_some_and(|(c, _)| !c.is_empty());
    let (index, args) = if commands {
        match read_command(args, &groups) {
            Ok(i) => (i, &args[1..]),
            Err(m) => return fail(m, usages[0]),
        }
    } else {
        (0, args)
    };
    let usage = usages.get(index + commands as usize).copied().unwrap_or("");
    let specs = &groups[index].1;
    let given = match read(args, specs) {
        Ok(g) => g,
        Err(m) => return fail(m, usage),
    };
    let slot_types = match shape(type_of(code)) {
        Shape::Tuple(ts) => ts.clone(),
        _ => Vec::new(),
    };
    // Where the command's optionals start in the tuple.
    let first = commands as usize + groups[..index].iter().map(|(_, s)| s.len()).sum::<usize>();
    let mut filled = Vec::new();
    for ((s, g), opt) in specs.iter().zip(given).zip(&slot_types[first..]) {
        let inner = match shape(*opt) {
            Shape::Optional(t) => *t,
            _ => *opt,
        };
        let slot = match g {
            Some(text) => match (s.limits.as_ref())
                .is_none_or(|l| l.0 == "D" || inside(&text, l))
                .then(|| convert(&text, inner, s.limits.as_ref()))
                .flatten()
            {
                Some(v) if inner.is_ref() => v,
                Some(v) => alloc(*opt, Data::Boxed(v as u64)),
                None => {
                    filled.iter().for_each(|p| release(*p as i64));
                    let found = match s.secret {
                        true => "<secret>".to_string(),
                        false => format!("`{text}`"),
                    };
                    let problem = format!("--{} needs {}, not {found}", s.option, s.written);
                    return fail(problem, usage);
                }
            },
            None if s.required => {
                filled.iter().for_each(|p| release(*p as i64));
                return fail(format!("missing --{}", s.option), usage);
            }
            None => 0,
        };
        filled.push(slot as u64);
    }
    let mut slots = vec![0; slot_types.len()];
    if commands {
        slots[0] = index as u64;
    }
    slots[first..first + filled.len()].copy_from_slice(&filled);
    alloc_slots(type_of(code), 0, slots)
}

fn obj_type(p: i64) -> Type {
    crate::heap::obj(p).ty()
}

#[cfg(test)]
mod tests {
    use super::{convert, groups, read, read_command};
    use kavach_kir::Type;

    /// Hostile arguments never panic `cli.parse<T>` (to-do item 11): each
    /// is read or refused with a message, and a number that isn't one
    /// is `None`. Deterministic xorshift; `KAVACH_FUZZ_CASES` raises the
    /// count for a long run.
    #[test]
    fn hostile_arguments_never_panic() {
        let cases = std::env::var("KAVACH_FUZZ_CASES")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(400usize);
        let mut seed = 0x00C1_1A65_u64;
        let mut next = move || {
            seed ^= seed >> 12;
            seed ^= seed << 25;
            seed ^= seed >> 27;
            seed.wrapping_mul(0x2545_F491_4F6C_DD1D)
        };
        const PIECES: &[&str] = &[
            "--",
            "--name",
            "--name=",
            "=",
            "-h",
            "--help",
            "--dry-run",
            "--count",
            "add-item",
            "show",
            "-1",
            "x",
            "é",
            "",
            "\u{0}",
            "99999999999999999999",
            "1e-2147483648",
            "--=",
        ];
        let record = groups("name|required||String\ndry-run||flag|Bool\ncount|||Int");
        let commands = groups("@add-item\nname|required||String\ncount|||Int\n@show");
        for _ in 0..cases {
            let args: Vec<String> = (0..next() % 6)
                .map(|_| {
                    let mut arg = String::new();
                    for _ in 0..1 + next() % 3 {
                        arg.push_str(PIECES[(next() % PIECES.len() as u64) as usize]);
                    }
                    arg
                })
                .collect();
            if let Ok(given) = read(&args, &record[0].1) {
                for text in given.iter().flatten() {
                    for t in [
                        Type::I64,
                        Type::I8,
                        Type::U64,
                        Type::F64,
                        Type::F32,
                        Type::Bool,
                    ] {
                        let _ = convert(text, t, None);
                    }
                }
            }
            if let Ok(i) = read_command(&args, &commands) {
                let _ = read(&args[1..], &commands[i].1);
            }
        }
    }
}
