// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `std.time` (spec 14.4): clocks, sleeping, intervals and timers. A wait
//! lets other tasks run (`task_waits.rs`).

use crate::interp::Interp;
use crate::value::{Eval, Value};
use kavach_ast::{Expr, Span};
use kavach_checker::Prim;
use kavach_runtime_core::fake_clock::Clock;
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::OnceLock;
use std::time::Instant;

/// A test's frozen clock (spec 14.4): what `now_ms` and `monotonic_ms`
/// give, moved on only by sleeping, as native code's fake clock.
pub(crate) type Frozen = Option<Rc<RefCell<Clock>>>;

/// Milliseconds since 1970-01-01 UTC, by the wall clock.
pub(crate) fn wall_ms() -> i128 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as i128)
}

/// The milliseconds of a `Duration` value (0 for anything else).
fn duration_ms(v: Option<&Value<'_>>) -> u64 {
    match v {
        Some(Value::Record { fields, .. }) => match fields.first().map(|f| &f.value) {
            Some(Value::Int(ms, _)) => (*ms).max(0) as u64,
            _ => 0,
        },
        _ => 0,
    }
}

impl<'a> Interp<'a> {
    pub(crate) fn time_call(&mut self, name: &str, args: Vec<Value<'a>>, span: Span) -> Eval<'a> {
        if name == "machine_text_id" {
            return Ok(self.local_zone(args.first()));
        }
        // A fake clock counts milliseconds (11.5): nanoseconds go through it.
        if matches!(name, "monotonic_ns" | "sleep_ns")
            && (self.frozen.is_some() || self.faking("Clock"))
        {
            return self.fake_ns(name, args, span);
        }
        if let Some(v) = self.frozen_call(name, &args) {
            return Ok(v);
        }
        // A generated test's clock (spec 11.5): sleeping moves it on.
        if self.faking("Clock") {
            let ms = match (name, args.first()) {
                ("sleep_ms", Some(Value::Int(ms, _))) => *ms,
                ("sleep", d) => duration_ms(d) as i128,
                _ => 0,
            };
            match name {
                "now_ms" | "sleep_ms" | "sleep" => {
                    let now = self.fake_clock(ms);
                    if name == "now_ms" {
                        return Ok(now.unwrap_or(Value::Unit));
                    }
                    return Ok(Value::Unit);
                }
                "monotonic_ms" => return Ok(self.fake_monotonic().unwrap_or(Value::Unit)),
                _ => {}
            }
        }
        Ok(match ("time", name) {
            // In a durable handler, the time the journal has (spec 8.5);
            // in a recorded or replayed run, the run's (10.18).
            ("time", "now_ms") => {
                let wall = self.recorded_int("time.now_ms()", wall_ms, span)?;
                let ms = self.journaled_time("time.now_ms", wall, span)?;
                Value::Int(ms, Prim::Int)
            }
            ("time", "zone_offset") => match (args.first(), args.get(1)) {
                (Some(Value::Str(zone)), Some(Value::Int(ms, _))) => {
                    let ms = (*ms).clamp(i64::MIN as i128, i64::MAX as i128) as i64;
                    match kavach_runtime_core::zones::offset_seconds(zone, ms) {
                        Some(s) => Value::Int(s as i128, Prim::Int),
                        None => Value::None,
                    }
                }
                _ => Value::None,
            },
            ("time", "monotonic_ms") => {
                static START: OnceLock<Instant> = OnceLock::new();
                let live = || START.get_or_init(Instant::now).elapsed().as_millis() as i128;
                Value::Int(
                    self.recorded_int("time.monotonic_ms()", live, span)?,
                    Prim::Int,
                )
            }
            ("time", "sleep_ms") => {
                if let Some(Value::Int(ms, _)) = args.first() {
                    self.sleep_ms((*ms).max(0), span)?;
                }
                Value::Unit
            }
            ("time", "monotonic_ns") => {
                let live = || i128::from(kavach_runtime_core::fine_clock::monotonic_ns());
                Value::Int(
                    self.recorded_int("time.monotonic_ns()", live, span)?,
                    Prim::Int,
                )
            }
            // Slept to a millisecond before, then spun (spec 14.4).
            ("time", "sleep_ns") => {
                if let Some(Value::Int(ns, _)) = args.first() {
                    let ns = (*ns).clamp(0, i128::from(i64::MAX)) as i64;
                    let (sleep, end) = kavach_runtime_core::fine_clock::plan(ns);
                    self.sleep_ms(sleep.as_millis() as i128, span)?;
                    if !kavach_runtime_core::journal::run::replaying() {
                        kavach_runtime_core::fine_clock::spin_until(end);
                    }
                }
                Value::Unit
            }
            ("time", "every_ms") => match args.first() {
                Some(Value::Int(ms, _)) => Value::Ticker((*ms).max(0) as u64),
                _ => Value::Ticker(0),
            },
            ("time", "after") => {
                let ms = duration_ms(args.first());
                let f = args.get(1).cloned().unwrap_or(Value::Unit);
                let work = crate::tasks::Work::After(ms, f, span);
                return self.spawn_work(work, span);
            }
            // A `Duration` is its milliseconds (spec 14.4).
            ("time", "sleep" | "every") => {
                let ms = duration_ms(args.first());
                if name == "every" {
                    Value::Ticker(ms)
                } else {
                    self.sleep_ms(ms as i128, span)?;
                    Value::Unit
                }
            }
            _ => return Err(self.panic(format!("std.time has no function `{name}`"), span)),
        })
    }
}

impl<'a> Interp<'a> {
    /// `time.local_zone()`'s name, fact `which` of the machine (spec
    /// 14.4): on a frozen clock the zone the test gave, `UTC` on a fake
    /// one (11.5), and in a build without the system's parts (the
    /// browser playground).
    fn local_zone(&self, which: Option<&Value<'a>>) -> Value<'a> {
        let which = match which {
            Some(Value::Int(n, _)) => (*n).clamp(i64::MIN as i128, i64::MAX as i128) as i64,
            _ => -1,
        };
        if let Some(clock) = &self.frozen {
            return self.str_value(clock.borrow().zone());
        }
        let zone = if self.faking("Clock") {
            None
        } else {
            machine_text(which)
        };
        self.str_value(zone.as_deref().unwrap_or("UTC"))
    }
}

/// Fact `which` of the machine as text, or `None` in a build without
/// the system's parts.
#[cfg(feature = "system")]
fn machine_text(which: i64) -> Option<String> {
    Some(kavach_runtime_process::machine::text(which))
}

#[cfg(not(feature = "system"))]
fn machine_text(_: i64) -> Option<String> {
    None
}

impl<'a> Interp<'a> {
    /// Waits `ms` milliseconds.
    fn sleep_ms(&mut self, ms: i128, span: Span) -> Result<(), crate::value::Flow<'a>> {
        let at = Instant::now() + std::time::Duration::from_millis(ms.max(0) as u64);
        self.journaled_sleep(at, span)
    }

