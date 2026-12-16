// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `kavach test --keep` (spec 11.4): a found case that now passes becomes
//! an `example` clause on its function, so the fixed bug is documented
//! where people read the function. The example says what the call gives
//! now: `example f(x) == result`, or `example f(x) fails error`.

use super::TestOptions;
use super::found::{can_save, write_case};
use crate::interp::Interp;
use crate::value::Flow;
use std::path::PathBuf;

/// What `--keep` found: examples to add, the cases that stay found, and
/// why some stay.
#[derive(Debug, Default)]
pub struct Kept {
    /// The start of the function's name, and the clause to add to it.
    pub examples: Vec<(u32, String)>,
    /// Each module's file of found cases, with the cases that stay in it.
    pub remaining: Vec<(PathBuf, Vec<String>)>,
    pub notes: Vec<String>,
    /// Whether a case still fails, as a failing test does (spec 11.4).
    pub failing: bool,
}

impl<'a> Interp<'a> {
    pub(crate) fn keep_found(&mut self, opts: &TestOptions) -> Kept {
        let (targets, _) = self.targets(opts.module);
        let mut kept = Kept::default();
        // Each module's found cases (spec 11.4), the entry file's first.
        let mut files: Vec<(PathBuf, Vec<&super::Target<'a>>)> = Vec::new();
        for t in &targets {
            let Some(file) = self.found_file(opts, t) else {
                continue;
            };
            match files.iter_mut().find(|(f, _)| *f == file) {
                Some((_, all)) => all.push(t),
                None => files.push((file, vec![t])),
            }
        }
        for (file, targets) in files {
            let stay = self.keep_module(&targets, Self::saved_cases(&file), opts, &mut kept);
            kept.remaining.push((file, stay));
        }
        self.filled.clear();
        kept
    }

    /// The `saved` found cases of one module, whose functions are
    /// `targets`: the examples and notes go in `kept`, and it gives the
    /// cases that stay found.
    fn keep_module(
        &mut self,
        targets: &[&super::Target<'a>],
        saved: Vec<String>,
        opts: &TestOptions,
        kept: &mut Kept,
    ) -> Vec<String> {
        let mut remaining = Vec::new();
        for line in saved {
            let target =
                (targets.iter().copied()).find(|t| line.starts_with(&format!("{}(", t.name)));
            // Values of its type parameters are of the types filled in.
            self.filled = target.map(|t| t.filled.clone()).unwrap_or_default();
            let Some((t, args)) = target.and_then(|t| Some((t, self.read_case(t, &line)?))) else {
                kept.notes
                    .push(format!("{line}: no function takes this case any more"));
                remaining.push(line);
                continue;
            };
            let call = if t.has_self {
                let method = t.name.rsplit('.').next().unwrap_or_default();
                let rest: Vec<String> = args[1..].iter().map(|a| self.code_of(a)).collect();
                format!("{}.{method}({})", self.code_of(&args[0]), rest.join(", "))
            } else {
                write_case(self, &t.name, &args)
            };
            let clause = match self.call_case(t, &args, opts.step_budget) {
                Ok(_) if t.f.ret.is_none() => {
                    Err("it returns nothing, and an example needs a value".to_string())
                }
                Ok(v) if can_save(&v) => Ok(format!("example {call} == {}", self.code_of(&v))),
                Err(Flow::Fail(e)) if can_save(&e) => {
                    Ok(format!("example {call} fails {}", self.code_of(&e)))
                }
                Err(Flow::Panic(_, span)) if t.f.requires.iter().any(|r| r.span == span) => {
                    Err("it no longer meets the function's `require`".into())
                }
                Err(Flow::Panic(m, _)) => {
                    kept.failing = true;
                    Err(format!("it still fails ({m}): fix the function first"))
                }
                _ => Err("its result can't be written as code".to_string()),
            };
            match clause {
                Ok(c) => kept.examples.push((t.f.name.span.start, c)),
                Err(why) => {
                    kept.notes.push(format!("{line}: {why}"));
                    remaining.push(line);
                }
            }
        }
        remaining
    }
}
