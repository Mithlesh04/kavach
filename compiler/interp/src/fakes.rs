// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The fakes of `Fs` and `Clock` in generated tests (spec 11.5): a case
//! never touches the real world. Files live in memory, on a disk that is
//! full for some paths (`kavach_runtime_core::fake_fs`, native code's
//! too), and the clock moves only when the case sleeps (the network is
//! `fake_net.rs`). What a case finds is decided from its arguments, so
//! the same case finds the same world again (when shrinking, or replaying
//! found cases).

use crate::interp::Interp;
use crate::value::{Eval, Value};
use kavach_checker::Prim;
use std::rc::Rc;

/// What the case's clipboard holds: text, a picture, or HTML with its
/// text, one at a time, as on a real clipboard (spec 14.17).
#[derive(Clone, Debug)]
pub(crate) enum Clip {
    Text(String),
    Picture(kavach_runtime_core::clipboard::Picture),
    Html(String, String),
}

#[derive(Debug)]
pub(crate) struct World {
    seed: u64,
    /// The case's files, as native code's (11.2).
    pub(crate) disk: kavach_runtime_core::fake_fs::Disk,
    /// The case's clock, as native code's (`kavach_runtime_core::fake_clock`).
    clock: kavach_runtime_core::fake_clock::Clock,
    /// The case's clipboard (spec 14.17): empty at the start.
    pub(crate) clipboard: Option<Clip>,
    /// The capabilities faked: all of them in a generated test, only
    /// those a `test` block names with `with Fs = fake` there (11.8).
    pub(crate) only: Option<Vec<String>>,
    /// The case's secret store (spec 14.30): empty at the start, each
    /// value by its service and name.
    #[cfg_attr(not(feature = "system"), allow(dead_code))]
    pub(crate) secrets: std::collections::BTreeMap<(String, String), String>,
    /// The case's windows and gamepads (`kavach_runtime_core::fake_window`).
    pub(crate) windows: crate::fake_window::Windows,
    /// Each fake window's accessibility tree, checked as a real one is
    /// (spec 14.22.8).
    #[cfg(feature = "system")]
    access: std::collections::BTreeMap<i64, kavach_runtime_window::AccessTree>,
    /// The machine's changes a `test` block scripted (spec 14.25, 11.8),
    /// each its name and text, as `system.events` takes them.
    #[cfg_attr(not(feature = "system"), allow(dead_code))]
    pub(crate) system_events: std::collections::VecDeque<[String; 2]>,
    /// The clicks a `test` block scripted for its first tray icon (spec
    /// 14.30, 11.8), by their numbers, and how many trays it showed.
    pub(crate) tray_clicks: std::collections::VecDeque<i64>,
    pub(crate) trays: i64,
    /// The variables a `test` block sets (spec 11.8), by name.
    pub(crate) vars: Vec<(String, String)>,
}

impl World {
    /// Whether this is a `test` block's empty environment (spec 11.8).
    fn empty_env(&self) -> bool {
        (self.only.iter().flatten()).any(|c| c == kavach_runtime_core::env_file::EMPTY_ENV)
    }

    /// `env(name)` in a case (spec 11.5): decided from the case's seed
    /// and the name, as native code decides it.
    pub(crate) fn env(&self, name: &str) -> Option<String> {
        use kavach_runtime_core::env_file;
        match self.empty_env() {
            true => (self.vars.iter().find(|(n, _)| n == name))
                .map(|(_, v)| v.clone())
                .or_else(|| env_file::test_value(name)),
            false => env_file::fake(self.seed, name).map(str::to_string),
        }
    }

    /// Fake window `n`'s accessibility tree; `None` once it is closed
    /// (spec 14.22.8).
    #[cfg(feature = "system")]
    pub(crate) fn access(&mut self, n: i64) -> Option<&mut kavach_runtime_window::AccessTree> {
        let open = self.windows.is_open(n);
        open.then(|| self.access.entry(n).or_default())
    }

    /// What the case's world is decided from.
    #[cfg(feature = "system")]
    pub(crate) fn seed(&self) -> u64 {
        self.seed
    }

    pub(crate) fn new(seed: u64) -> World {
        World {
            seed,
            disk: kavach_runtime_core::fake_fs::Disk::new(seed, false),
            clock: Default::default(),
            clipboard: None,
            secrets: Default::default(),
            only: None,
            windows: crate::fake_window::Windows::generated(seed),
            #[cfg(feature = "system")]
            access: Default::default(),
            system_events: std::collections::VecDeque::new(),
            tray_clicks: std::collections::VecDeque::new(),
            trays: 0,
            vars: Vec::new(),
        }
    }

