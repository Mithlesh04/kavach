// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The built-in catalog (decision 0168): the built-in methods and
//! standard library functions, each with its receiver or module, its
//! signature and the op that carries it out, written
//! once in the op lists (`rt_op/ops/*.ops`) and made into a table by
//! `build.rs`. The checker types calls from it; lowering and the
//! interpreter find a call's op in it.

use crate::RtOp;

/// A type in a built-in's signature, made into the checker's type for a
/// receiver (`kavach_checker`'s `catalog.rs`).
#[derive(Debug)]
pub enum Tpl {
    /// `Int`, `Bytes`, `Shared<T>`: a type by its name, with arguments.
    Named(&'static str, &'static [Tpl]),
    /// `T`, `K`, `V`: the receiver's type arguments, by place.
    Arg(usize),
    /// `U`: a type the call settles, one for each letter, new each call.
    Fresh(usize),
    List(&'static Tpl),
    Map(&'static Tpl, &'static Tpl),
    Optional(&'static Tpl),
    Tuple(&'static [Tpl]),
    Fn(&'static [Tpl], &'static Tpl),
    /// `X ! E`: a value that can fail with `E`.
    Fails(&'static Tpl, &'static Tpl),
    /// No `->`: nothing.
    Unit,
}

/// One built-in method, `recv.name(params, named…) -> ret`, or one
/// function of a standard library module, `fs.read_text(path) -> ret`.
#[derive(Debug)]
pub struct Builtin {
    /// The receiver's type by name (`String`, `List`, `Map`, `Optional`,
    /// `Shared`…), or the module's name (`fs`).
    pub recv: &'static str,
    pub name: &'static str,
    /// A method's parameters given by place.
    pub params: &'static [Tpl],
    /// The parameters with names, and whether each has a default: all of
    /// a function's, and a method's given by name (each with a default).
    pub named: &'static [(&'static str, Tpl, bool)],
    pub ret: Tpl,
    /// The letters of the signature's `Fresh` types, in order: `F` is a
    /// float's type, `Float` or `Float32`; any other, any type.
    pub fresh: &'static str,
    /// The op that carries it out; `None` for one lowered by hand.
    pub op: Option<RtOp>,
    /// Whether it changes its receiver in place (`inout` before its line),
    /// so the receiver must be a variable (spec 2.2).
    pub changes: bool,
    /// Whether only the standard library's Kavach code may call it (`std`
    /// before its line): a hook its functions are built on, so neither
    /// `m.members()` nor completion lists it.
    pub std_only: bool,
    /// Whether it waits, or reaches the network (`wait` before its line):
    /// the function given to `update` can't call it (spec 6.2).
    pub waits: bool,
    /// The op of its `.timeout(d)` form (spec 9.6), a wait for at most
    /// `d` (`wait(Op)` before its line); `NetDeadline` for a network wait,
    /// which then fails with its own `NetError.TimedOut`.
    pub timed: Option<RtOp>,
}

include!(concat!(env!("OUT_DIR"), "/catalog.rs"));

/// The op that carries out built-in `name` of a receiver whose type is
/// named `recv`, or function `name` of module `recv`.
pub fn op(recv: &str, name: &str) -> Option<RtOp> {
    builtin(recv, name)?.op
}

/// Whether built-in method `name` of a receiver whose type is named
/// `recv` changes the receiver in place. A method a program adds (spec
/// 2.5) is never one, whatever its name.
pub fn changes(recv: &str, name: &str) -> bool {
    builtin(recv, name).is_some_and(|b| b.changes)
}

/// Whether built-in method `name` of a receiver whose type is named
/// `recv` changes the receiver and gives back what it took out of it, as
/// a list's `pop`, `remove` and `remove_many` do (spec 2.2).
pub fn takes_out(recv: &str, name: &str) -> bool {
    builtin(recv, name).is_some_and(|b| b.changes && !matches!(b.ret, Tpl::Unit))
}

/// Whether method `name` changes its receiver in place for some receiver
/// type: for code that sees a call before its types are known, as
/// lowering's scan of a lambda's body.
pub fn changes_some_receiver(name: &str) -> bool {
    BUILTINS.iter().any(|b| b.changes && b.name == name)
}

/// Whether built-in method `name` of a receiver whose type is named
/// `recv` waits, so the function given to `update` can't call it (spec
/// 6.2).
pub fn waits(recv: &str, name: &str) -> bool {
    builtin(recv, name).is_some_and(|b| b.waits)
}

/// A built-in named `name` with a `.timeout(d)` form of its own (spec
/// 9.6), of any receiver or module: for a call whose receiver's type
/// isn't known.
pub fn timed_by_name(name: &str) -> Option<&'static Builtin> {
    (BUILTINS.iter()).find(|b| b.timed.is_some() && b.name == name)
}

