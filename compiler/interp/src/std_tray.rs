// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `app.tray` and `tray.events` in the interpreter (spec 14.30): a tray
//! icon from `kavach_runtime_process::tray`, by its number, as native
//! code does; waiting for a click lets other tasks take their turns
//! (9.7), as waiting for a change on the machine does. Under a fake
//! `Window` (11.5, 11.8) nothing is shown: the trays have numbers below
//! 0, and the first one hears the clicks the test scripted.

use crate::interp::Interp;
use crate::value::{Eval, Flow, Value};
use kavach_ast::Span;
use kavach_checker::Prim;

impl<'a> Interp<'a> {
    /// `app.tray_open_id(width, pixels, tooltip)`, `tray_next_id(id)`
    /// and `tray_close_id(id)`.
    pub(crate) fn tray_call(&mut self, name: &str, args: &[Value<'a>], span: Span) -> Eval<'a> {
        let id = match args.first() {
            Some(Value::Int(n, _)) => (*n).clamp(i64::MIN as i128, i64::MAX as i128) as i64,
            _ => 0,
        };
        let int = |n: i64| Value::Int(i128::from(n), Prim::Int);
        let fake = self.fake.clone().filter(|_| self.faking("Window"));
        match (name, fake) {
            ("tray_open_id", Some(world)) => {
                let mut w = world.borrow_mut();
                w.trays += 1;
                Ok(int(-w.trays))
            }
            // The first tray hears the scripted clicks; the others none.
            ("tray_next_id", Some(world)) => {
                let next = (id == -1).then(|| world.borrow_mut().tray_clicks.pop_front());
                Ok(int(next.flatten().unwrap_or(0)))
            }
            (_, Some(_)) => Ok(Value::Unit),
            // A tray of a fake `Window` outlived its test: it hears nothing.
            (_, None) if id < 0 && name != "tray_open_id" => Ok(match name {
                "tray_next_id" => int(0),
                _ => Value::Unit,
            }),
            #[cfg(feature = "system")]
            (_, None) => self.real_tray(name, id, args, span),
            #[cfg(not(feature = "system"))]
            (_, None) => {
                let _ = span;
                let why = "the playground has no tray icons: run this program with kavach run";
                Err(Flow::Fail(self.builtin_variant(
                    "AppError",
                    "Unavailable",
                    vec![("reason", self.str_value(why))],
                )))
            }
        }
    }

    /// The machine's tray.
    #[cfg(feature = "system")]
    fn real_tray(&mut self, name: &str, id: i64, args: &[Value<'a>], span: Span) -> Eval<'a> {
        use kavach_runtime_process::tray;
        match name {
            "tray_open_id" => {
                let pixels: Vec<u8> = match args.get(1) {
                    Some(Value::Bytes(b)) => b.to_vec(),
                    _ => Vec::new(),
                };
                let tooltip = match args.get(2) {
                    Some(Value::Str(s)) => s.to_string(),
                    _ => String::new(),
                };
                let width = usize::try_from(id).unwrap_or(0);
                match tray::open(width, &pixels, &tooltip) {
                    Ok(n) => Ok(Value::Int(i128::from(n), Prim::Int)),
                    Err(why) => {
                        let reason = self.str_value(&why);
                        let e = self.builtin_variant(
                            "AppError",
                            "Unavailable",
                            vec![("reason", reason)],
                        );
                        Err(Flow::Fail(e))
                    }
                }
            }
            "tray_next_id" => {
                let click = self.next_click(id, span)?;
                Ok(Value::Int(click.map_or(0, |c| c as i128), Prim::Int))
            }
            _ => {
                tray::close(id);
                Ok(Value::Unit)
            }
        }
    }

    /// Tray `id`'s next click, waiting for one while other tasks run;
    /// `None` once the tray is gone.
    #[cfg(feature = "system")]
    fn next_click(
        &mut self,
        id: i64,
        span: Span,
    ) -> Result<Option<kavach_runtime_process::tray::Click>, Flow<'a>> {
        use kavach_runtime_process::tray;
        use std::sync::Arc;
        loop {
            let seen = tray::count(id);
            if let Some(c) = tray::next(id) {
                return Ok(Some(c));
            }
            if !tray::is_open(id) {
                return Ok(None);
            }
            let Some(sched) = self.tasks.as_ref().map(|t| Arc::clone(&t.sched)) else {
                std::thread::sleep(std::time::Duration::from_millis(1));
                continue;
            };
            self.flush();
            let me = self.task;
            let (wait, waker) = (sched.next_wait(me), Arc::clone(&sched));
            let wake = Box::new(move || waker.wake_from_thread(me, wait));
            if !tray::on_event(id, seen, wake) {
                continue;
            }
            if let Err(stop) = sched.wait_io(me, None) {
                return Err(self.stopped(stop, span));
            }
        }
    }
}