    /// Waits until `at`. In a durable handler the wait's end goes into the
    /// journal, so after a restart only what is left is waited for, never
    /// more (spec 8.5, decision 0062).
    pub(crate) fn journaled_sleep(
        &mut self,
        at: Instant,
        span: Span,
    ) -> Result<(), crate::value::Flow<'a>> {
        let now = Instant::now();
        // Whole milliseconds, rounded up, so a wait never ends early.
        let ms = at
            .saturating_duration_since(now)
            .as_micros()
            .div_ceil(1_000) as i128;
        // A generated test's clock, or a frozen one, moves on at once
        // (spec 11.5, 14.4).
        if self.fake_wait(ms) {
            return Ok(());
        }
        // A replayed run doesn't wait again (spec 10.18), but other tasks
        // still get their turn.
        if self.recorded_sleep(span)? {
            return self.sleep_until(now, span);
        }
        let wall = wall_ms();
        let due = self.journaled_time("time.sleep", wall + ms, span)?;
        let left = (due - wall).clamp(0, ms);
        let until = match left == ms {
            true => at,
            false => now + std::time::Duration::from_millis(left as u64),
        };
        self.sleep_until(until, span)
    }
}

impl<'a> Interp<'a> {
    /// `5.seconds` (spec 14.4): a `Duration`, when `base` is a whole number
    /// and `name` a unit.
    fn duration_of(&mut self, n: Value<'a>, factor: i64, span: Span) -> Eval<'a> {
        let factor = Value::Int(factor as i128, kavach_checker::Prim::Int);
        let ms = self.arith(kavach_ast::BinaryOp::Mul, n, factor, span)?;
        let Some(def) = self.c.resolution.std_type("Duration") else {
            return Err(self.panic("`Duration` is missing", span));
        };
        Ok(Value::Record {
            def,
            args: None,
            life: None,
            name: "Duration".into(),
            fields: vec![crate::value::Field {
                name: "ms".into(),
                value: ms,
                secret: false,
            }],
        })
    }

    pub(crate) fn duration(
        &mut self,
        base: &'a Expr,
        name: &kavach_ast::Ident,
        span: Span,
    ) -> Option<Eval<'a>> {
        let (_, factor) = kavach_checker::DURATION_UNITS
            .iter()
            .find(|(u, _)| *u == name.name)?;
        let int = matches!(
            self.value_ty(base),
            Some(kavach_checker::Ty::Prim(kavach_checker::Prim::Int))
        ) || matches!(base.kind, kavach_ast::ExprKind::Int(_));
        if !int {
            return None;
        }
        Some(
            self.eval(base)
                .and_then(|n| self.duration_of(n, *factor, span)),
        )
    }
}

