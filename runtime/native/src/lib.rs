// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The run-time library of native Kavach programs (decision 0016): heap
//! values with reference counting, printing, panics and errors.
//!
//! It is used two ways: linked into the compiler for `kavach run --native`
//! (the JIT looks functions up by address), and as a static library
//! linked into executables by `kavach build` (by symbol name, so every
//! function native code calls is `#[unsafe(no_mangle)] extern
//! "C-unwind"`, so a panic can unwind through it: decision 0065).
//!
//! `unsafe` code is allowed in this crate only. Exporting unmangled
//! symbols is `unsafe` in Rust 2024; each other use has a `SAFETY:` comment.

#![allow(unsafe_code)]

mod capacity;
pub mod columns;
pub mod display;
pub mod equality;
pub mod flat;
pub mod hashing;
pub mod heap;
mod huge_pages;
mod lib_calls;
mod list_edits;
pub mod lists;
mod live;
mod mapped_lists;
#[cfg(test)]
mod never_panic_tests;
mod opaque;
pub mod pool;
pub mod radix;
mod rc;
mod reads;
mod ring;
pub mod rt;
mod rt_agent_values;
mod rt_agents;
mod rt_ai;
mod rt_ai_count;
mod rt_app;
mod rt_approvals;
mod rt_audio;
mod rt_base64;
pub mod rt_big_decimal;
pub mod rt_bigint;
pub mod rt_bytes;
pub mod rt_c_threads;
mod rt_channels;
pub mod rt_cli;
mod rt_clib;
mod rt_clipboard;
mod rt_compress;
pub mod rt_console;
mod rt_consts;
mod rt_coroutines;
mod rt_crypto;
pub mod rt_data;
mod rt_display;
mod rt_draw;
mod rt_drops;
mod rt_end;
pub mod rt_errors;
mod rt_events;
mod rt_exact;
mod rt_fake_clock;
mod rt_fake_fs;
mod rt_fake_net;
mod rt_fake_window;
mod rt_families;
mod rt_file_info;
mod rt_files;
mod rt_fine_clock;
mod rt_font;
mod rt_gpu;
mod rt_image;
mod rt_input;
mod rt_journal;
pub mod rt_json;
pub mod rt_json_build;
mod rt_json_checks;
pub mod rt_json_decode;
mod rt_json_fields;
mod rt_json_items;
mod rt_json_members;
mod rt_json_of;
mod rt_json_pull;
mod rt_json_read;
pub mod rt_json_tape;
mod rt_json_texts;
mod rt_json_wholes;
mod rt_json_write;
mod rt_log;
mod rt_machine;
mod rt_map;
pub mod rt_maps;
mod rt_math;
mod rt_matrix;
mod rt_memory;
mod rt_nan;
mod rt_net;
mod rt_net_batch;
mod rt_normalize;
pub mod rt_numbers;
mod rt_otlp;
pub mod rt_par;
mod rt_partial;
mod rt_process;
mod rt_ptr;
mod rt_random;
mod rt_readers;
pub mod rt_regex;
mod rt_replays;
mod rt_run;
mod rt_scopes;
mod rt_serial;
mod rt_slices;
pub mod rt_std;
pub mod rt_stop;
mod rt_streams;
mod rt_strings;
mod rt_task_errors;
mod rt_task_joins;
mod rt_tasks;
pub mod rt_tracy;
mod rt_under_way;
mod rt_video;
mod rt_views;
mod rt_waits;
mod rt_watch;
mod rt_whole;
mod rt_wide;
mod rt_window;
mod rt_workers;
mod rt_writers;
mod rt_zone;
mod small_blocks;
// The entries of the feature groups, for code the JIT compiles.
pub use rt_agents::kv_rt_agents;
pub use rt_ai::kv_rt_ai;
pub use rt_app::{kv_rt_app, kv_rt_dialog};
pub use rt_audio::kv_rt_audio;
pub use rt_base64::kv_rt_base64;
pub use rt_clib::{kv_rt_clib, load_for_run, system_symbol};
pub use rt_clipboard::kv_rt_clipboard;
pub use rt_compress::kv_rt_compress;
pub use rt_consts::kv_rt_consts;
pub use rt_crypto::kv_rt_crypto;
pub use rt_draw::kv_rt_draw;
pub use rt_drops::kv_rt_drops;
pub use rt_exact::kv_rt_exact;
pub use rt_families::{kv_rt_list_methods, kv_rt_lists, kv_rt_maps, kv_rt_numbers, kv_rt_text};
pub use rt_file_info::kv_rt_file_info;
pub use rt_font::kv_rt_font;
pub use rt_gpu::kv_rt_gpu;
pub use rt_image::kv_rt_image;
pub use rt_input::kv_rt_input;
pub use rt_journal::kv_rt_journal;
pub use rt_log::kv_rt_log;
pub use rt_machine::kv_rt_machine;
pub use rt_matrix::kv_rt_matrix;
pub use rt_nan::kv_rt_nan;
pub use rt_net::kv_rt_net;
pub use rt_normalize::kv_rt_normalize;
pub use rt_otlp::kv_rt_otlp;
pub use rt_process::kv_rt_process;
pub use rt_random::kv_rt_random;
pub use rt_run::kv_rt_run;
pub use rt_scopes::kv_rt_scopes;
pub use rt_serial::kv_rt_serial;
pub use rt_std::kv_rt_version;
pub use rt_tasks::kv_rt_tasks;
pub use rt_text_methods::kv_rt_text_methods;
pub use rt_video::kv_rt_video;
pub use rt_views::kv_rt_views;
pub use rt_watch::kv_rt_watch;
pub use rt_whole::kv_rt_whole;
pub use rt_window::kv_rt_window;
pub use rt_workers::kv_thread_limit_slot;
pub use rt_writers::kv_rt_writers;
pub use rt_zone::kv_rt_zone;
pub use send::kv_rt_weak;
pub mod crash_stack;
pub mod rt_text;
mod rt_text_methods;
mod send;
pub mod shapes;
pub mod table;
pub mod text;
pub mod text_items;
pub mod unwind_tables;

