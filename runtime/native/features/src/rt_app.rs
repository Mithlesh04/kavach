// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `std.app` in native code (spec 14.30, decision 0118): the program's
//! folders and crash reports from `kavach_runtime_core::app`, the
//! system's secret store from `kavach_runtime_process::keychain`, and the
//! dialogs from `kavach_runtime_dialog`, as the interpreter does. The
//! dialogs have an entry of their own, so only a program that shows one
//! links `rfd` (decision 0024).

use crate::heap::{new_str, release};
use crate::rt::type_of;
use crate::rt_errors::set_error;
use crate::shapes::str_of;
use kavach_kir::{RtOp, Shape};
use kavach_runtime_core::app::{self, Kind};

/// Leaves `why` as an `AppError.Unavailable` for `kv_take_error`; also
/// `app.open`'s, in `rt_run.rs`.
pub(crate) fn fail(why: &str) -> i64 {
    if let Some(ty) = crate::shapes::find_union("AppError", "Unavailable") {
        let text = crate::shapes::new_text(why, crate::heap::first_of(&Shape::Str));
        set_error(crate::rt_json::new_variant(
            ty,
            "Unavailable",
            &[text as u64],
        ));
    }
    0
}

/// The text `p` (owned).
fn take(p: i64) -> String {
    let t = str_of(p);
    release(p);
    t
}

/// The system's secret store (spec 14.30): `a` the service, `b` the
/// name and, to keep, `c` the value (all owned). A value found is a list
/// of one, nothing found an empty list. A native test that uses
/// `Keychain` isn't run (spec 11.2), so this always reaches the machine's.
fn secret(op: RtOp, a: i64, b: i64, c: i64, code: i64) -> i64 {
    use kavach_runtime_process::keychain;
    let (service, name) = (take(a), take(b));
    match op {
        RtOp::AppSecretGet => match keychain::get(&service, &name) {
            Ok(found) => {
                let item = match crate::heap::shape(type_of(code)) {
                    Shape::List(t) => *t,
                    _ => kavach_kir::Type::I64,
                };
                let found = found.into_iter().map(|v| new_str(v, item) as u64).collect();
                crate::heap::alloc_slots(type_of(code), 0, found)
            }
            Err(why) => fail(&why),
        },
        RtOp::AppSecretSet => {
            let value = take(c);
            keychain::set(&service, &name, &value).map_or_else(|why| fail(&why), |()| 0)
        }
        _ => keychain::remove(&service, &name).map_or_else(|why| fail(&why), |()| 0),
    }
}

// `AppDir`: `a` the kind, `b` the name (owned). `AppFolder`: nothing.
// `AppCrashReports`: `a` the folder (owned). The secret store's ops: `secret`.
crate::rt_data::entry!(kv_rt_app, |op, a, b, c, code, _line| {
    if matches!(
        op,
        RtOp::AppSecretGet | RtOp::AppSecretSet | RtOp::AppSecretRemove
    ) {
        return secret(op, a, b, c, code);
    }
    // The program's own folder (spec 14.30), under a fake `Fs` too.
    if matches!(op, RtOp::AppFolder) {
        return new_str(app::program_folder(), type_of(code));
    }
    // Under `kavach test`'s `Fs` fake (spec 11.2), as in the interpreter:
    // no real folder is made, and no report would be written.
    if crate::rt_fake_fs::disk().is_some() {
        return match op {
            RtOp::AppDir => {
                let kind = [Kind::Data, Kind::Config, Kind::Cache][a.clamp(0, 2) as usize];
                match app::fake_folder(kind, &take(b)) {
                    Ok(path) => new_str(path, type_of(code)),
                    Err(why) => fail(&why),
                }
            }
            _ => {
                release(a);
                0
            }
        };
    }
    match op {
        RtOp::AppDir => {
            let kind = [Kind::Data, Kind::Config, Kind::Cache][a.clamp(0, 2) as usize];
            match app::folder(kind, &take(b)) {
                Ok(path) => new_str(path, type_of(code)),
                Err(why) => fail(&why),
            }
        }
        _ => match app::crash_reports(&take(a), crate::rt::main_file()) {
            Ok(()) => {
                // Only a program that asks for reports links the walker.
                app::find_running_with(crate::crash_stack::running);
                0
            }
            Err(why) => fail(&why),
        },
    }
});

// `a` is which dialog, `b` its title and `c` its text (both owned). The
// dialog waits on the runtime's pool, as a file call does, so the other
// tasks go on meanwhile (spec 14.30, 9.7).
crate::rt_data::entry!(kv_rt_dialog, |_op, a, b, c, code, line| {
    if let Some(cancelled) = crate::rt_fake_window::dialog(b, c, code) {
        return cancelled;
    }
    let (title, text) = (take(b), take(c));
    let show = move || kavach_runtime_dialog::show(a, &title, &text);
    new_str(crate::rt_waits::off_worker(line, show), type_of(code))
});
