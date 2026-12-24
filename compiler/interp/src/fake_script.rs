// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A `test` block's fakes (spec 11.8): the capabilities it fakes, and the
//! events it gives a fake window, `fake(events: [...])`, as the runtime
//! numbers them, its tray's clicks (`fake(tray: [...])`), or the
//! machine's changes it gives `system.events`. Apart from `std_window.rs`, so a build without windows
//! (the browser playground, decision 0170) still runs tests.

use crate::interp::Interp;
use crate::value::Value;

/// A `test` block's scripted answers: those left, and how many were given.
pub(crate) type Answers<'a> = (std::collections::VecDeque<Value<'a>>, usize);

/// The capabilities a `test` block fakes (spec 11.8), `with Fs = fake`
/// or `with Window = fake(events: [...])`, and each one's events: a
/// window's, or the machine's changes (`System`, 14.25).
pub(crate) fn test_fakes(
    with: &[(kavach_ast::Ident, kavach_ast::Expr)],
) -> (Vec<String>, Vec<(String, &kavach_ast::Expr)>) {
    use kavach_ast::ExprKind;
    let is_fake = |e: &kavach_ast::Expr| matches!(&e.kind, ExprKind::Name(n) if n.name == "fake");
    let mut fakes = Vec::new();
    let mut events = Vec::new();
    for (capability, value) in with {
        match &value.kind {
            _ if is_fake(value) => fakes.push(capability.name.clone()),
            ExprKind::Call { callee, args, .. } if is_fake(callee) => {
                fakes.push(capability.name.clone());
                // `tray:`, a fake `Window`'s tray clicks (14.30), as `Tray`.
                for a in args {
                    match a.name.as_ref().map(|n| n.name.as_str()) {
                        Some("events") => events.push((capability.name.clone(), &a.value)),
                        Some("frames") => events.push(("Frames".to_string(), &a.value)),
                        Some("tray") => events.push(("Tray".to_string(), &a.value)),
                        // `answers:`, `Ai`'s scripted answers (11.8).
                        Some("answers") => events.push(("Ai".to_string(), &a.value)),
                        // `vars:`, `Env`'s variables (11.8).
                        Some("vars") => events.push(("Env".to_string(), &a.value)),
                        _ => {}
                    }
                }
            }
            _ => {}
        }
    }
    if empties_env(with) {
        fakes.extend(empty_env());
    }
    (fakes, events)
}

/// What a `test` block scripted that native code is handed (spec 11.2).
#[derive(Default)]
pub(crate) struct NativeScript {
    /// Its fake window's events and its tray's clicks, as text.
    pub(crate) window: String,
    /// The variables of `with Env = fake(vars: {...})`.
    pub(crate) vars: Vec<(String, String)>,
}

/// Whether a `test` block's environment is the empty one (spec 11.8): it
/// says nothing of `Env`, or fills it itself with `fake(vars: {...})`.
fn empties_env(with: &[(kavach_ast::Ident, kavach_ast::Expr)]) -> bool {
    (with.iter().filter(|(c, _)| c.name == "Env"))
        .all(|(_, v)| matches!(v.kind, kavach_ast::ExprKind::Call { .. }))
}

/// The fakes of a `test` block whose environment is the empty one.
fn empty_env() -> [String; 2] {
    ["Env", kavach_runtime_core::env_file::EMPTY_ENV].map(str::to_string)
}

/// What a `test` block run in native code is told of its `with`: each
/// capability it names, `REAL_ENV` for `with Env = real`, and the empty
/// environment without one.
pub(crate) fn native_fakes(with: &[(kavach_ast::Ident, kavach_ast::Expr)]) -> Vec<String> {
    let mut names: Vec<String> = (with.iter())
        .filter(|(_, v)| is_fake_word(v))
        .map(|(c, _)| match c.name == "Env" && asks_real(with, "Env") {
            true => REAL_ENV.to_string(),
            false => c.name.clone(),
        })
        .collect();
    if empties_env(with) {
        names.extend(empty_env());
    }
    names
}

/// `with Env = real` among a native test's fakes.
pub const REAL_ENV: &str = "RealEnv";