impl<'a> Interp<'a> {
    /// A wait of `ms` on a fake clock, a generated test's (11.5) or a
    /// frozen one (14.4): the clock moves on at once, as `sleep` moves
    /// it, for `every`'s rounds and `after` too. Whether it was one.
    pub(crate) fn fake_wait(&mut self, ms: i128) -> bool {
        if self.faking("Clock") {
            self.fake_clock(ms);
            return true;
        }
        let Some(clock) = &self.frozen else {
            return false;
        };
        let ms = ms.clamp(0, i128::from(i64::MAX)) as i64;
        clock.borrow_mut().sleep_ms(ms);
        true
    }

    /// `time.freeze`, and the clock calls a frozen clock answers (spec
    /// 14.4). A second `freeze` moves only the wall clock, as a person
    /// changing the machine's clock would.
    fn frozen_call(&mut self, name: &str, args: &[Value<'a>]) -> Option<Value<'a>> {
        let int = |v: &i128| (*v).clamp(i128::from(i64::MIN), i128::from(i64::MAX)) as i64;
        let value = |n: i64| Some(Value::Int(i128::from(n), Prim::Int));
        if name == "freeze" {
            // The moment, and the zone if one is given, in either order.
            let (mut ms, mut zone) = (0, "UTC".to_string());
            for a in args {
                match a {
                    Value::Int(n, _) => ms = int(n),
                    Value::Record { fields, .. } => {
                        zone = fields.first().map_or(zone, |f| f.value.display());
                    }
                    _ => {}
                }
            }
            let clock = self.frozen.get_or_insert_with(Rc::default);
            clock.borrow_mut().freeze(ms, &zone);
            return Some(Value::Unit);
        }
        let mut c = self.frozen.as_ref()?.borrow_mut();
        match (name, args.first()) {
            ("sleep_ms", Some(Value::Int(ms, _))) => c.sleep_ms(int(ms)),
            ("sleep", d) => c.sleep_ms(duration_ms(d) as i64),
            ("now_ms", _) => return value(c.now_ms()),
            ("monotonic_ms", _) => return value(c.monotonic_ms()),
            _ => return None,
        }
        Some(Value::Unit)
    }
}

impl<'a> Interp<'a> {
    /// `monotonic_ns` and `sleep_ns` on a fake clock, which counts
    /// milliseconds: the clock's milliseconds as nanoseconds, and a wait
    /// rounded up to whole milliseconds.
    fn fake_ns(&mut self, name: &str, args: Vec<Value<'a>>, span: Span) -> Eval<'a> {
        if name == "monotonic_ns" {
            return Ok(match self.time_call("monotonic_ms", Vec::new(), span)? {
                Value::Int(ms, p) => Value::Int(ms.saturating_mul(1_000_000), p),
                other => other,
            });
        }
        let ns = match args.first() {
            Some(Value::Int(ns, _)) => (*ns).clamp(0, i128::from(i64::MAX)) as i64,
            _ => 0,
        };
        let ms = kavach_runtime_core::fake_clock::whole_ms(ns);
        let ms = Value::Int(i128::from(ms), Prim::Int);
        self.time_call("sleep_ms", vec![ms], span)
    }
}
