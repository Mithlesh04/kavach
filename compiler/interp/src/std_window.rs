// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `std.window` in the interpreter (spec 14.22), from
//! `kavach_runtime_window`, as native code does: windows by number; and
//! `std.input`'s gamepads (spec 14.26), from `kavach_runtime_input`.
//! Under `kavach test`, from the fakes of `kavach_runtime_core::fake_window`
//! (spec 11.5).

use crate::interp::Interp;
use crate::value::{Eval, Flow, Value};
use kavach_ast::Span;
use kavach_checker::Prim;
use kavach_runtime_window as win;
use std::rc::Rc;
use std::sync::Arc;

impl<'a> Interp<'a> {
    /// `window.open_id`, `events_id` and the rest, with every argument
    /// given.
    pub(crate) fn window_call(&mut self, name: &str, args: &[Value<'a>], span: Span) -> Eval<'a> {
        let int = |i: usize| match args.get(i) {
            Some(Value::Int(n, _)) => (*n).clamp(i64::MIN as i128, i64::MAX as i128) as i64,
            _ => 0,
        };
        let flag = |i: usize| matches!(args.get(i), Some(Value::Bool(true)));
        let text = |i: usize| match args.get(i) {
            Some(Value::Str(s)) => s.to_string(),
            _ => String::new(),
        };
        // A list of whole numbers, as `open_id` and `set_id` take.
        let ints = |i: usize| match args.get(i) {
            Some(Value::List(xs)) => (xs.iter())
                .map(|x| match x {
                    Value::Int(n, _) => (*n).clamp(i64::MIN as i128, i64::MAX as i128) as i64,
                    _ => 0,
                })
                .collect(),
            _ => Vec::new(),
        };
        // The accessibility tree, real or fake (spec 14.22.8).
        if name.starts_with("access_") {
            return self.window_access_call(name, args, span);
        }
        let n = int(0);
        // Under `kavach test`, windows live in memory (spec 11.5).
        if self.faking("Window") {
            // Pixels are dropped, but a window with a GPU screen can't
            // take them (spec 14.22.5).
            if name == "present_id"
                && let Some(world) = self.fake.clone()
                && !world.borrow_mut().windows.draw_by(n, true)
            {
                return Err(self.panic(win::PRESENT_AFTER_SCREEN, span));
            }
            return Ok(self.fake_window_call(name, (n, int(1)), &ints, &flag));
        }
        Ok(match name {
            "open_id" => match win::open(&text(0), &ints(1)) {
                Ok(id) => Value::Int(i128::from(id), Prim::Int),
                Err(why) => {
                    let reason = self.str_value(&why);
                    return Err(Flow::Fail(self.builtin_variant(
                        "WindowError",
                        "Unavailable",
                        vec![("reason", reason)],
                    )));
                }
            },
            "events_id" => {
                if flag(1) {
                    self.wait_for_events(n, span)?;
                }
                self.flush();
                let numbers = win::take_numbers(n, flag(1));
                Value::List(Rc::new(numbers.into_iter().map(Value::Float).collect()))
            }
            "texts_id" => {
                let texts = win::texts(n).iter().map(|t| self.str_value(t)).collect();
                Value::List(Rc::new(texts))
            }
            "size_id" => {
                let (w, h) = win::size(n);
                let both = [w, h].map(|v| Value::Int(i128::from(v), Prim::Int));
                Value::List(Rc::new(both.to_vec().into()))
            }
            "scale_id" => Value::Float(win::scale(n)),
            // Window settings changed, and asked about (spec 14.22.3).
            "set_id" => {
                win::set(n, int(1), ints(2));
                Value::Unit
            }
            "monitors_id" => {
                let numbers = win::monitor_numbers().into_iter().map(Value::Float);
                Value::List(Rc::new(numbers.collect()))
            }
            "monitor_names_id" => {
                let names = win::monitor_names()
                    .iter()
                    .map(|t| self.str_value(t))
                    .collect();
                Value::List(Rc::new(names))
            }
            "preferences_id" => {
                let numbers = win::preference_numbers().into_iter().map(Value::Float);
                Value::List(Rc::new(numbers.collect()))
            }
            "info_id" => {
                let got = win::info(n, int(1));
                let got = got
                    .into_iter()
                    .map(|v| Value::Int(i128::from(v), Prim::Int));
                Value::List(Rc::new(got.collect()))
            }
            "listen_id" => {
                win::listen_input(n);
                Value::Unit
            }
            "set_title_id" => {
                win::set_title(n, &text(1));
                Value::Unit
            }
            "set_fullscreen_id" => {
                win::set_fullscreen(n, flag(1));
                Value::Unit
            }
            "lock_cursor_id" => {
                win::lock_cursor(n, flag(1));
                Value::Unit
            }
            "wake_id" => {
                win::wake(n);
                Value::Unit
            }
            "text_input_id" => {
                win::set_text_input(n, flag(1));
                Value::Unit
            }
            // A picture of the program's own pixels (spec 14.22.5).
            "present_id" => {
                let pixels: Vec<u8> = match args.get(1) {
                    Some(Value::List(xs)) => (xs.iter())
                        .map(|x| match x {
                            Value::Int(b, _) => *b as u8,
                            _ => 0,
                        })
                        .collect(),
                    _ => Vec::new(),
                };
                let size = ints(2);
                let side = |k: usize| size.get(k).copied().unwrap_or(0);
                match win::present(n, &pixels, side(0), side(1)) {
                    Ok(()) => Value::Unit,
                    Err(win::PresentError::Misuse(why)) => return Err(self.panic(why, span)),
                    Err(win::PresentError::Unavailable(why)) => {
                        return Err(self.window_unavailable(&why));
                    }
                }
            }
            // The menu bar, or a menu at a place (spec 14.22.9).
            "menu_id" => {
                let texts: Vec<String> = match args.get(1) {
                    Some(Value::List(xs)) => (xs.iter())
                        .map(|x| match x {
                            Value::Str(t) => t.to_string(),
                            _ => String::new(),
                        })
                        .collect(),
                    _ => Vec::new(),
                };
                let at: Vec<f64> = match args.get(2) {
                    Some(Value::List(xs)) => (xs.iter())
                        .map(|x| match x {
                            Value::Float(f) => *f,
                            _ => 0.0,
                        })
                        .collect(),
                    _ => Vec::new(),
                };
                let place = (at.len() == 2).then(|| (at[0], at[1]));
                match win::menu(n, &texts, place) {
                    Ok(()) => Value::Unit,
                    Err(why) => return Err(self.window_unavailable(&why)),
                }
            }
            // Dragged out to another program, waited for (spec 14.22.7).
            "drag_out_id" => {
                let files: Vec<String> = match args.get(1) {
                    Some(Value::List(xs)) => (xs.iter())
                        .map(|x| match x {
                            Value::Str(f) => f.to_string(),
                            _ => String::new(),
                        })
                        .collect(),
                    _ => Vec::new(),
                };
                Value::Int(i128::from(win::drag_out(n, &files, &text(2))), Prim::Int)
            }
            "caret_id" => {
                let part = |k: usize| match args.get(1) {
                    Some(Value::List(xs)) => match xs.get(k) {
                        Some(Value::Float(f)) => *f,
                        _ => 0.0,
                    },
                    _ => 0.0,
                };
                win::set_caret(n, [part(0), part(1), part(2), part(3)]);
                Value::Unit
            }
            _ => {
                win::close(n);
                Value::Unit
            }
        })
    }

    /// A `WindowError.Unavailable` with `why`, to fail with.
    fn window_unavailable(&mut self, why: &str) -> Flow<'a> {
        let reason = self.str_value(why);
        Flow::Fail(self.builtin_variant("WindowError", "Unavailable", vec![("reason", reason)]))
    }

    /// Waits until window `n` has an event or is closed, while other
    /// tasks run (spec 14.22); without tasks, `take` waits alone.
    fn wait_for_events(&mut self, n: i64, span: Span) -> Result<(), Flow<'a>> {
        let Some(sched) = self.tasks.as_ref().map(|t| Arc::clone(&t.sched)) else {
            return Ok(());
        };
        while !win::ready(n) {
            self.flush();
            let me = self.task;
            let (wait, waker) = (sched.next_wait(me), Arc::clone(&sched));
            if !win::on_event(n, Box::new(move || waker.wake_from_thread(me, wait))) {
                continue;
            }
            if let Err(stop) = sched.wait_io(me, None) {
                return Err(self.stopped(stop, span));
            }
        }
        Ok(())
    }

