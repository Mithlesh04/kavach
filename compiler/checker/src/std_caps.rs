// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The capability a call into the standard library needs (spec 8.1): the
//! module's own (`stdlib.rs`'s `MODULES`), the ones read freely, the
//! narrower ones (`Fs.read`, `Input`), and the calls a contract may not
//! make.

use crate::checker::Checker;
use crate::stdlib::MODULES;
use kavach_ast::{Code, Span};

impl Checker<'_> {
    /// Notes the capability `module.name` needs where it is called.
    pub(crate) fn std_capability(&mut self, module: &str, name: &str, span: Span) {
        // Reading the clock needs no capability (spec 8.1); a contract still
        // may not read it, as its answer would change from run to run.
        let reads_clock =
            module == "time" && matches!(name, "now_ms" | "monotonic_ms" | "monotonic_ns");
        // Nor does reading a zone's rules or the machine's zone, or
        // freezing a test's clock (spec 14.4), which only a `test` block
        // may do: its context has a name no function can have, as
        // `fn test()` is no test block (1.6).
        let reads_zone =
            module == "time" && matches!(name, "zone_offset" | "machine_text_id" | "freeze");
        // `kavach test` writes a test block that reaches C as a function
        // of this name in its native program (spec 11.2).
        let in_test = self
            .ctx
            .as_ref()
            .is_some_and(|c| c.name == "a test block" || c.name.starts_with("kavach_native_body_"));
        if module == "time" && name == "freeze" && !in_test {
            self.error(
                span,
                Code::WrongPlace,
                "`time.freeze` is only for tests: call it directly in a `test` block (spec 14.4)",
            );
        }
        // Reading the clock and logging do more than compute (spec 6.1).
        if reads_clock || module == "log" {
            self.note_loud();
        }
        if let (true, Some(f)) = (reads_clock, self.current_fn) {
            self.reads_clock.insert(f);
        }
        if reads_clock && self.in_contract {
            self.error(span, Code::Contract, format!("a contract can't call `time.{name}`: it reads the clock, and contracts must give the same answer every time (spec 7.5)"));
        }
        // `std.agents` needs nothing, except to answer approvals (14.16).
        let answers = module == "agents" && matches!(name, "request_fields" | "answer_request");
        // Controlling agents needs `Agents` (8.11).
        let controls = module == "agents" && name == "control";
        // A hold on the program's stop needs nothing (decision 0088), nor
        // does working out a WebSocket handshake (0092).
        let holds = (module == "cli" && name.starts_with("stop_"))
            || (module == "net" && name.starts_with("websocket_"))
            || (module == "process" && matches!(name, "peak_bytes_id" | "cpu_ms_id"))
            // A plugin's process needs nothing: what it may touch is what
            // the game grants it (spec 8.10).
            || (module == "process" && name.starts_with("plugin_"))
            || (module == "system" && name.starts_with("basic_"))
            // A kernel's store into a texture the program already made
            // with `Window`, as `gpu.run` needs nothing (spec 15.7).
            || (module == "gpu" && name == "store_id")
            // Letting a watcher go (spec 14.3).
            || (module == "fs" && matches!(name, "watch_close_id" | "reader_close_id"))
            // What the program's GPU has needs nothing, as a kernel
            // doesn't (spec 15.8).
            || (module == "gpu" && name == "features_id")
            // Letting the machine's events go (spec 14.25).
            || (module == "system" && name == "events_close_id")
            // Taking a tray icon away (spec 14.30).
            || (module == "app" && name == "tray_close_id")
            // Sounds are data; playing them needs `Audio` (spec 14.27).
            || (module == "audio"
                && matches!(name, "sound_id" | "decode_id" | "info_id" | "samples_id" | "drop_sound_id" | "drop_recording_id"))
            // Opus and AAC packets are data too (spec 14.27).
            || (module == "audio"
                && (name.starts_with("opus_")
                    || name.starts_with("aac_")
                    || matches!(name, "drop_opus_id" | "drop_aac_id")));
        if let Some(cap) = (MODULES.iter())
            .find(|(m, _)| *m == module && !reads_clock && !reads_zone && !holds)
            .and_then(|(_, c)| match (answers, controls) {
                (true, _) => Some("Approvals"),
                (_, true) => Some("Agents"),
                _ => *c,
            })
        {
            // Reading and changing files are granted apart (spec 8.1).
            let cap = match (module, name) {
                // Listening to the keyboard and mouse (spec 14.22),
                // and composing text in a window (spec 14.22.2).
                ("window", "listen_id" | "lock_cursor_id" | "text_input_id" | "caret_id") => {
                    "Input"
                }
                (
                    "fs",
                    "read_text" | "read_bytes" | "map_part" | "lines" | "chunks" | "exists"
                    | "list" | "stat" | "watch_open_id" | "watch_next_id" | "watch_poll_id"
                    | "reader_open_id" | "reader_read_id" | "reader_size_id",
                ) => "Fs.read",
                ("fs", _) => "Fs.write",
                // Folders and crash reports make folders; a dialog is a
                // window, and keeping the screen awake and a notification
                // are the screen's (14.30).
                ("app", "dialog_id" | "keep_awake_id" | "notify_id") => "Window",
                // A tray icon and its clicks are on the screen too.
                ("app", "tray_open_id" | "tray_next_id") => "Window",
                // The person's languages and region (14.30).
                ("app", "machine_text_id") => "System",
                // Opening with the system's program starts one (14.30).
                ("app", "open_id") => "Process",
                // The system's secret store (14.30, decision 0202).
                ("app", "secret_get_id" | "secret_set_id" | "secret_remove_id") => "Keychain",
                // The program's own folder, as its arguments (14.30).
                ("app", "folder_id") => "Env",
                ("app", _) => "Fs.write",
                // Recording what the microphone hears, and listing the
                // inputs (spec 14.27).
                (
                    "audio",
                    "listen_id" | "take_id" | "stop_listening_id" | "record_id" | "inputs_id",
                ) => "Microphone",
                // Listing the GPUs to choose one (spec 15.6).
                ("gpu", "devices_id") => "Gpu",
                // Parts `System` doesn't cover (spec 14.25, decision 0112).
                ("system", "critical_id") => "System.critical.read",
                ("system", "act_id") => "System.critical.write",
                _ => cap,
            };
            self.note_cap(cap, span);
            // A sound played from its file reads the file too (14.27).
            if (module, name) == ("audio", "stream_id") {
                self.note_cap("Fs.read", span);
            }
            if self.in_contract {
                self.error(span, Code::Contract, format!("a contract can't call `{module}.{name}`: it uses {cap}, and contracts must be pure (spec 7.5)"));
            }
        }
        // The fonts installed on the machine, and the system's own, are its
        // details (spec 14.31.1, 14.31.2).
        if module == "font"
            && matches!(
                name,
                "installed_id" | "fallback_id" | "file_id" | "machine_text_id"
            )
        {
            self.note_cap("System", span);
        }
        // A decoded picture becomes a texture, as drawing does (14.38).
        if (module, name) == ("video", "picture_id") {
            self.note_cap("Window", span);
        }
    }
}