/// Native code runs on a thread with a large stack for deep recursion.
pub const STACK_SIZE: usize = 512 * 1024 * 1024;

/// Sets what the runtime must know before a program runs: its file path
/// (for panic messages) and the layout of its heap types.
pub fn start(path: &str, shapes: impl Into<Vec<kavach_kir::Shape>>) {
    rt::set_path(path);
    heap::set_shapes(shapes);
}

/// Runs a program's compiled entry function and returns the exit code:
/// 0, or 1 when `main` returns an error (spec 5.5). A panic exits the
/// process directly with 101 (spec 5.8).
///
/// `main_error` is `kv_main_error` when the entry function returns an
/// error pointer, and none when it can't fail: then its program links
/// none of the code that prints values (decision 0024).
/// Only the backends call it (decision 0178).
///
/// # Safety
/// `entry` points to a program's entry function, compiled by Kavach's
/// code generator as `fn()`, or as `fn() -> i64` with a `main_error`, whose code
/// lives as long as the program; `start` was called first with that
/// program's path and shapes; and this thread's stack is `STACK_SIZE`
/// bytes. The pointer is called as it is: any other is undefined
/// behaviour.
pub unsafe fn run_entry(entry: *const u8, main_error: Option<MainError>) -> i32 {
    // A wrong `KAVACH_CORES` stops the program before it starts (4.9).
    if let Err(why) = kavach_runtime_core::cores_asked() {
        eprintln!("error: {why}");
        return 2;
    }
    rt::set_stack_limit(STACK_SIZE);
    rt_coroutines::make_host();
    let check_leaks = std::env::var_os("KAVACH_CHECK_LEAKS").is_some();
    rt::kv_free_at_exit.store(check_leaks as usize, std::sync::atomic::Ordering::Relaxed);
    let error = call_entry(entry, main_error.is_some());
    rt::flush();
    // `main`'s error first: an end hook that panics ends the program,
    // and the error would be lost.
    let exit_code = match main_error {
        Some(print) if error != 0 => {
            print(error);
            1
        }
        _ => 0,
    };
    // `main` returned while a stop signal let it finish (decision 0088).
    let exit_code = match kavach_runtime_core::stop_holds::asked_code() {
        Some(code) if exit_code == 0 => code,
        _ => exit_code,
    };
    rt_end::main_returned();
    rt_end::run_at_exit();
    // `main` waited for every task it spawned (spec 9.2), so what the
    // program kept can be freed now; never while a stop's hooks run.
    rt_stop::not_while_stopping(rt_end::run_free_at_end);
    // With KAVACH_CHECK_LEAKS=1, report `Shared` values a cycle kept
    // alive (spec 6.2), else objects reference counting missed. Not after
    // a task panicked in Cranelift's code: what its frames held is never
    // let go of (decision 0160), `Shared` values too, and no cycle keeps
    // those.
    let panicked = rt_task_errors::leaks_after_panic();
    let cycles = if check_leaks && !panicked {
        send::leaked_shared()
    } else {
        Vec::new()
    };
    for (line, n) in &cycles {
        let (path, line) = rt::location(*line);
        eprintln!(
            "{}",
            kavach_runtime_core::leak_message(*n, &format!("{path}:{line}"))
        );
    }
    // Not counted: key objects that other threads keep to find keys fast
    // until the program ends (`rt_maps/known_keys.rs`).
    let live = || heap::live_objects().saturating_sub(rt_maps::known_keys::held());
    if !cycles.is_empty() {
        eprintln!("{}", kavach_runtime_core::LEAK_HINT);
    } else if check_leaks && live() != 0 && !panicked {
        eprintln!("kavach: {} heap objects were not freed", live());
    }
    end_past_the_driver(exit_code);
    exit_code
}

