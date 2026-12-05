// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Run mode (decision 0170): `engine run <file>` runs the program in
//! `<file>` as `kavach run` does. Its output goes to standard output as
//! it is written; compile errors, panics and refusals go to standard
//! error; the exit code is `kavach run`'s. In the browser the file is in
//! the shim's folder in memory, and standard input is the Input box.

use kavach_driver::{Compiled, Options, compile};
use std::io::Write;

/// Runs the program in `path`: its exit code.
pub fn run(path: &str) -> u8 {
    let src = match std::fs::read_to_string(path) {
        Ok(src) => src,
        Err(e) => {
            eprintln!("error: can't read {path}: {e}");
            return 2;
        }
    };
    let (compiled, shown) = check(&src, path);
    eprint!("{shown}");
    if compiled.has_errors() {
        return 1;
    }
    let output = kavach_interp::run_live_with_args(&compiled, &[]);
    let _ = std::io::stdout().write_all(output.stdout.as_bytes());
    let _ = std::io::stderr().write_all(output.stderr.as_bytes());
    u8::try_from(output.exit_code).unwrap_or(1)
}

/// `src` checked as `kavach run` checks it, tagged literals and models
/// too: the program, and its messages as the CLI prints them.
fn check(src: &str, path: &str) -> (Compiled, String) {
    let mut compiled = compile(src, path, Options::default());
    if !compiled.has_errors() {
        let found = kavach_interp::check_literals(&compiled);
        compiled.messages.extend(found);
    }
    let shown = compiled.render();
    (compiled, shown)
}

#[cfg(test)]
mod tests {
    use super::check;

    /// What `src` prints when it runs, on standard output and standard
    /// error with its messages first, and its exit code.
    fn ran(src: &str) -> (String, String, i32) {
        let (compiled, shown) = check(src, "playground.kav");
        if compiled.has_errors() {
            return (String::new(), shown, 1);
        }
        let out = kavach_interp::run(&compiled);
        (out.stdout, shown + &out.stderr, out.exit_code)
    }

    /// The message a refused call stops the run with.
    fn refused(what: &str) -> String {
        format!("the playground can't {what} here: run this program with kavach run")
    }

    #[test]
    fn a_program_runs() {
        let (out, err, code) = ran("print(\"hi\")\n");
        assert_eq!((out.as_str(), err.as_str(), code), ("hi\n", "", 0));
    }

    #[test]
    fn a_compile_error_is_printed_and_nothing_runs() {
        let (out, err, code) = ran("print(\"hi\")\nprint(missing)\n");
        assert_eq!((out.as_str(), code), ("", 1));
        assert!(err.contains("playground.kav:2"), "{err}");
    }

    #[test]
    fn a_program_with_gpu_functions_in_its_modules_runs_on_the_cpu() {
        // `std.math` has `gpu fn`s: with no GPU they run on the CPU.
        let src =
            "use std.math\n\nfn main() {\n    print(math.atan2(1.0, 1.0) * 180.0 / math.pi)\n}\n";
        let (out, err, code) = ran(src);
        assert_eq!((out.as_str(), code), ("45.0\n", 0), "{err}");
    }

    // A workspace build turns the interpreter's `system` feature on for
    // every crate: then the call runs as it does in `kavach run`.

    #[test]
    fn a_task_stops_the_run_where_there_are_no_threads() {
        let src = "fn one() -> Int { 1 }\n\nfn main() ! Error {\n    const t = spawn thread one()\n    print(try t.wait())\n}\n";
        let (out, err, code) = ran(src);
        if kavach_interp::SYSTEM {
            assert_eq!((out.as_str(), code), ("1\n", 0), "{err}");
        } else {
            assert_eq!(code, 101, "{out}{err}");
            assert!(err.contains(&refused("run tasks")), "{err}");
        }
    }

    #[test]
    fn net_stops_the_run_where_there_are_no_sockets() {
        let src = "use std.net\n\nfn reach() -> Bool uses Net {\n    const conn = net.connect(\"kavach.invalid:80\") catch _ => return false\n    true\n}\n\nfn main() uses Net, Console {\n    print(reach())\n}\n";
        let (out, err, code) = ran(src);
        if kavach_interp::SYSTEM {
            assert_eq!((out.as_str(), code), ("false\n", 0), "{err}");
        } else {
            assert_eq!(code, 101, "{out}{err}");
            assert!(err.contains(&refused("use Net")), "{err}");
        }
    }

    #[test]
    fn a_missing_sound_file_is_bad_sound_before_the_missing_device() {
        let src = "use std.audio\n\nfn main() uses Audio, Fs.read {\n    const v = audio.stream(\"no-such-music.ogg\") catch e => {\n        print(`{e}`.starts_with(\"BadSound\"))\n        return\n    }\n    v.stop()\n}\n";
        let (out, err, code) = ran(src);
        assert_eq!((out.as_str(), code), ("true\n", 0), "{err}");
    }

    #[test]
    fn ai_count_counts_nothing_as_a_dry_run_does() {
        let src = "use std.ai\n\nfn main() ! Error {\n    print(try ai.count(\"Refund?\"))\n}\n";
        // With sockets, only a dry run counts nothing.
        let (compiled, shown) = check(src, "playground.kav");
        let out = match kavach_interp::SYSTEM {
            true => kavach_interp::run_dry_with_args(&compiled, &[]),
            false => kavach_interp::run(&compiled),
        };
        let printed = (out.stdout.as_str(), out.exit_code);
        let dry = "about 0 tokens (dry run: nothing was counted)\n";
        assert_eq!(printed, (dry, 0), "{shown}{}", out.stderr);
    }
}