    /// The world of a `test` block (spec 11.8): the fakes it names with
    /// `with X = fake`, and always those of the machine's devices, which
    /// a test never touches (11.5). Its disk is never full, and its
    /// windows get no events but those the test scripts.
    pub(crate) fn for_block(fakes: &[String]) -> World {
        let mut world = World::new(1);
        let devices = DEVICES.iter().map(|c| c.to_string());
        world.only = Some(fakes.iter().cloned().chain(devices).collect());
        world.disk.plain = true;
        world.windows = crate::fake_window::Windows::scripted(Vec::new());
        world
    }

    /// The world of `kavach run --dry-run` (spec 8.5, decision 0276): a
    /// `test` block's, with the network faked too, and files that are the
    /// real ones with the run's changes over them. Its windows get
    /// generated events, which end in `Closed`, so a window's loop ends.
    pub(crate) fn for_dry_run() -> World {
        let mut world = World::for_block(&["Fs", "Net"].map(str::to_string));
        let files = Box::new(kavach_runtime_core::dry_disk::DryDisk::default());
        world.disk = kavach_runtime_core::fake_fs::Disk::over(files);
        world.windows = crate::fake_window::Windows::generated(world.seed);
        world
    }
}

/// The capabilities every `test` block gets the fake of, whether or not
/// it says `with X = fake` (spec 11.8): those that reach the machine's
/// devices, and the system's secret store. `Fs`, `Net`, `Clock` and
/// `System` stay real unless the test asks for their fakes; `Env` is
/// empty (`fake_script::test_fakes`).
pub(crate) const DEVICES: [&str; 7] = [
    "Clipboard",
    "Window",
    "Input",
    "Serial",
    "Audio",
    "Microphone",
    "Keychain",
];

impl<'a> Interp<'a> {
    /// Whether capability `cap` is faked now: in a generated test (11.5),
    /// or in a `test` block that says `with cap = fake` (11.8).
    pub(crate) fn faking(&self, cap: &str) -> bool {
        self.fake.as_ref().is_some_and(|w| {
            let only = &w.borrow().only;
            only.as_ref().is_none_or(|o| o.iter().any(|c| c == cap))
        })
    }

    /// From now on this is a dry run (spec 8.5): nothing outside the
    /// program is changed.
    pub(crate) fn start_dry_run(&mut self) {
        self.dry_run = true;
        self.fake = Some(Rc::new(std::cell::RefCell::new(World::for_dry_run())));
    }

    /// In a dry run, prints a built-in call that would have changed or
    /// reached something outside the program (spec 8.5), as `fs.remove`
    /// and `"a.txt"`.
    pub(crate) fn dry_note(&mut self, call: &str, about: &str) {
        if self.dry_run {
            self.err.push_str(&format!("[dry run] {call}({about})\n"));
        }
    }

    /// Whether the `std.fs` call `name` of `path` reads the real disk in a
    /// dry run: the run changed nothing there (spec 8.5).
    pub(crate) fn reads_real(&self, name: &str, path: &str) -> bool {
        const READS: [&str; 8] = [
            "read_text",
            "read_bytes",
            "map_part",
            "lines",
            "chunks",
            "exists",
            "list",
            "stat",
        ];
        let unchanged = |w: &Rc<std::cell::RefCell<World>>| w.borrow().disk.unchanged(path);
        self.dry_run && READS.contains(&name) && self.fake.as_ref().is_some_and(unchanged)
    }

    /// Makes the folder `path` in a dry run's files, as `app.data_dir`
    /// and the others do on the real disk.
    pub(crate) fn dry_folder(&mut self, path: &str) -> Result<(), String> {
        let Some(world) = self.fake.clone() else {
            return Ok(());
        };
        let disk = &mut world.borrow_mut().disk;
        if !disk.exists(path) {
            self.dry_note("fs.create_dir", &format!("{path:?}"));
        }
        (disk.create_dir(path)).map_err(|e| format!("{path} can't be made: {e}"))
    }

