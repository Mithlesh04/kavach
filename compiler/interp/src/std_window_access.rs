// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A window's accessibility tree in the interpreter (spec 14.22.8), kept
//! and checked by `kavach_runtime_window`, as native code does; under
//! `kavach test`, on the fake window (spec 11.5).

use crate::interp::Interp;
use crate::value::{Eval, Value};
use kavach_ast::Span;
use kavach_runtime_window as win;
use std::rc::Rc;

impl<'a> Interp<'a> {
    /// `window.access_id`, `access_numbers_id` and `access_texts_id`.
    pub(crate) fn window_access_call(
        &mut self,
        name: &str,
        args: &[Value<'a>],
        span: Span,
    ) -> Eval<'a> {
        let n = match args.first() {
            Some(Value::Int(n, _)) => (*n).clamp(i64::MIN as i128, i64::MAX as i128) as i64,
            _ => 0,
        };
        let fake = self.faking("Window").then(|| self.fake.clone()).flatten();
        match name {
            "access_id" => {
                let numbers: Vec<f64> = match args.get(1) {
                    Some(Value::List(xs)) => (xs.iter())
                        .map(|x| match x {
                            Value::Float(f) => *f,
                            _ => 0.0,
                        })
                        .collect(),
                    _ => Vec::new(),
                };
                let texts: Vec<String> = match args.get(2) {
                    Some(Value::List(xs)) => (xs.iter())
                        .map(|x| match x {
                            Value::Str(s) => s.to_string(),
                            _ => String::new(),
                        })
                        .collect(),
                    _ => Vec::new(),
                };
                let done = match fake {
                    Some(world) => match world.borrow_mut().windows.access(n) {
                        Some(tree) => tree.apply(&numbers, &texts).map(|_| ()),
                        None => Ok(()),
                    },
                    None => win::set_access(n, &numbers, &texts),
                };
                match done {
                    Ok(()) => Ok(Value::Unit),
                    Err(why) => {
                        Err(self.panic(format!("a broken accessibility tree: {why}"), span))
                    }
                }
            }
            "access_numbers_id" => {
                let numbers = match fake {
                    Some(world) => (world.borrow_mut().windows.access(n))
                        .map(|t| t.numbers())
                        .unwrap_or_default(),
                    None => win::access_numbers(n),
                };
                Ok(Value::List(Rc::new(
                    numbers.into_iter().map(Value::Float).collect(),
                )))
            }
            _ => {
                let texts = match fake {
                    Some(world) => (world.borrow_mut().windows.access(n))
                        .map(|t| t.texts())
                        .unwrap_or_default(),
                    None => win::access_texts(n),
                };
                Ok(Value::List(Rc::new(
                    texts.iter().map(|t| self.str_value(t)).collect(),
                )))
            }
        }
    }
}