/// What prints `main`'s error: `kv_main_error`.
pub type MainError = extern "C-unwind" fn(i64);

/// Prints the error `main` returned (owned), with its trace. Generated
/// code gives its address to `kv_main` only when `main` can fail.
#[unsafe(no_mangle)]
pub extern "C-unwind" fn kv_main_error(error: i64) {
    // A task's panic printed already isn't printed again (9.1).
    let text = display::show_error(error);
    let line = kavach_runtime_core::tasks::main_error_line(&text);
    // Its trace, which only `kavach run --native`'s code records (spec
    // 5.8); a panic printed above shows its own place.
    let trace = match line.ends_with("the panic above ended the program") {
        true => String::new(),
        false => rt_errors::trace_lines(error),
    };
    eprint!("{line}\n{trace}");
    heap::release(error);
}

/// Ends the process now with `code` when a thread of ours may still be
/// inside a GPU's driver (spec 15.6): a listing given up, or a device
/// still opening after the end's wait. A process that ends the usual way
/// then can hang in the driver's clean-up, for good; ended now, its
/// output written and its finishing hooks run, it skips that clean-up,
/// as on `cli.exit`. Otherwise it returns.
pub fn end_past_the_driver(code: i32) {
    if kavach_runtime_gpu::in_driver() {
        rt_end::end_now(code);
    }
}

fn call_entry(entry: *const u8, fails: bool) -> i64 {
    if !fails {
        // SAFETY: the code generator compiled `entry` with the signature
        // `fn()`, and the code it points to lives as long as the program.
        let f: extern "C-unwind" fn() = unsafe { std::mem::transmute(entry) };
        f();
        return 0;
    }
    // SAFETY: as above, with the signature `fn() -> i64`: an entry that
    // can fail returns `Unit` and its error pointer.
    let f: extern "C-unwind" fn() -> i64 = unsafe { std::mem::transmute(entry) };
    f()
}

/// What runs before a program ends on Ctrl+C or `SIGTERM` (`rt_stop`):
/// its output flushed, then its finishing hooks. Not its freeing hooks
/// (`rt_end`): other threads may still run the program.
pub fn end_hooks() {
    rt::flush();
    rt_end::run_at_exit();
}

/// A write to a socket or pipe whose other end closed is an error the
/// program sees (a `NetError`), not a signal that ends it, as in the
/// interpreter: the C `main` of a built program skips the start-up of a
/// Rust program, which ignores `SIGPIPE`.
fn ignore_broken_pipes() {
    #[cfg(unix)]
    // SAFETY: sets `SIGPIPE` to be ignored, before the program's threads
    // start; no handler of ours runs.
    unsafe {
        libc::signal(libc::SIGPIPE, libc::SIG_IGN);
    }
}

