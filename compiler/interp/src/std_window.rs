// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `std.window` in the interpreter (spec 14.22), from
//! `kavach_runtime_window`, as native code does: windows by number; and
//! `std.input`'s gamepads (spec 14.26), from `kavach_runtime_input`.
//! Under `kavach test`, from the fakes of `fake_window.rs` (spec 11.5).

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
                        let reason = self.str_value(&why);
                        return Err(Flow::Fail(self.builtin_variant(
                            "WindowError",
                            "Unavailable",
                            vec![("reason", reason)],
                        )));
                    }
                }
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
            "monitors_id" => Value::List(Rc::new(
                crate::fake_window::MONITOR
                    .map(Value::Float)
                    .to_vec()
                    .into(),
            )),
            "monitor_names_id" => {
                drop(world);
                Value::List(Rc::new(vec![self.str_value("Fake")].into()))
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
            // The title, the caret, the input method, the locked pointer
            // and pixels from `present` (spec 14.22.5) show nothing here.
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

/// The capabilities a `test` block fakes (spec 11.8), `with Fs = fake`
/// or `with Window = fake(events: [...])`, and those events.
pub(crate) fn test_fakes(
    with: &[(kavach_ast::Ident, kavach_ast::Expr)],
) -> (Vec<String>, Option<&kavach_ast::Expr>) {
    use kavach_ast::ExprKind;
    let is_fake = |e: &kavach_ast::Expr| matches!(&e.kind, ExprKind::Name(n) if n.name == "fake");
    let mut fakes = Vec::new();
    let mut events = None;
    for (capability, value) in with {
        match &value.kind {
            _ if is_fake(value) => fakes.push(capability.name.clone()),
            ExprKind::Call { callee, args, .. } if is_fake(callee) => {
                fakes.push(capability.name.clone());
                let named =
                    |a: &&kavach_ast::Arg| a.name.as_ref().is_some_and(|n| n.name == "events");
                events = events.or(args.iter().find(named).map(|a| &a.value));
            }
            _ => {}
        }
    }
    (fakes, events)
}

impl<'a> Interp<'a> {
    /// A list of `Event`s, as the runtime numbers them (spec 11.8).
    pub(crate) fn script_of(&self, events: &Value<'a>) -> Vec<crate::fake_window::Raw> {
        let Value::List(items) = events else {
            return Vec::new();
        };
        items.iter().filter_map(raw_event).collect()
    }
}

/// One `Event` as the runtime numbers it: the inverse of `event_of` in
/// `std.window`.
fn raw_event(e: &Value<'_>) -> Option<crate::fake_window::Raw> {
    let Value::Variant { name, fields, .. } = e else {
        return None;
    };
    let get = |n: &str| fields.iter().find(|f| &*f.name == n).map(|f| &f.value);
    let num = |n: &str| match get(n) {
        Some(Value::Int(v, _)) => *v as f64,
        Some(Value::Float(f)) => *f,
        Some(Value::Bool(b)) => f64::from(u8::from(*b)),
        _ => 0.0,
    };
    let text = |n: &str| match get(n) {
        Some(Value::Str(s)) => s.to_string(),
        _ => String::new(),
    };
    // Shift 1, Ctrl 2, Alt 4, the Windows or Command key 8.
    let mods = match get("modifiers") {
        Some(Value::Record { fields, .. }) => {
            [("shift", 1.0), ("ctrl", 2.0), ("alt", 4.0), ("meta", 8.0)]
                .iter()
                .filter(|(k, _)| {
                    (fields.iter()).any(|f| &*f.name == *k && f.value == Value::Bool(true))
                })
                .map(|(_, bit)| bit)
                .sum()
        }
        _ => 0.0,
    };
    let (kind, a, b, more, t) = match &**name {
        "Closed" => (0, 0.0, 0.0, [0.0, 0.0], String::new()),
        "Resized" => (1, num("width"), num("height"), [0.0, 0.0], String::new()),
        "Scaled" => (2, num("factor"), 0.0, [0.0, 0.0], String::new()),
        "Focused" => (3, num("on"), 0.0, [0.0, 0.0], String::new()),
        "Key" => {
            let t = format!("{}\t{}", text("key"), text("name"));
            (4, num("down"), num("repeat"), [mods, 0.0], t)
        }
        "Text" => (5, 0.0, 0.0, [0.0, 0.0], text("text")),
        "MouseMoved" => (6, num("x"), num("y"), [mods, 0.0], String::new()),
        "MouseButton" => (
            7,
            num("button"),
            num("down"),
            [num("clicks"), mods],
            String::new(),
        ),
        "Wheel" => (8, num("x"), num("y"), [num("pixels"), mods], text("phase")),
        "Motion" => (9, num("x"), num("y"), [0.0, 0.0], String::new()),
        "PadConnected" => (10, num("pad"), 0.0, [0.0, 0.0], text("name")),
        "PadGone" => (11, num("pad"), 0.0, [0.0, 0.0], String::new()),
        "PadButton" => (12, num("pad"), num("down"), [0.0, 0.0], text("button")),
        "PadAxis" => (13, num("pad"), num("value"), [0.0, 0.0], text("axis")),
        "Touch" => {
            let t = format!("{} {} {}", text("phase"), num("id"), num("pressure"));
            (14, num("x"), num("y"), [0.0, 0.0], t)
        }
        "Redraw" => (15, 0.0, 0.0, [0.0, 0.0], String::new()),
        "Woken" => (16, 0.0, 0.0, [0.0, 0.0], String::new()),
        "MouseEntered" => (17, 0.0, 0.0, [0.0, 0.0], String::new()),
        "MouseLeft" => (18, 0.0, 0.0, [0.0, 0.0], String::new()),
        "Composing" => (19, num("from"), num("to"), [0.0, 0.0], text("text")),
        "Moved" => (20, num("x"), num("y"), [0.0, 0.0], String::new()),
        "FileHovered" => (21, 0.0, 0.0, [0.0, 0.0], text("path")),
        "FileDropped" => (22, 0.0, 0.0, [0.0, 0.0], text("path")),
        "PreferencesChanged" => (24, 0.0, 0.0, [0.0, 0.0], String::new()),
        _ => (23, 0.0, 0.0, [0.0, 0.0], String::new()),
    };
    Some(crate::fake_window::Raw::new(kind, a, b, more, &t))
}