    /// Where a fake stands in, as an error's reason says it.
    pub(crate) fn faked_where(&self) -> &'static str {
        match self.dry_run {
            true => "in a dry run",
            false => "under `kavach test`",
        }
    }

    /// `env(name)`: the case's fake value when `Env` is faked, else the
    /// real variable, recorded or replayed (spec 10.18).
    pub(crate) fn env_value(
        &self,
        name: &str,
        span: kavach_ast::Span,
    ) -> Result<Option<String>, crate::value::Flow<'a>> {
        match &self.fake {
            Some(world) if self.faking("Env") => Ok(world.borrow().env(name)),
            _ => self.recorded_env(name, || kavach_runtime_core::env_file::get(name), span),
        }
    }

    /// The error of `env(name)` for a variable that is not set.
    pub(crate) fn env_missing(&self, name: &str) -> String {
        match &self.fake {
            Some(w) if w.borrow().empty_env() => {
                kavach_runtime_core::env_file::not_set_in_test(name)
            }
            _ => kavach_runtime_core::env_file::not_set(name),
        }
    }

    /// A `std.fs` call in a generated test, on the case's files in memory.
    pub(crate) fn fake_fs(&mut self, name: &str, args: &[Value<'a>]) -> Eval<'a> {
        let text = |i: usize| match args.get(i) {
            Some(Value::Str(s)) => s.to_string(),
            _ => String::new(),
        };
        // An id left out is -1, as `std_fs.rs` reads it.
        let int = |i: usize| match args.get(i) {
            Some(Value::Int(n, _)) => i64::try_from(*n).unwrap_or(i64::MIN),
            _ => -1,
        };
        let shown = text(0);
        // What would have changed a file (spec 8.5).
        match name {
            "rename" | "copy" | "copy_all" | "symlink" => {
                let both = format!("{shown:?}, {:?}", text(1));
                self.dry_note(&format!("fs.{name}"), &both);
            }
            "chown_ids" => self.dry_note("fs.set_owner", &format!("{shown:?}")),
            "write_text" | "write_bytes" | "write_durable" | "append_text" | "remove"
            | "remove_all" | "create_dir" | "set_read_only" | "set_permissions" => {
                self.dry_note(&format!("fs.{name}"), &format!("{shown:?}"));
            }
            _ => {}
        }
        let Some(world) = self.fake.clone() else {
            return Ok(Value::Unit);
        };
        let mut w = world.borrow_mut();
        let disk = &mut w.disk;
        let unit = |()| Value::Unit;
        let done = match name {
            "read_text" => disk.read_text(&shown).map(|s| self.str_value(&s)),
            "read_bytes" => disk.read(&shown).map(|d| Value::Bytes(d.into())),
            "map_part" => (disk.read(&shown))
                .map(|d| Value::Bytes(crate::std_ops::mapped_part(d, args).into())),
            "lines" | "chunks" => disk.read(&shown).map(|data| {
                let chunk = match args.get(1) {
                    Some(Value::Int(n, _)) if name == "chunks" => Some((*n).max(1) as usize),
                    _ => None,
                };
                self.reader_of(data, &shown, chunk)
            }),
            "write_text" | "write_bytes" | "write_durable" | "append_text" => {
                let data = match args.get(1) {
                    Some(Value::Bytes(b)) => b.to_vec(),
                    _ => text(1).into_bytes(),
                };
                disk.write(&shown, data, name == "append_text").map(unit)
            }
            "exists" => Ok(Value::Bool(disk.exists(&shown))),
            "list" => disk.list(&shown).map(|names| {
                Value::List(Rc::new(names.iter().map(|n| self.str_value(n)).collect()))
            }),
            "remove" => disk.remove(&shown).map(unit),
            "create_dir" => disk.create_dir(&shown).map(unit),
            // A file's details (`fs.info`).
            "stat" => disk.stat(&shown).map(|n| {
                let n = n.iter().map(|v| Value::Int(i128::from(*v), Prim::Int));
                Value::List(Rc::new(n.collect()))
            }),
            "set_read_only" => {
                let read_only = matches!(args.get(1), Some(Value::Bool(true)));
                disk.set_read_only(&shown, read_only).map(unit)
            }
            "set_permissions" => disk.set_permissions(&shown, int(1)).map(unit),
            "chown_ids" => disk.set_owner(&shown, int(1), int(2)).map(unit),
            "rename" | "copy" | "copy_all" | "remove_all" => {
                disk.move_tree(name, &shown, &text(1)).map(unit)
            }
            "symlink" => disk.symlink(&shown, &text(1)).map(unit),
            _ => {
                return Err(self.panic(
                    format!("std.fs has no function `{name}`"),
                    kavach_ast::Span::new(0, 0),
                ));
            }
        };
        drop(w);
        done.map_err(|e| self.fs_error(&shown, e))
    }

    /// The case's clock, in milliseconds since 1970, moved on by `ms`.
    pub(crate) fn fake_clock(&mut self, ms: i128) -> Option<Value<'a>> {
        let world = self.fake.clone()?;
        let mut w = world.borrow_mut();
        w.clock.sleep_ms(ms.clamp(0, i128::from(i64::MAX)) as i64);
        Some(Value::Int(i128::from(w.clock.now_ms()), Prim::Int))
    }

    /// The case's monotonic clock: milliseconds since the case began.
    pub(crate) fn fake_monotonic(&self) -> Option<Value<'a>> {
        let w = self.fake.as_ref()?.borrow();
        Some(Value::Int(i128::from(w.clock.monotonic_ms()), Prim::Int))
    }
}