/// Room for 1,024 open files, made while the process has one thread.
/// Linux grows a process's table of open files as it fills (64 places,
/// then 128, 256, ...), and when several threads share it, each growth
/// waits for every core to pass a quiet point: 10-15 ms on a 64-core
/// machine, during which no thread can open a file or socket. With a
/// worker per core, each with its own readiness queue, a program's first
/// socket crossed 64 and 128 at once (`benchmarks/net`). Grown before
/// the first thread, the table needs no such wait until 1,024. `kv_main`
/// calls it, and the CLI before `kavach run` (native code in its own
/// process).
#[cfg(target_os = "linux")]
pub fn room_for_files() {
    use std::os::fd::AsRawFd;
    let Ok(null) = std::fs::File::open("/dev/null") else {
        return;
    };
    // SAFETY: `fcntl` copies `null`, which is open, to the lowest free
    // number from 1,023 up (or fails, past the process's limit), and the
    // copy is closed at once: no other code has its number.
    unsafe {
        let copy = libc::fcntl(null.as_raw_fd(), libc::F_DUPFD_CLOEXEC, 1023);
        if copy >= 0 {
            libc::close(copy);
        }
    }
}

#[cfg(not(target_os = "linux"))]
pub fn room_for_files() {}

/// The start of an executable made by `kavach build`: its generated C
/// `main` calls this with the entry function, the program's file path and
/// its shape table (as written by `kavach_kir::encode_shapes`).
///
/// # Safety
/// `entry` is a function compiled as `fn()`, or as `fn() -> i64` with a
/// `main_error`; `path` and `shapes` point to `path_len` and `shapes_len`
/// bytes of UTF-8 that live as long as the program; `limit_slot`, when
/// given, gives the address of the calling thread's stack limit.
#[unsafe(no_mangle)]
pub unsafe extern "C-unwind" fn kv_main(
    entry: *const u8,
    main_error: Option<MainError>,
    path: *const u8,
    path_len: usize,
    shapes: *const u8,
    shapes_len: usize,
    limit_slot: Option<extern "C-unwind" fn() -> *mut usize>,
) -> i32 {
    // First: no thread may start before it.
    room_for_files();
    // Only LLVM-built programs give one (`rt::set_limit_slot`).
    if let Some(slot) = limit_slot {
        rt::set_limit_slot(slot);
    }
    rt_stop::catch_stops(end_hooks);
    rt_console::show_colors();
    ignore_broken_pipes();
    rt_std::set_args(std::env::args().skip(1).collect());
    // Its first `env` reads the `.env` beside it, or the one
    // `KAVACH_ENV_FILE` names (spec 10.13).
    kavach_runtime_core::env_file::BUILT.store(true, std::sync::atomic::Ordering::Relaxed);
    // SAFETY: the caller's promise above.
    let (path, shapes) = unsafe { (rt::text(path, path_len), rt::text(shapes, shapes_len)) };
    let path = path.to_string();
    let shapes = kavach_kir::decode_shapes(shapes).expect("the compiler wrote a valid shape table");
    start(&path, shapes);
    // Raw pointers can't cross threads; the address can.
    let entry = entry as usize;
    let run = std::thread::Builder::new()
        .stack_size(STACK_SIZE)
        // SAFETY: `entry` is the program's entry function, as this
        // function's caller promised, compiled into the executable;
        // `start` ran above, and this thread has `STACK_SIZE` bytes.
        .spawn(move || unsafe { run_entry(entry as *const u8, main_error) });
    match run.map(|t| t.join()) {
        Ok(Ok(code)) => code,
        _ => {
            // What the program printed comes out first.
            let _ = std::io::Write::flush(&mut std::io::stdout());
            eprintln!("kavach: the program crashed");
            101
        }
    }
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    /// The table of open files has room for 1,024 (`FDSize` in
    /// `/proc/self/status`).
    #[test]
    fn room_for_files_grows_the_table() {
        super::room_for_files();
        let status = std::fs::read_to_string("/proc/self/status").unwrap();
        let size: usize = (status.lines())
            .find_map(|l| l.strip_prefix("FDSize:"))
            .and_then(|n| n.trim().parse().ok())
            .unwrap();
        assert!(size >= 1024, "FDSize {size}");
    }
}