/// The implementations a `test` block gives capabilities (spec 11.8),
/// `with Payments = FakePayments()`, by the capability's key: its name,
/// or `pay.Payments` when `shop` declares a `Payments` too.
pub(crate) fn implementations<'w>(
    res: &kavach_resolver::Resolution,
    with: &'w [(kavach_ast::Ident, kavach_ast::Expr)],
) -> Vec<(String, &'w kavach_ast::Expr)> {
    (with.iter())
        .filter(|(_, value)| !is_fake_word(value))
        .map(|(c, value)| (res.with_key(c), value))
        .collect()
}

/// Whether a `with`'s value is `fake`, `fake(…)` or `real`, not an
/// implementation.
pub(crate) fn is_fake_word(value: &kavach_ast::Expr) -> bool {
    use kavach_ast::ExprKind;
    let word = |e: &kavach_ast::Expr| matches!(&e.kind, ExprKind::Name(n) if n.name == "fake" || n.name == "real");
    match &value.kind {
        ExprKind::Call { callee, .. } => word(callee),
        _ => word(value),
    }
}

/// Whether a `test` block asks a real model, `with Ai = real` (spec
/// 11.8); without it, each `ask` gives a generated answer.
pub(crate) fn real_ai(with: &[(kavach_ast::Ident, kavach_ast::Expr)]) -> bool {
    asks_real(with, "Ai")
}

/// Whether a `test` block says `with <wanted> = real`.
fn asks_real(with: &[(kavach_ast::Ident, kavach_ast::Expr)], wanted: &str) -> bool {
    with.iter().any(|(capability, value)| {
        capability.name == wanted
            && matches!(&value.kind, kavach_ast::ExprKind::Name(n) if n.name == "real")
    })
}

impl<'a> Interp<'a> {
    /// The answers of `with Ai = fake(answers: [...])` (spec 11.8), each
    /// worked out on its own: they may be of different types.
    pub(crate) fn answers_of(
        &mut self,
        e: &'a kavach_ast::Expr,
    ) -> Result<Vec<Value<'a>>, crate::value::Flow<'a>> {
        match &e.kind {
            kavach_ast::ExprKind::List(items) => items.iter().map(|x| self.eval(x)).collect(),
            _ => Ok(Vec::new()),
        }
    }

    /// The variables of `with Env = fake(vars: {...})` (spec 11.8). A
    /// name no variable can have would never be found, so it is a panic.
    pub(crate) fn vars_of(
        &mut self,
        vars: &Value<'a>,
        span: kavach_ast::Span,
    ) -> Result<Vec<(String, String)>, crate::value::Flow<'a>> {
        let Value::Map(map) = vars else {
            return Ok(Vec::new());
        };
        let text = |v: &Value<'a>| match v {
            Value::Str(s) => s.to_string(),
            v => v.display(),
        };
        let vars: Vec<_> = (map.entries.iter())
            .map(|(k, v)| (text(k), text(v)))
            .collect();
        let wrong = |(n, _): &&(String, String)| !kavach_runtime_core::env_file::is_name(n);
        match vars.iter().find(wrong) {
            Some((name, _)) => Err(self.panic(
                format!("`{name}` is not a variable name: letters, digits and `_` (spec 10.13)"),
                span,
            )),
            None => Ok(vars),
        }
    }

    /// The next scripted answer of a `test` block (spec 11.8) for an
    /// `ask` whose answer is a `t`: checked as a model's answer is (8.4),
    /// or an `AiError` the `ask` fails with. `None` without a script.
    pub(crate) fn scripted_answer(
        &mut self,
        t: &kavach_checker::Ty,
        span: kavach_ast::Span,
    ) -> Option<crate::value::Eval<'a>> {
        let script = self.ai_script.clone()?;
        let (n, given, answer) = {
            let (left, given) = &mut *script.borrow_mut();
            (*given - left.len() + 1, *given, left.pop_front())
        };
        let Some(answer) = answer else {
            let why = format!("the test's scripted answers ran out ({given} given)");
            return Some(Err(self.panic(why, span)));
        };
        let ai_error = self.c.resolution.std_type("AiError");
        if matches!(&answer, Value::Variant { union, .. } if Some(*union) == ai_error) {
            return Some(Err(crate::value::Flow::Fail(answer)));
        }
        let tree = crate::json_encode::json_named(&answer, &self.unions);
        if let Ok(v) = self.decode(&tree, t, "") {
            return Some(Ok(v));
        }
        let want = kavach_checker::show_type(t, &self.c.resolution);
        let why = format!(
            "scripted answer {n} ({}) is not a valid `{want}` for this `ask` (spec 11.8)",
            answer.display()
        );
        Some(Err(self.panic(why, span)))
    }

    /// A list of `Event`s, as the runtime numbers them, one a frame
    /// (spec 11.8).
    pub(crate) fn script_of(&self, events: &Value<'a>) -> Vec<Vec<crate::fake_window::Raw>> {
        let Value::List(items) = events else {
            return Vec::new();
        };
        items
            .iter()
            .filter_map(raw_event)
            .map(|e| vec![e])
            .collect()
    }

    /// A list of frames, each a list of `Event`s, as the runtime numbers
    /// them (`frames:`, spec 11.8).
    pub(crate) fn frames_of(&self, frames: &Value<'a>) -> Vec<Vec<crate::fake_window::Raw>> {
        let Value::List(items) = frames else {
            return Vec::new();
        };
        let frame = |f: &Value<'a>| match f {
            Value::List(events) => events.iter().filter_map(raw_event).collect(),
            _ => Vec::new(),
        };
        items.iter().map(frame).collect()
    }

    /// A list of `SystemEvent`s (spec 14.25), each its name and text, as
    /// the runtime gives the machine's changes.
    pub(crate) fn system_script_of(
        &self,
        events: &Value<'a>,
    ) -> std::collections::VecDeque<[String; 2]> {
        let Value::List(items) = events else {
            return std::collections::VecDeque::new();
        };
        items.iter().filter_map(system_row).collect()
    }
}

