// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A `test` block's fakes (spec 11.8): the capabilities it fakes, and the
//! events it gives a fake window, `fake(events: [...])`, as the runtime
//! numbers them. Apart from `std_window.rs`, so a build without windows
//! (the browser playground, decision 0170) still runs tests.

use crate::interp::Interp;
use crate::value::Value;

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
