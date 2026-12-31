// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! What changed between what a library offered and offers now, and would
//! break the code that uses it (spec 12.5).

use super::offers::{Offer, Offers, ParamOf, Record, Sig, What};
use std::collections::BTreeMap;

/// One breaking change: what of, what about it, and where it is now, or
/// where it was in the old version when it is gone.
pub(crate) struct Break {
    pub name: String,
    pub why: String,
    pub at: (String, usize),
    /// Refused in a new major version too: a function taken away that the
    /// last release didn't mark `deprecated` (spec 12.6).
    pub never: bool,
}

/// Every breaking change from `old` to `new`, in the order of the names.
/// `defaults` are both versions' default capabilities (spec 8.1).
pub(crate) fn breaks(old: &Offers, new: &Offers, defaults: [&[String]; 2]) -> Vec<Break> {
    let mut out = Vec::new();
    for (name, was) in old {
        let Some(now) = new.get(name) else {
            // A type's methods went with it.
            let of = name.rsplit_once('.').map(|(of, _)| of);
            if of.is_some_and(|of| old.contains_key(of) && !new.contains_key(of)) {
                continue;
            }
            let never = matches!(&was.what, What::Fn(s) if !s.deprecated);
            let why = match never {
                true => {
                    "is gone, and the last release didn't mark it `deprecated`: keep it for one release with `deprecated \"…\" fix …` before it (spec 12.6)"
                }
                false => "is gone",
            };
            out.push(Break {
                name: name.clone(),
                why: why.into(),
                at: was.at.clone(),
                never,
            });
            continue;
        };
        for why in changes(was, now, defaults) {
            out.push(Break {
                name: name.clone(),
                why,
                at: now.at.clone(),
                never: false,
            });
        }
    }
    out
}

fn changes(was: &Offer, now: &Offer, defaults: [&[String]; 2]) -> Vec<String> {
    let mut out = Vec::new();
    match (&was.what, &now.what) {
        (What::Fn(a), What::Fn(b)) => function(a, b, defaults, &mut out),
        (What::Record(a), What::Record(b)) => record(a, b, &mut out),
        (What::Union(a), What::Union(b)) => union(a, b, &mut out),
        (What::Text(is, a), What::Text(_, b)) => {
            if a != b && !(a.is_empty() || b.is_empty()) {
                out.push(format!("was {is} `{a}` and is now {is} `{b}`"));
            }
        }
        (What::Methods(kind, a), What::Methods(k, b)) if kind == k => methods(kind, a, b, &mut out),
        (What::Agent(can, on), What::Agent(can_now, on_now)) => {
            for cap in can_now.iter().filter(|c| !covered(c, can)) {
                out.push(format!(
                    "`{cap}` is new in its `can`: whoever starts it must now grant it"
                ));
            }
            for (name, sig) in on {
                let mut found = Vec::new();
                match on_now.get(name) {
                    Some(now) => function(sig, now, defaults, &mut found),
                    None => found.push("is gone".into()),
                }
                out.extend(found.into_iter().map(|why| format!("`on {name}`: {why}")));
            }
        }
        (What::Use, _) | (_, What::Use) => {}
        _ => out.push("is now another kind of declaration".into()),
    }
    out
}

/// Whether `caps`, or what they cover, holds `cap` (spec 8.1): `Fs` covers
/// `Fs.read` and `Fs("./data")`.
fn covered(cap: &str, caps: &[String]) -> bool {
    let whole = cap.split('(').next().unwrap_or(cap);
    (caps.iter()).any(|c| c == cap || kavach_driver::cap_covers(c, whole))
}

fn function(was: &Sig, now: &Sig, defaults: [&[String]; 2], out: &mut Vec<String>) {
    if was.kinds != now.kinds {
        out.push(match now.kinds.is_empty() {
            true => format!("is no longer a `{}fn`", was.kinds),
            false => format!("is now a `{}fn`", now.kinds),
        });
    }
    if was.generics != now.generics {
        out.push("its type parameters, or their bounds, changed".into());
    }
    if was.receiver != now.receiver {
        let shown = |r: &str| match r {
            "" => "no `self`".to_string(),
            r => format!("`{r}`"),
        };
        let (a, b) = (shown(was.receiver), shown(now.receiver));
        out.push(format!("took {a} and now takes {b}"));
    }
    parameters(&was.params, &now.params, out);
    if was.gives != now.gives {
        out.push(format!(
            "gave `{}` and now gives `{}`",
            was.gives, now.gives
        ));
    }
    match (was.fails.as_str(), now.fails.as_str()) {
        (a, b) if a == b => {}
        ("", b) => out.push(format!("can now fail, with `{b}`")),
        (a, "") => out.push(format!(
            "no longer fails with `{a}`: a `catch` or `match` of it has nothing to handle"
        )),
        (a, b) => out.push(format!("failed with `{a}` and now fails with `{b}`")),
    }
    let had = [&was.uses[..], defaults[0]].concat();
    for cap in now.uses.iter().filter(|c| !covered(c, &had)) {
        out.push(format!("now uses `{cap}`: whoever calls it must grant it"));
    }
    for rule in now.requires.iter().filter(|r| !was.requires.contains(r)) {
        out.push(format!(
            "`require {rule}` is new: a call that was right may now be refused"
        ));
    }
}