    /// `input.pads_id`, `names_id`, `rumble_id` and `start_id`.
    pub(crate) fn input_call(&mut self, name: &str, args: &[Value<'a>]) -> Eval<'a> {
        use kavach_runtime_input as input;
        // Under `kavach test`, no real pad is read (spec 11.5).
        if self.faking("Input") {
            return Ok(self.fake_input_call(name));
        }
        Ok(match name {
            "pads_id" => {
                let numbers = input::pad_numbers();
                Value::List(Rc::new(numbers.into_iter().map(Value::Float).collect()))
            }
            "names_id" => {
                let names = input::names().iter().map(|t| self.str_value(t)).collect();
                Value::List(Rc::new(names))
            }
            "rumble_id" => {
                let pad = match args.first() {
                    Some(Value::Int(n, _)) => *n as i64,
                    _ => -1,
                };
                let part = |k: usize| match args.get(1) {
                    Some(Value::List(m)) => match m.get(k) {
                        Some(Value::Float(f)) => *f,
                        _ => 0.0,
                    },
                    _ => 0.0,
                };
                let ms = match args.get(2) {
                    Some(Value::Int(n, _)) => (*n).clamp(0, 60_000) as i64,
                    _ => 0,
                };
                input::rumble_pad(pad, part(0), part(1), ms);
                Value::Unit
            }
            _ => {
                input::start();
                Value::Unit
            }
        })
    }
}

impl<'a> Interp<'a> {
    /// A `std.window` call on the case's fake windows (spec 11.5).
    fn fake_window_call(
        &mut self,
        name: &str,
        (n, second): (i64, i64),
        ints: &dyn Fn(usize) -> Vec<i64>,
        flag: &dyn Fn(usize) -> bool,
    ) -> Value<'a> {
        let Some(world) = self.fake.clone() else {
            return Value::Unit;
        };
        let mut world = world.borrow_mut();
        let w = &mut world.windows;
        let whole = |v: Vec<i64>| {
            let items = v.into_iter().map(|x| Value::Int(i128::from(x), Prim::Int));
            Value::List(Rc::new(items.collect()))
        };
        match name {
            "open_id" => Value::Int(i128::from(w.open(&ints(1))), Prim::Int),
            "events_id" => {
                let numbers = w.events(n, flag(1)).into_iter().flat_map(|e| e.numbers);
                Value::List(Rc::new(numbers.map(Value::Float).collect()))
            }
            "texts_id" => {
                let texts = w.texts(n);
                drop(world);
                Value::List(Rc::new(texts.iter().map(|t| self.str_value(t)).collect()))
            }
            "size_id" => {
                let (x, y) = w.size(n);
                whole(vec![x, y])
            }
            "scale_id" => Value::Float(1.0),
            "set_id" => {
                w.set(n, second, &ints(2));
                Value::Unit
            }
            "monitors_id" => {
                let numbers = crate::fake_window::MONITORS.iter().flatten().copied();
                Value::List(Rc::new(numbers.map(Value::Float).collect()))
            }
            "monitor_names_id" => {
                drop(world);
                let names = crate::fake_window::MONITOR_NAMES.iter();
                Value::List(Rc::new(names.map(|t| self.str_value(t)).collect()))
            }
            // Never the machine's (spec 11.5).
            "preferences_id" => {
                let numbers = w.preferences().into_iter().map(Value::Float);
                Value::List(Rc::new(numbers.collect()))
            }
            "info_id" => whole(w.info(n, second)),
            "listen_id" => {
                w.listen(n);
                Value::Unit
            }
            "set_fullscreen_id" => {
                w.set_fullscreen(n, flag(1));
                Value::Unit
            }
            "wake_id" => {
                w.wake(n);
                Value::Unit
            }
            "close_id" => {
                w.close(n);
                Value::Unit
            }
            // No one drops: a test never drags to the machine's other
            // programs (spec 14.22.7).
            "drag_out_id" => Value::Int(i128::from(win::DRAG_CANCELLED), Prim::Int),
            // The title, the caret, the input method, the locked pointer,
            // pixels from `present` (spec 14.22.5) and menus (spec
            // 14.22.9) show nothing here; no one picks from a menu.
            _ => Value::Unit,
        }
    }

    /// A `std.input` call with no real pad (spec 11.5): the case's
    /// generated pads, which rumble at nothing.
    fn fake_input_call(&mut self, name: &str) -> Value<'a> {
        let pads = match &self.fake {
            Some(world) if matches!(name, "pads_id" | "names_id") => {
                world.borrow_mut().windows.pads()
            }
            _ => return Value::Unit,
        };
        match name {
            "pads_id" => Value::List(Rc::new(pads.0.into_iter().map(Value::Float).collect())),
            _ => Value::List(Rc::new(pads.1.iter().map(|t| self.str_value(t)).collect())),
        }
    }
}