/// The clicks of a list of `TrayEvent`s (spec 14.30), as the runtime
/// numbers them: the inverse of `click_of` in `std.app.tray`.
pub(crate) fn tray_script_of(events: &Value<'_>) -> Vec<i64> {
    let Value::List(items) = events else {
        return Vec::new();
    };
    let number = |e: &Value<'_>| match e {
        Value::Variant { name, .. } => match &**name {
            "Clicked" => Some(1),
            "DoubleClicked" => Some(2),
            "RightClicked" => Some(3),
            _ => None,
        },
        _ => None,
    };
    items.iter().filter_map(number).collect()
}

/// One `SystemEvent` as the runtime gives it: its name, then its one
/// field as text (`""` for none); the inverse of `event_of` in
/// `std.system`.
fn system_row(e: &Value<'_>) -> Option<[String; 2]> {
    let Value::Variant { name, fields, .. } = e else {
        return None;
    };
    let text = match fields.first().map(|f| &f.value) {
        Some(Value::Str(s)) => s.to_string(),
        Some(Value::Int(n, _)) => n.to_string(),
        Some(Value::Bool(b)) => b.to_string(),
        _ => String::new(),
    };
    Some([name.to_string(), text])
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
    // A window's state, numbered as `std.window`'s `WindowState` is.
    let state = match get("state") {
        Some(Value::Variant { name, .. }) => match &**name {
            "Minimized" => 1.0,
            "Maximized" => 2.0,
            "Fullscreen" => 3.0,
            _ => 0.0,
        },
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
        "FileHovered" => (21, num("x"), num("y"), [0.0, 0.0], text("path")),
        "FileDropped" => (22, num("x"), num("y"), [0.0, 0.0], text("path")),
        "PreferencesChanged" => (24, 0.0, 0.0, [0.0, 0.0], String::new()),
        "StateChanged" => (25, state, 0.0, [0.0, 0.0], String::new()),
        "Pinch" => (26, num("scale"), 0.0, [0.0, 0.0], text("phase")),
        "Rotate" => (27, num("degrees"), 0.0, [0.0, 0.0], text("phase")),
        "AccessAction" => (28, num("id"), 0.0, [0.0, 0.0], text("action")),
        "MenuChosen" => (29, 0.0, 0.0, [0.0, 0.0], text("id")),
        "Covered" => (30, num("on"), 0.0, [0.0, 0.0], String::new()),
        _ => (23, 0.0, 0.0, [0.0, 0.0], String::new()),
    };
    Some(crate::fake_window::Raw::new(kind, a, b, more, &t))
}
