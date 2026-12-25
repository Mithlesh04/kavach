// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `std.app` in the interpreter (spec 14.30): folders and crash reports
//! from `kavach_runtime_core::app`, dialogs from `kavach_runtime_dialog`,
//! as native code does, and opening with the system's program from
//! `kavach_runtime_process`, as notifications and the system's secret
//! store are. Under `kavach test` folders are fake paths and no folder
//! is made, nothing is opened, no notification is shown, and the
//! secret store is a fake one in memory.

use crate::interp::Interp;
use crate::value::{Eval, Flow, Value};
use kavach_ast::Span;
use kavach_runtime_core::app::{self, Kind};

impl<'a> Interp<'a> {
    /// `app.dir_id`, `folder_id`, `crash_id`, `dialog_id`, `machine_text_id`,
    /// `keep_awake_id`, `open_id`, `notify_id` and the `secret_..._id` calls.
    #[cfg_attr(not(feature = "system"), allow(unused_variables))]
    pub(crate) fn app_call(&mut self, name: &str, args: &[Value<'a>], span: Span) -> Eval<'a> {
        let int = |i: usize| match args.get(i) {
            Some(Value::Int(n, _)) => *n as i64,
            _ => 0,
        };
        let text = |i: usize| match args.get(i) {
            Some(Value::Str(s)) => s.to_string(),
            _ => String::new(),
        };
        let fail = |me: &Self, why: String| {
            let reason = me.str_value(&why);
            Flow::Fail(me.builtin_variant("AppError", "Unavailable", vec![("reason", reason)]))
        };
        // The program's own folder (spec 14.30): a path, real under
        // `kavach test` too, as the program's arguments are.
        if name == "folder_id" {
            return Ok(self.str_value(&app::program_folder()));
        }
        // The person's languages and region (spec 14.30), facts of the
        // machine; a fake `System` (11.5, 11.8) gives `["en-US"]` and `US`.
        #[cfg(feature = "system")]
        if name == "machine_text_id" {
            let text = match self.faking("System") {
                true => kavach_runtime_process::locale::faked(int(0)).to_string(),
                false => kavach_runtime_process::machine::text(int(0)),
            };
            return Ok(self.str_value(&text));
        }
        // Keeping the screen awake (spec 14.30): nothing under a fake
        // `Window` (11.5), nor in a build without the system's parts.
        if name == "keep_awake_id" {
            #[cfg(feature = "system")]
            if !self.faking("Window") {
                let on = matches!(args.first(), Some(Value::Bool(true)));
                kavach_runtime_process::awake::keep(on);
            }
            return Ok(Value::Unit);
        }
        // A link or file handed to the system's program (spec 14.30),
        // unless the target or this code's `Process` refuses it. Under
        // `kavach test` nothing is opened (11.5).
        #[cfg(feature = "system")]
        if name == "open_id" {
            use kavach_runtime_process::open;
            let target = text(0);
            let opened = match open::refused(&target, &self.fs_scopes) {
                Some(why) => Err(why),
                None if self.no_changes || self.dry_run => {
                    self.dry_note("app.open", &format!("{target:?}"));
                    Ok(())
                }
                None => open::open(&target),
            };
            return match opened {
                Ok(()) => Ok(Value::Unit),
                Err(why) => Err(fail(self, why)),
            };
        }
        // A notification (spec 14.30): none under a fake `Window` (11.5),
        // which succeeds; a build without the system's parts has none.
        if name == "notify_id" {
            if self.faking("Window") {
                self.dry_note("app.notify", &format!("{:?}", text(0)));
                return Ok(Value::Unit);
            }
            #[cfg(feature = "system")]
            let shown = kavach_runtime_process::notify::show(&text(0), &text(1));
            #[cfg(not(feature = "system"))]
            let shown: Result<(), String> =
                Err("the playground has no notifications: run this program with kavach run".into());
            return match shown {
                Ok(()) => Ok(Value::Unit),
                Err(why) => Err(fail(self, why)),
            };
        }
        // The system's secret store (spec 14.30).
        #[cfg(feature = "system")]
        if name.starts_with("secret_") {
            return self
                .secret_call(name, [text(0), text(1), text(2)])
                .map_err(|why| fail(self, why));
        }
        // Under `kavach test` with `Window` faked, a dialog shows nothing:
        // the person cancels (spec 14.30, 11.5).
        if name == "dialog_id" && self.faking("Window") {
            return Ok(self.str_value(""));
        }
        // Under `kavach test` the files are fake (11.5): no real folder is
        // made, and no report would be written. Nor in a dry run (8.5),
        // whose folder is made in its own files.
        if self.dry_run && name != "dialog_id" {
            let kind = [Kind::Data, Kind::Config, Kind::Cache][int(0).clamp(0, 2) as usize];
            let folder = match name {
                "dir_id" => app::folder_path(kind, &text(1)),
                _ => Ok(text(0)),
            };
            let made = folder.and_then(|path| self.dry_folder(&path).map(|()| path));
            return match (made, name) {
                (Ok(path), "dir_id") => Ok(self.str_value(&path)),
                (Ok(_), _) => Ok(Value::Unit),
                (Err(why), _) => Err(fail(self, why)),
            };
        }
        if self.faking("Fs") && name != "dialog_id" {
            if name != "dir_id" {
                return Ok(Value::Unit);
            }
            let kind = [Kind::Data, Kind::Config, Kind::Cache][int(0).clamp(0, 2) as usize];
            return match app::fake_folder(kind, &text(1)) {
                Ok(path) => Ok(self.str_value(&path)),
                Err(why) => Err(fail(self, why)),
            };
        }
        Ok(match name {
            "dir_id" => {
                let kind = [Kind::Data, Kind::Config, Kind::Cache][int(0).clamp(0, 2) as usize];
                match app::folder(kind, &text(1)) {
                    Ok(path) => self.str_value(&path),
                    Err(why) => return Err(fail(self, why)),
                }
            }
            "crash_id" => match app::crash_reports(&text(0), &self.c.path) {
                Ok(()) => Value::Unit,
                Err(why) => return Err(fail(self, why)),
            },
            // The dialog waits on the runtime's pool, as a file call does,
            // so the other tasks go on meanwhile (spec 14.30, 9.7).
            #[cfg(feature = "system")]
            _ => {
                let (which, title, asked) = (int(0), text(1), text(2));
                let show = move || kavach_runtime_dialog::show(which, &title, &asked);
                let got = self.off_worker(span, show)?;
                self.str_value(&got)
            }
            // A build without dialogs refused the call (`left_out.rs`).
            #[cfg(not(feature = "system"))]
            _ => unreachable!("`app.{name}` is refused before it is called"),
        })
    }

    /// `app.secret_get_id`, `secret_set_id` and `secret_remove_id` with
    /// the service, the name and the value (spec 14.30): the machine's
    /// store, or under `kavach test` the case's or the test's fake one
    /// (11.5, 11.8), which checks names and values as the real one does.
    /// A value found is a list of one, nothing found an empty list.
    #[cfg(feature = "system")]
    fn secret_call(&mut self, name: &str, args: [String; 3]) -> Result<Value<'a>, String> {
        use kavach_runtime_process::keychain;
        let [service, key, value] = args;
        let fake = self.fake.clone().filter(|_| self.faking("Keychain"));
        if let Some(call) = match name {
            "secret_set_id" => Some("app.secret_set"),
            "secret_remove_id" => Some("app.secret_remove"),
            _ => None,
        } {
            self.dry_note(call, &format!("{service:?}, {key:?}"));
        }
        let found = match fake {
            Some(world) => {
                let given = (name == "secret_set_id").then_some(value.as_str());
                if let Some(why) = keychain::refused(&service, &key, given) {
                    return Err(why);
                }
                let secrets = &mut world.borrow_mut().secrets;
                let at = (service, key);
                match name {
                    "secret_get_id" => secrets.get(&at).cloned(),
                    "secret_set_id" => secrets.insert(at, value).and(None),
                    _ => secrets.remove(&at).and(None),
                }
            }
            // A test never reaches the machine's store, even where nothing
            // is faked (an `example`).
            None if self.no_changes => {
                return Err("the system's secret store isn't reached under `kavach test`".into());
            }
            None => match name {
                "secret_get_id" => keychain::get(&service, &key)?,
                "secret_set_id" => keychain::set(&service, &key, &value).map(|()| None)?,
                _ => keychain::remove(&service, &key).map(|()| None)?,
            },
        };
        Ok(match name {
            "secret_get_id" => {
                let found = found.iter().map(|v| self.str_value(v)).collect();
                Value::List(std::rc::Rc::new(found))
            }
            _ => Value::Unit,
        })
    }
}