/// The constants of standard library modules (spec 14.5), each a
/// `Float`: the checker types `math.pi` from here, and lowering and the
/// interpreter take its value.
pub const CONSTANTS: [(&str, &str, f64); 5] = [
    ("math", "pi", std::f64::consts::PI),
    ("math", "e", std::f64::consts::E),
    ("math", "tau", std::f64::consts::TAU),
    ("math", "inf", f64::INFINITY),
    ("math", "nan", f64::NAN),
];

/// The value of constant `name` of standard library module `module`.
pub fn constant(module: &str, name: &str) -> Option<f64> {
    (CONSTANTS.iter())
        .find(|(m, n, _)| *m == module && *n == name)
        .map(|c| c.2)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The methods that change their receiver, and no others: a line
    /// marked `inout` by mistake, or a mark lost, fails here.
    #[test]
    fn the_methods_that_change_their_receiver() {
        let mut found: Vec<(&str, &str)> = (BUILTINS.iter())
            .filter(|b| b.changes)
            .map(|b| (b.recv, b.name))
            .collect();
        found.sort_unstable();
        let mut want = vec![
            ("Bytes", "push_svarint"),
            ("Bytes", "push_varint"),
            ("Bytes", "write"),
            ("List", "insert"),
            ("List", "pop"),
            ("List", "push"),
            ("List", "remove"),
            ("List", "remove_many"),
            ("List", "swap"),
            ("Map", "remove"),
            ("Ring", "push"),
            ("Set", "add"),
            ("Set", "remove"),
            ("TextBuilder", "clear"),
            ("TextBuilder", "insert"),
            ("TextBuilder", "push"),
            ("TextBuilder", "push_char"),
            ("TextBuilder", "remove"),
            ("TextBuilder", "replace"),
        ];
        want.sort_unstable();
        assert_eq!(found, want);
        for (recv, name) in want {
            assert!(changes(recv, name) && changes_some_receiver(name));
            // A list's `pop`, `remove` and `remove_many` give back what they took.
            let b = builtin(recv, name).expect("in the catalog");
            assert_eq!(takes_out(recv, name), !matches!(b.ret, Tpl::Unit));
            let taken = matches!((recv, name), ("List", "pop" | "remove" | "remove_many"));
            assert_eq!(takes_out(recv, name), taken, "{recv}.{name}");
        }
        assert!(!changes("String", "replace") && !changes("List", "len"));
        assert!(!changes_some_receiver("len") && !changes_some_receiver("upper"));
    }

    /// The methods of tasks and channels (spec 9.1, 9.4, 9.6) are the
    /// catalog's, each with its op: the checker, lowering and the
    /// interpreter have no other list of them.
    #[test]
    fn tasks_and_channels_are_in_the_catalog() {
        let want = [
            ("Task", "wait", RtOp::TaskWait),
            ("Task", "cancel", RtOp::TaskCancel),
            ("Sender", "put", RtOp::ChanPut),
            ("Sender", "try_put", RtOp::ChanTryPut),
            ("Sender", "close", RtOp::ChanClose),
            ("Receiver", "take", RtOp::ChanTake),
            ("Receiver", "try_take", RtOp::ChanTryTake),
        ];
        for (recv, name, o) in want {
            assert_eq!(op(recv, name), Some(o), "{recv}.{name}");
        }
        let family = |r: &str| BUILTINS.iter().filter(|b| b.recv == r).count();
        assert_eq!(
            family("Task") + family("Sender") + family("Receiver"),
            want.len()
        );
        // `wait` can fail with the task's error.
        let wait = builtin("Task", "wait").expect("in the catalog");
        assert!(matches!(
            wait.ret,
            Tpl::Fails(Tpl::Arg(0), Tpl::Named("Error", []))
        ));
    }

    /// The waits (spec 6.2), and those with a `.timeout(d)` form of their
    /// own (9.6), and no others: a mark lost or added by mistake fails
    /// here. Every method of a listener, connection or UDP socket reaches
    /// the network, so all of them wait.
    #[test]
    fn the_waits_and_their_timed_forms() {
        let mut found: Vec<(&str, &str, Option<RtOp>)> = (BUILTINS.iter())
            .filter(|b| b.waits)
            .map(|b| (b.recv, b.name, b.timed))
            .collect();
        found.sort_unstable_by_key(|w| (w.0, w.1));
        let net = Some(RtOp::NetDeadline);
        let want = [
            ("Connection", "accept_stream", net),
            ("Connection", "accept_tls", net),
            ("Connection", "client_cert", None),
            ("Connection", "close", None),
            ("Connection", "open_stream", None),
            ("Connection", "peer", None),
            ("Connection", "peer_certificate", None),
            ("Connection", "peer_user", None),
            ("Connection", "protocol", None),
            ("Connection", "read", net),
            ("Connection", "read_stream", net),
            ("Connection", "set_no_delay", None),
            ("Connection", "start_tls", net),
            ("Connection", "write", net),
            ("Connection", "write_stream", net),
            ("Listener", "accept", net),
            ("Listener", "address", None),
            ("Listener", "close", None),
            ("Receiver", "take", Some(RtOp::ChanTakeFor)),
            ("Sender", "put", Some(RtOp::ChanPutFor)),
            ("Task", "wait", Some(RtOp::TaskWaitFor)),
            ("UdpSocket", "address", None),
            ("UdpSocket", "close", None),
            ("UdpSocket", "join_multicast", None),
            ("UdpSocket", "leave_multicast", None),
            ("UdpSocket", "receive", net),
            ("UdpSocket", "receive_some", net),
            ("UdpSocket", "send", net),
            ("UdpSocket", "send_all", net),
            ("net", "connect", net),
            ("net", "connect_quic", net),
            ("net", "connect_tls", net),
            ("net", "connect_unix", net),
            ("net", "keepalive", None),
        ];
        assert_eq!(found, want);
        let sockets = ["Listener", "Connection", "UdpSocket"];
        for b in BUILTINS.iter().filter(|b| sockets.contains(&b.recv)) {
            assert!(waits(b.recv, b.name), "{}.{}", b.recv, b.name);
        }
        assert!(!waits("Task", "cancel") && !waits("Sender", "try_put"));
        assert!(!waits("Receiver", "try_take"));
        let read = timed_by_name("read").expect("a timed wait");
        assert_eq!((read.recv, read.timed), ("Connection", net));
        assert!(timed_by_name("cancel").is_none() && timed_by_name("open_stream").is_none());
    }

    /// The hooks `std.fs`, `std.cli`, `std.net`, `std.devices`,
    /// `std.window`, `std.audio`, `std.image`, `std.gpu`, `std.ai`,
    /// `std.time` and `std.app` are built on (spec 14.3, 14.6, 14.10,
    /// 14.18, 14.22, 14.27, 14.29, 14.24, 8.4, 14.4, 14.30) are the catalog's, each with its op, and marked for the
    /// standard library only (`std`); the functions a program calls are
    /// not.
    #[test]
    fn the_standard_library_hooks_are_marked() {
        let hooks = [
            ("fs", "stat", RtOp::FileInfoStat),
            ("fs", "writer_open_id", RtOp::FsWriterOpen),
            ("fs", "writer_write_id", RtOp::FsWriterWrite),
            ("fs", "writer_finish_id", RtOp::FsWriterFinish),
            ("fs", "writer_close_id", RtOp::FsWriterClose),
            ("fs", "watch_open_id", RtOp::FsWatchOpen),
            ("fs", "watch_next_id", RtOp::FsWatchNext),
            ("fs", "watch_poll_id", RtOp::FsWatchPoll),
            ("fs", "watch_close_id", RtOp::FsWatchClose),
            ("fs", "reader_open_id", RtOp::FsReaderOpen),
            ("fs", "reader_read_id", RtOp::FsReaderRead),
            ("fs", "reader_size_id", RtOp::FsReaderSize),
            ("fs", "reader_close_id", RtOp::FsReaderClose),
            ("fs", "chown_ids", RtOp::FileInfoChown),
            ("cli", "stop_hold", RtOp::CliStopHold),
            ("cli", "stop_asked", RtOp::CliStopAsked),
            ("cli", "stop_done", RtOp::CliStopDone),
            ("cli", "stop_on", RtOp::CliStopOn),
            ("net", "send_file", RtOp::NetSendFile),
            ("net", "keepalive", RtOp::NetKeepAlive),
            ("net", "websocket_accept", RtOp::NetWebSocket),
            ("net", "websocket_key", RtOp::NetWebSocket),
            ("net", "websocket_mask", RtOp::NetWebSocket),
            ("net", "pieces_id", RtOp::ReaderFromFn),
            ("devices", "open_serial_id", RtOp::SerialOpen),
            ("devices", "read_serial", RtOp::SerialRead),
            ("devices", "write_serial", RtOp::SerialWrite),
            ("devices", "close_serial", RtOp::SerialClose),
            ("window", "open_id", RtOp::WindowOpen),
            ("window", "events_id", RtOp::WindowEvents),
            ("window", "texts_id", RtOp::WindowTexts),
            ("window", "size_id", RtOp::WindowSize),
            ("window", "scale_id", RtOp::WindowScale),
            ("window", "listen_id", RtOp::WindowListen),
            ("window", "set_title_id", RtOp::WindowTitle),
            ("window", "set_fullscreen_id", RtOp::WindowFullscreen),
            ("window", "lock_cursor_id", RtOp::WindowLockCursor),
            ("window", "close_id", RtOp::WindowClose),
            ("window", "wake_id", RtOp::WindowWake),
            ("window", "text_input_id", RtOp::WindowTextInput),
            ("window", "caret_id", RtOp::WindowCaret),
            ("window", "set_id", RtOp::WindowSet),
            ("window", "info_id", RtOp::WindowInfo),
            ("window", "monitors_id", RtOp::WindowMonitors),
            ("window", "monitor_names_id", RtOp::WindowMonitorNames),
            ("window", "preferences_id", RtOp::WindowPreferences),
            ("window", "present_id", RtOp::WindowPresent),
            ("window", "drag_out_id", RtOp::WindowDragOut),
            ("window", "access_id", RtOp::WindowAccess),
            ("window", "access_numbers_id", RtOp::WindowAccessNumbers),
            ("window", "access_texts_id", RtOp::WindowAccessTexts),
            ("window", "menu_id", RtOp::WindowMenu),
            ("audio", "sound_id", RtOp::AudioSound),
            ("audio", "decode_id", RtOp::AudioDecode),
            ("audio", "info_id", RtOp::AudioInfo),
            ("audio", "drop_sound_id", RtOp::AudioDropSound),
            ("audio", "play_id", RtOp::AudioPlay),
            ("audio", "stop_id", RtOp::AudioStop),
            ("audio", "set_id", RtOp::AudioSet),
            ("audio", "playing_id", RtOp::AudioPlaying),
            ("audio", "listen_id", RtOp::AudioListen),
            ("audio", "take_id", RtOp::AudioTake),
            ("audio", "stop_listening_id", RtOp::AudioStopListening),
            ("audio", "drop_recording_id", RtOp::AudioDropRecording),
            ("audio", "record_id", RtOp::AudioRecord),
            ("audio", "stream_id", RtOp::AudioStream),
            ("audio", "voice_id", RtOp::AudioVoice),
            ("audio", "voice_room_id", RtOp::AudioVoiceRoom),
            ("audio", "voice_feed_id", RtOp::AudioVoiceFeed),
            ("audio", "samples_id", RtOp::AudioSamples),
            ("audio", "position_id", RtOp::AudioPosition),
            ("audio", "now_id", RtOp::AudioNow),
            ("audio", "outputs_id", RtOp::AudioOutputs),
            ("audio", "inputs_id", RtOp::AudioInputs),
            ("audio", "use_output_id", RtOp::AudioUseOutput),
            ("audio", "opus_encoder_id", RtOp::AudioOpusEncoder),
            ("audio", "opus_encode_id", RtOp::AudioOpusEncode),
            ("audio", "opus_decoder_id", RtOp::AudioOpusDecoder),
            ("audio", "opus_decode_id", RtOp::AudioOpusDecode),
            ("audio", "drop_opus_id", RtOp::AudioOpusDrop),
            ("audio", "aac_decoder_id", RtOp::AudioAacDecoder),
            ("audio", "aac_decode_id", RtOp::AudioAacDecode),
            ("audio", "drop_aac_id", RtOp::AudioAacDrop),
            ("image", "decode_id", RtOp::ImageDecode),
            ("image", "size_id", RtOp::ImageSize),
            ("image", "pixels_id", RtOp::ImagePixels),
            ("image", "png_id", RtOp::ImagePng),
            ("image", "frames_id", RtOp::ImageFrames),
            ("image", "decode_float_id", RtOp::ImageDecodeFloat),
            ("image", "float_pixels_id", RtOp::ImageFloatPixels),
            ("image", "decode16_id", RtOp::ImageDecode16),
            ("image", "header_size_id", RtOp::ImageHeaderSize),
            ("font", "outline_id", RtOp::FontOutline),
            ("gpu", "screen_id", RtOp::DrawScreen),
            ("gpu", "frame_id", RtOp::DrawFrame),
            ("gpu", "clear_id", RtOp::DrawClear),
            ("gpu", "show_id", RtOp::DrawShow),
            ("gpu", "drop_frame_id", RtOp::DrawDropFrame),
            ("gpu", "close_id", RtOp::DrawClose),
            ("gpu", "texture_id", RtOp::DrawTexture),
            ("gpu", "compressed_id", RtOp::DrawCompressed),
            ("gpu", "drop_texture_id", RtOp::DrawDropTexture),
            ("gpu", "canvas_id", RtOp::DrawCanvas),
            ("gpu", "canvas_pixels_id", RtOp::DrawCanvasPixels),
            ("gpu", "canvas_texture_id", RtOp::DrawCanvasTexture),
            ("gpu", "state_id", RtOp::DrawState),
            ("gpu", "update_id", RtOp::DrawUpdate),
            ("gpu", "store_id", RtOp::DrawStore),
            ("gpu", "screen_info_id", RtOp::DrawScreenInfo),
            ("gpu", "limits_id", RtOp::DrawLimits),
            ("gpu", "devices_id", RtOp::MachineGpus),
            ("gpu", "features_id", RtOp::GpuFeatures),
            ("ai", "spent_text", RtOp::AiSpent),
            ("time", "machine_text_id", RtOp::MachineText),
            ("app", "machine_text_id", RtOp::MachineText),
            ("app", "keep_awake_id", RtOp::MachineKeepAwake),
            ("app", "folder_id", RtOp::AppFolder),
            ("tasks", "set_priority_id", RtOp::MachineThreadPriority),
            ("font", "machine_text_id", RtOp::MachineText),
            ("app", "open_id", RtOp::RunOpen),
            ("app", "notify_id", RtOp::MachineNotify),
            ("app", "secret_get_id", RtOp::AppSecretGet),
            ("app", "secret_set_id", RtOp::AppSecretSet),
            ("app", "secret_remove_id", RtOp::AppSecretRemove),
            ("app", "tray_open_id", RtOp::MachineTrayOpen),
            ("app", "tray_next_id", RtOp::MachineTrayNext),
            ("app", "tray_close_id", RtOp::MachineTrayClose),
        ];
        for (module, name, o) in hooks {
            let b = builtin(module, name).expect("in the catalog");
            assert_eq!((b.op, b.std_only), (Some(o), true), "{module}.{name}");
        }
        // `gpu.draw_id` is lowered by hand: the call settles its
        // pipeline's letters.
        let draw = builtin("gpu", "draw_id").expect("in the catalog");
        assert_eq!((draw.op, draw.std_only, draw.fresh), (None, true, "VIST"));
        let open = [
            ("fs", "read_text"),
            ("fs", "copy"),
            ("cli", "args"),
            ("net", "connect"),
            ("net", "listen_tls"),
            ("devices", "serial_ports"),
        ];
        for (module, name) in open {
            assert!(!builtin(module, name).expect("in the catalog").std_only);
        }
        // Only a module's functions are marked, never a method.
        let marked = BUILTINS.iter().filter(|b| b.std_only);
        assert!(
            marked
                .clone()
                .all(|b| b.recv.starts_with(char::is_lowercase))
        );
        let families = [
            "fs", "cli", "net", "devices", "window", "audio", "image", "gpu", "ai", "time", "app",
            "font", "tasks",
        ];
        assert_eq!(
            marked.filter(|b| families.contains(&b.recv)).count(),
            hooks.len() + 1
        );
    }

    /// `std.net`'s and `std.devices`' functions (spec 14.10, 14.18) are
    /// the catalog's, each with its op, and so are `std.math`'s constants:
    /// the checker, lowering and the interpreter have no other list.
    #[test]
    fn net_devices_and_math_constants_are_in_the_catalog() {
        let want = [
            ("net", "listen", RtOp::NetListen),
            ("net", "connect", RtOp::NetConnect),
            ("net", "bind", RtOp::NetBind),
            ("net", "connect_tls", RtOp::NetConnectTls),
            ("net", "listen_tls", RtOp::NetListenTls),
            ("net", "connect_quic", RtOp::NetConnectQuic),
            ("net", "listen_quic", RtOp::NetListenQuic),
            ("net", "connect_unix", RtOp::NetConnectUnix),
            ("net", "listen_unix", RtOp::NetListenUnix),
            ("devices", "serial_ports", RtOp::SerialPorts),
        ];
        for (module, name, o) in want {
            assert_eq!(op(module, name), Some(o), "{module}.{name}");
        }
        let family = |m: &str| BUILTINS.iter().filter(|b| b.recv == m).count();
        assert_eq!(family("net"), 15);
        assert_eq!(family("devices"), 5);
        // `connect_tls` has the defaults a program may leave out.
        let tls = builtin("net", "connect_tls").expect("in the catalog");
        let defaults: Vec<&str> = (tls.named.iter())
            .filter(|(_, _, d)| *d)
            .map(|(n, ..)| *n)
            .collect();
        assert_eq!(defaults, ["protocols", "roots", "cert", "key"]);
        assert_eq!(constant("math", "pi"), Some(std::f64::consts::PI));
        assert_eq!(constant("math", "inf"), Some(f64::INFINITY));
        assert!(constant("math", "nan").is_some_and(f64::is_nan));
        assert_eq!(constant("math", "sqrt"), None);
        assert_eq!(constant("net", "pi"), None);
    }

    /// A hook that can fail (`! E` in its line) has an op that can, so
    /// native code hands its error to the `try` around it.
    #[test]
    fn a_hook_that_can_fail_has_an_op_that_can() {
        let wrong: Vec<_> = (BUILTINS.iter())
            .filter(|b| b.std_only && matches!(b.ret, Tpl::Fails(..)))
            .filter(|b| b.op.is_some_and(|op| !op.can_fail()))
            .map(|b| format!("{}.{}", b.recv, b.name))
            .collect();
        assert!(wrong.is_empty(), "{wrong:?}");
    }
}
