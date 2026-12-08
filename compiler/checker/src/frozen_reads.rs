// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Which functions only read a parameter (spec 2.20), worked out once
//! every body is checked: a frozen value goes where a `T` is written only
//! to those. And where a sealed value is read as its `T`, for code
//! generation.

use crate::checker::Checker;
use crate::ty::Ty;
use kavach_ast::Code;
use kavach_ast::visit::VisitMut;
use kavach_ast::*;
use kavach_resolver::DefId;
use std::collections::{HashMap, HashSet};
use uses::{Uses, key};

mod uses;

pub(crate) type Types = HashMap<(u32, u32), Ty>;
pub(crate) type Memo = HashMap<(DefId, Option<usize>), Result<(), Why>>;

/// What a function does with a parameter other than read it, with the
/// code a message that says so has.
pub(crate) type Why = (Code, String);

impl Checker<'_> {
    /// Every frozen value given where a `T` is written: an error unless
    /// the function only reads that parameter.
    pub(crate) fn check_frozen_passes(&mut self, file: &File) {
        if !self.frozen.used {
            return;
        }
        let types: Types = (self.expr_types.iter())
            .map(|(s, t)| ((s.start, s.end), t.clone()))
            .collect();
        self.frozen
            .reads
            .extend(crate::frozen_sealed::sealed_reads(self, file, &types));
        let passed = std::mem::take(&mut self.frozen.passed);
        if passed.is_empty() && self.frozen.given.is_empty() {
            return;
        }
        let mut fns = HashMap::new();
        for item in &file.items {
            collect_fns(self, item, &mut fns);
        }
        let mut memo = Memo::new();
        for p in passed {
            let Err((why_code, why)) = only_reads(self, &fns, &types, &mut memo, p.callee, p.param)
            else {
                continue;
            };
            let callee = self.res.defs[p.callee].name.clone();
            let fix = match p.sealed {
                true => format!("`{}.unfreeze(key: …)`", p.value),
                false => format!("`{}.unfreeze()`", p.value),
            };
            let (code, message) = match p.param {
                None => (
                    why_code,
                    format!(
                        "`{}` is frozen, so its methods may only read `self`, and `{callee}` {why}: call it on {fix}, a copy that can change (spec 2.20)",
                        p.value
                    ),
                ),
                // A frozen value where a plain type is written: the wrong
                // type, unless the reason is a name that isn't there.
                Some(_) => (
                    match why_code {
                        Code::UnknownName => Code::UnknownName,
                        _ => Code::TypeMismatch,
                    },
                    format!(
                        "`{}` is frozen, so it goes where a plain type is written only to a function that only reads that parameter, and `{callee}` {why}: pass {fix}, or make the parameter a `Frozen<…>` (spec 2.20)",
                        p.value
                    ),
                ),
            };
            self.error(p.span, code, message);
        }
        self.check_given_fns(&fns, &types, &mut memo);
    }
}

pub(crate) fn collect_fns<'f>(c: &Checker, item: &'f Item, out: &mut HashMap<DefId, &'f FnDecl>) {
    let methods: &[Item] = match &item.kind {
        ItemKind::Fn(f) => {
            if let Some(&def) = c.decl.get(&f.name.span.start) {
                out.insert(def, f);
            }
            return;
        }
        ItemKind::Type(t) => match &t.body {
            TypeBody::Record(r) => &r.methods,
            _ => return,
        },
        ItemKind::Extend(e) => &e.methods,
        _ => return,
    };
    for m in methods {
        collect_fns(c, m, out);
    }
}

/// Whether function `def` only reads parameter `param` (`None` for
/// `self`); `Err` says what it does instead. A call back into a function
/// being worked out counts as reading.
pub(crate) fn only_reads(
    c: &Checker,
    fns: &HashMap<DefId, &FnDecl>,
    types: &Types,
    memo: &mut Memo,
    def: DefId,
    param: Option<usize>,
) -> Result<(), Why> {
    if let Some(known) = memo.get(&(def, param)) {
        return known.clone();
    }
    memo.insert((def, param), Ok(()));
    let result = (|| {
        let f = (fns.get(&def)).ok_or((Code::TypeMismatch, "is not known here".to_string()))?;
        let body = (f.body.as_ref()).ok_or((Code::TypeMismatch, "has no body here".to_string()))?;
        let target = match param {
            None => Target::SelfValue,
            Some(i) => {
                let p = (f.params.iter().filter(|p| p.name.name != "self"))
                    .nth(i)
                    .ok_or((Code::UnknownName, "has no such parameter".to_string()))?;
                if p.is_inout {
                    let why = format!("changes `{}`: it is `inout`", p.name.name);
                    return Err((Code::Check, why));
                }
                Target::Param(
                    *c.decl
                        .get(&p.name.span.start)
                        .ok_or((Code::UnknownName, "has no such parameter".to_string()))?,
                )
            }
        };
        let name = match param {
            Some(i) => (f.params.iter().filter(|p| p.name.name != "self"))
                .nth(i)
                .map_or("it".to_string(), |p| p.name.name.clone()),
            None => "self".to_string(),
        };
        let body = Expr {
            kind: ExprKind::Block(body.clone()),
            span: body.span,
        };
        body_reads(c, fns, types, memo, &body, target, name)
    })();
    memo.insert((def, param), result.clone());
    result
}

/// Whether `body`, a function's or a lambda's, only reads `target`,
/// named `name` in a message; `Err` says what it does instead.
pub(crate) fn body_reads(
    c: &Checker,
    fns: &HashMap<DefId, &FnDecl>,
    types: &Types,
    memo: &mut Memo,
    body: &Expr,
    target: Target,
    name: String,
) -> Result<(), Why> {
    let mut uses = Uses::new(c, types, target, name);
    uses.expr(&mut body.clone());
    let passed: HashSet<_> = uses.calls.iter().map(|(s, ..)| key(*s)).collect();
    if let Some((bad, shown)) =
        (uses.all.iter()).find(|(s, _)| !uses.ok.contains(&key(*s)) && !passed.contains(&key(*s)))
    {
        return Err(uses
            .why
            .get(&key(*bad))
            .cloned()
            .unwrap_or_else(|| (Code::TypeMismatch, format!("gives {shown} back"))));
    }
    for (_, shown, callee, p) in std::mem::take(&mut uses.calls) {
        if let Err((code, why)) = only_reads(c, fns, types, memo, callee, p) {
            let g = &c.res.defs[callee].name;
            return Err((code, format!("passes {shown} to `{g}`, which {why}")));
        }
    }
    Ok(())
}

pub(crate) enum Target {
    Param(DefId),
    SelfValue,
}