fn parameters(was: &[ParamOf], now: &[ParamOf], out: &mut Vec<String>) {
    let place = |ps: &[ParamOf], name: &str| ps.iter().position(|p| p.name == name);
    // The order of the parameters both have.
    let both = |ps: &'_ [ParamOf], other: &[ParamOf]| -> Vec<String> {
        let names = ps.iter().map(|p| p.name.clone());
        names.filter(|n| place(other, n).is_some()).collect()
    };
    if both(was, now) != both(now, was) {
        out.push("its parameters have another order".into());
    }
    let mut renamed = Vec::new();
    for (i, a) in was.iter().enumerate() {
        let name = &a.name;
        let Some(at) = place(now, name) else {
            // Another name at its place, of the same type.
            match now.get(i) {
                Some(b) if place(was, &b.name).is_none() && a.ty == b.ty => {
                    renamed.push(&b.name);
                    out.push(format!(
                        "the parameter `{name}` is now `{}`: a call that names it breaks",
                        b.name
                    ));
                }
                _ => out.push(format!("the parameter `{name}` is gone")),
            }
            continue;
        };
        let b = &now[at];
        if a.ty != b.ty {
            out.push(format!(
                "the parameter `{name}` was `{}` and is now `{}`",
                a.ty, b.ty
            ));
        }
        if a.inout != b.inout {
            out.push(match b.inout {
                true => format!("the parameter `{name}` is now `inout`"),
                false => format!("the parameter `{name}` is no longer `inout`"),
            });
        }
        if a.secret && !b.secret {
            out.push(format!("the parameter `{name}` no longer takes a secret"));
        }
        if a.has_default && !b.has_default {
            out.push(format!("the parameter `{name}` has no default any more"));
        }
    }
    let last_old = (now.iter()).rposition(|p| place(was, &p.name).is_some());
    for (i, b) in now.iter().enumerate() {
        if place(was, &b.name).is_some() || renamed.contains(&&b.name) {
            continue;
        }
        if !b.has_default {
            out.push(format!(
                "the parameter `{}` is new and has no default",
                b.name
            ));
        } else if last_old.is_some_and(|last| i < last) {
            out.push(format!(
                "the parameter `{}` is new and comes before others: arguments given by place move",
                b.name
            ));
        }
    }
}

fn record(was: &Record, now: &Record, out: &mut Vec<String>) {
    if was.generics != now.generics {
        out.push("its type parameters, or their bounds, changed".into());
    }
    for i in was
        .implements
        .iter()
        .filter(|i| !now.implements.contains(i))
    {
        out.push(format!("no longer implements `{i}`"));
    }
    // Other packages can make one when every field is `pub` (spec 10.1).
    let made = |r: &Record| r.fields.iter().all(|f| f.open == "pub");
    let makes = made(was);
    for (i, a) in was
        .fields
        .iter()
        .enumerate()
        .filter(|(_, f)| !f.open.is_empty())
    {
        let name = &a.name;
        let Some(at) = now.fields.iter().position(|f| f.name == *name) else {
            out.push(format!("the field `{name}` is gone"));
            continue;
        };
        let b = &now.fields[at];
        if b.open.is_empty() {
            out.push(format!("the field `{name}` is no longer `pub`"));
        } else if a.open == "pub" && b.open == "pub(read)" {
            out.push(format!("the field `{name}` can now only be read"));
        }
        if a.ty != b.ty {
            out.push(format!(
                "the field `{name}` was `{}` and is now `{}`",
                a.ty, b.ty
            ));
        }
        if makes && a.has_default && !b.has_default {
            out.push(format!("the field `{name}` has no default any more"));
        }
        if makes && i != at && now.fields.len() >= was.fields.len() {
            out.push(format!("the field `{name}` has another place"));
        }
    }
    if makes {
        let new = |f: &&super::offers::FieldOf| was.fields.iter().all(|a| a.name != f.name);
        for f in now.fields.iter().filter(new) {
            if f.open != "pub" {
                out.push(format!(
                    "the field `{}` is new and not `pub`: other packages can't make one any more",
                    f.name
                ));
            } else if !f.has_default {
                out.push(format!("the field `{}` is new and has no default", f.name));
            }
        }
        for rule in now.rules.iter().filter(|r| !was.rules.contains(r)) {
            out.push(format!(
                "`invariant {rule}` is new: a value that was right may now be refused"
            ));
        }
    }
}

fn union(was: &[(String, String)], now: &[(String, String)], out: &mut Vec<String>) {
    for (name, fields) in was {
        match now.iter().find(|(n, _)| n == name) {
            None => out.push(format!("the variant `{name}` is gone")),
            Some((_, f)) if f != fields => {
                out.push(format!("the variant `{name}{fields}` is now `{name}{f}`"))
            }
            _ => {}
        }
    }
    for (name, _) in now.iter().filter(|(n, _)| was.iter().all(|(o, _)| o != n)) {
        out.push(format!(
            "the variant `{name}` is new, so a `match` may no longer cover every case"
        ));
    }
}

type Asked = BTreeMap<String, (String, bool)>;

fn methods(kind: &str, was: &Asked, now: &Asked, out: &mut Vec<String>) {
    for (name, (signature, _)) in was {
        match now.get(name) {
            None => out.push(format!("the method `{name}` is gone")),
            Some((s, _)) if s != signature => {
                out.push(format!("the method `{name}` has another signature"));
            }
            _ => {}
        }
    }
    for (name, (_, may_leave)) in now {
        if !was.contains_key(name) && !may_leave {
            out.push(format!(
                "the method `{name}` is new: what implements the {kind} doesn't have it"
            ));
        }
    }
}
