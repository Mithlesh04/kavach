// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Every conformance test and example must resolve as the spec says.

use kavach_resolver::resolve_program;
use std::fs;
use std::path::{Path, PathBuf};

/// The standard library modules every program has, as the driver adds
/// them after the program's own file.
const BUILTIN: [(&str, &str); 104] = [
    ("std.json", include_str!("../../../stdlib/json/json.kav")),
    ("std.text", include_str!("../../../stdlib/text/text.kav")),
    (
        "std.collections",
        include_str!("../../../stdlib/collections/collections.kav"),
    ),
    ("std.math", include_str!("../../../stdlib/math/math.kav")),
    ("std.fs", include_str!("../../../stdlib/fs/fs.kav")),
    (
        "std.time.digits",
        include_str!("../../../stdlib/time/digits.kav"),
    ),
    ("std.time", include_str!("../../../stdlib/time/time.kav")),
    (
        "std.time.patterns",
        include_str!("../../../stdlib/time/patterns.kav"),
    ),
    (
        "std.time.format",
        include_str!("../../../stdlib/time/format.kav"),
    ),
    (
        "std.time.period",
        include_str!("../../../stdlib/time/period.kav"),
    ),
    ("std.net", include_str!("../../../stdlib/net/net.kav")),
    ("std.http", include_str!("../../../stdlib/http/http.kav")),
    ("std.cli", include_str!("../../../stdlib/cli/cli.kav")),
    (
        "std.crypto",
        include_str!("../../../stdlib/crypto/crypto.kav"),
    ),
    ("std.regex", include_str!("../../../stdlib/regex/regex.kav")),
    (
        "std.base64",
        include_str!("../../../stdlib/base64/base64.kav"),
    ),
    (
        "std.compress",
        include_str!("../../../stdlib/compress/compress.kav"),
    ),
    (
        "std.window",
        include_str!("../../../stdlib/window/window.kav"),
    ),
    (
        "std.window.desktop",
        include_str!("../../../stdlib/window/desktop.kav"),
    ),
    (
        "std.window.pixels",
        include_str!("../../../stdlib/window/pixels.kav"),
    ),
    (
        "std.window.access",
        include_str!("../../../stdlib/window/access.kav"),
    ),
    (
        "std.window.drag",
        include_str!("../../../stdlib/window/drag.kav"),
    ),
    (
        "std.window.menus",
        include_str!("../../../stdlib/window/menus.kav"),
    ),
    (
        "std.window.state",
        include_str!("../../../stdlib/window/state.kav"),
    ),
    (
        "std.window.decoding",
        include_str!("../../../stdlib/window/decoding.kav"),
    ),
    ("std.input", include_str!("../../../stdlib/input/input.kav")),
    ("std.audio", include_str!("../../../stdlib/audio/audio.kav")),
    ("std.video", include_str!("../../../stdlib/video/video.kav")),
    ("std.vec", include_str!("../../../stdlib/vec/vec.kav")),
    ("std.image", include_str!("../../../stdlib/image/image.kav")),
    ("std.font", include_str!("../../../stdlib/font/font.kav")),
    (
        "std.reflect",
        include_str!("../../../stdlib/reflect/reflect.kav"),
    ),
    (
        "std.tensor.shapes",
        include_str!("../../../stdlib/tensor/shapes.kav"),
    ),
    (
        "std.tensor.exact",
        include_str!("../../../stdlib/tensor/exact.kav"),
    ),
    (
        "std.tensor.ops",
        include_str!("../../../stdlib/tensor/ops.kav"),
    ),
    (
        "std.tensor.reduce",
        include_str!("../../../stdlib/tensor/reduce.kav"),
    ),
    (
        "std.tensor.order",
        include_str!("../../../stdlib/tensor/order.kav"),
    ),
    (
        "std.tensor.linalg",
        include_str!("../../../stdlib/tensor/linalg.kav"),
    ),
    (
        "std.tensor.decompose",
        include_str!("../../../stdlib/tensor/decompose.kav"),
    ),
    (
        "std.tensor.fft",
        include_str!("../../../stdlib/tensor/fft.kav"),
    ),
    (
        "std.tensor.quant",
        include_str!("../../../stdlib/tensor/quant.kav"),
    ),
    (
        "std.tensor.drawn",
        include_str!("../../../stdlib/tensor/drawn.kav"),
    ),
    (
        "std.tensor",
        include_str!("../../../stdlib/tensor/tensor.kav"),
    ),
    (
        "std.collections.grouping",
        include_str!("../../../stdlib/collections/grouping.kav"),
    ),
    (
        "std.collections.stats",
        include_str!("../../../stdlib/collections/stats.kav"),
    ),
    ("std.bytes", include_str!("../../../stdlib/bytes/bytes.kav")),
    (
        "std.table.csv",
        include_str!("../../../stdlib/table/csv.kav"),
    ),
    (
        "std.table.grid",
        include_str!("../../../stdlib/table/grid.kav"),
    ),
    ("std.table", include_str!("../../../stdlib/table/table.kav")),
    ("std.app.tray", include_str!("../../../stdlib/app/tray.kav")),
    ("std.app", include_str!("../../../stdlib/app/app.kav")),
    (
        "std.process",
        include_str!("../../../stdlib/process/process.kav"),
    ),
    (
        "std.system.parts",
        include_str!("../../../stdlib/system/parts.kav"),
    ),
    (
        "std.system",
        include_str!("../../../stdlib/system/system.kav"),
    ),
    ("std.gpu", include_str!("../../../stdlib/gpu/gpu.kav")),
    (
        "std.gpu.devices",
        include_str!("../../../stdlib/gpu/devices.kav"),
    ),
    (
        "std.gpu.modes",
        include_str!("../../../stdlib/gpu/modes.kav"),
    ),
    ("std.tasks", include_str!("../../../stdlib/tasks/tasks.kav")),
    (
        "std.literals",
        include_str!("../../../stdlib/literals/literals.kav"),
    ),
    (
        "std.http.upgrade",
        include_str!("../../../stdlib/http/upgrade.kav"),
    ),
    (
        "std.http.multipart",
        include_str!("../../../stdlib/http/multipart.kav"),
    ),
    (
        "std.http.server",
        include_str!("../../../stdlib/http/server.kav"),
    ),
    (
        "std.http.message",
        include_str!("../../../stdlib/http/message.kav"),
    ),
    (
        "std.http.client",
        include_str!("../../../stdlib/http/client.kav"),
    ),
    (
        "std.http.hpack",
        include_str!("../../../stdlib/http/hpack.kav"),
    ),
    ("std.term", include_str!("../../../stdlib/term/term.kav")),
    ("std.log", include_str!("../../../stdlib/log/log.kav")),
    (
        "std.http.h2.wire",
        include_str!("../../../stdlib/http/h2wire.kav"),
    ),
    (
        "std.http.h2.client",
        include_str!("../../../stdlib/http/h2client.kav"),
    ),
    ("std.http.h2", include_str!("../../../stdlib/http/h2.kav")),
    (
        "std.http.h2.serving",
        include_str!("../../../stdlib/http/h2serving.kav"),
    ),
    (
        "std.http.remembering",
        include_str!("../../../stdlib/http/remembering.kav"),
    ),
    ("std.http.url", include_str!("../../../stdlib/http/url.kav")),
    (
        "std.http.caching",
        include_str!("../../../stdlib/http/caching.kav"),
    ),
    (
        "std.http.compressing",
        include_str!("../../../stdlib/http/compressing.kav"),
    ),
    (
        "std.http.cookies",
        include_str!("../../../stdlib/http/cookies.kav"),
    ),
    (
        "std.http.cors",
        include_str!("../../../stdlib/http/cors.kav"),
    ),
    (
        "std.http.files",
        include_str!("../../../stdlib/http/files.kav"),
    ),
    (
        "std.http.streaming",
        include_str!("../../../stdlib/http/streaming.kav"),
    ),
    ("std.http.h3", include_str!("../../../stdlib/http/h3.kav")),
    (
        "std.http.h3.serving",
        include_str!("../../../stdlib/http/h3serving.kav"),
    ),
    ("std.http.jar", include_str!("../../../stdlib/http/jar.kav")),
    (
        "std.http.progress",
        include_str!("../../../stdlib/http/progress.kav"),
    ),
    (
        "std.http.websocket",
        include_str!("../../../stdlib/http/websocket.kav"),
    ),
    (
        "std.http.testing",
        include_str!("../../../stdlib/http/testing.kav"),
    ),
    (
        "std.http.eventsource",
        include_str!("../../../stdlib/http/eventsource.kav"),
    ),
    (
        "std.http.policy",
        include_str!("../../../stdlib/http/policy.kav"),
    ),
    (
        "std.http.proxying",
        include_str!("../../../stdlib/http/proxying.kav"),
    ),
    (
        "std.http.sending",
        include_str!("../../../stdlib/http/sending.kav"),
    ),
    ("std.ai", include_str!("../../../stdlib/ai/ai.kav")),
    (
        "std.ai.anthropic",
        include_str!("../../../stdlib/ai/anthropic.kav"),
    ),
    (
        "std.random.quantile",
        include_str!("../../../stdlib/random/quantile.kav"),
    ),
    (
        "std.random",
        include_str!("../../../stdlib/random/random.kav"),
    ),
    ("std.uuid", include_str!("../../../stdlib/uuid/uuid.kav")),
    ("std.memo", include_str!("../../../stdlib/memo/memo.kav")),
    (
        "std.markup",
        include_str!("../../../stdlib/markup/markup.kav"),
    ),
    ("std.test", include_str!("../../../stdlib/test/test.kav")),
    (
        "std.clipboard",
        include_str!("../../../stdlib/clipboard/clipboard.kav"),
    ),
    (
        "std.devices",
        include_str!("../../../stdlib/devices/devices.kav"),
    ),
    (
        "std.agents",
        include_str!("../../../stdlib/agents/agents.kav"),
    ),
    (
        "std.grpc.wire",
        include_str!("../../../stdlib/grpc/wire.kav"),
    ),
    (
        "std.grpc.protobuf",
        include_str!("../../../stdlib/grpc/protobuf.kav"),
    ),
    (
        "std.grpc.frames",
        include_str!("../../../stdlib/grpc/frames.kav"),
    ),
    ("std.grpc", include_str!("../../../stdlib/grpc/grpc.kav")),
];

/// `src` followed by the standard library modules, and every module (the
/// program's own first).
fn with_builtins(src: &str) -> (String, Vec<kavach_resolver::Module>) {
    let mut all = String::new();
    let mut modules = Vec::new();
    for (name, text) in [("main", src)].into_iter().chain(BUILTIN) {
        let start = all.len() as u32;
        all.push_str(text);
        if !all.ends_with('\n') {
            all.push('\n');
        }
        modules.push(kavach_resolver::Module {
            name: name.into(),
            start,
            end: all.len() as u32,
            package: String::new(),
            library: name != "main",
            root: false,
        });
    }
    (all, modules)
}

fn kav_files(dir: &Path, out: &mut Vec<PathBuf>) {
    // Project folders (several modules) are checked by the conformance
    // runner, which compiles them together.
    if dir.join("kavach.toml").is_file() && dir.join("src").is_dir() {
        return;
    }
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            kav_files(&path, out);
        } else if path.extension().is_some_and(|e| e == "kav") {
            out.push(path);
        }
    }
}

/// Files that parse cleanly must have no resolver errors, unless they are
/// compile-error tests: then errors may only be on the lines marked
/// `// error:`. For the rules the resolver owns, it must find the error.
#[test]
fn conformance_tests_and_examples_resolve() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut files = Vec::new();
    kav_files(&root.join("tests/conformance"), &mut files);
    kav_files(&root.join("examples"), &mut files);

    let resolver_rules = [
        "let-cannot-be-reassigned.kav",
        "no-duplicate-name-in-scope.kav",
        "variables-use-snake-case.kav",
        "types-use-pascal-case.kav",
        "unknown-name.kav",
        "locals-only-after-let.kav",
        "parameters-cannot-be-reassigned.kav",
    ];
    // Each file on its own, on every core; in the files' order.
    let results = in_parallel(&files, |path| {
        let src = fs::read_to_string(path).unwrap();
        let (all, modules) = with_builtins(&src);
        let mut parsed = kavach_parser::parse(&all);
        if !parsed.errors.is_empty() {
            return None; // syntax-error tests belong to the parser
        }
        let name = path.file_name().unwrap().to_string_lossy().to_string();
        let marked: Vec<usize> = (src.lines().enumerate())
            .filter(|(_, l)| l.contains("// error:"))
            .map(|(i, _)| i + 1)
            .collect();
        let errors: Vec<(usize, String)> = resolve_program(&mut parsed.file, &modules)
            .errors
            .iter()
            .filter(|e| e.span.start < modules[0].end)
            .map(|e| {
                (
                    src[..e.span.start as usize].matches('\n').count() + 1,
                    e.message.clone(),
                )
            })
            .collect();
        let on_marked_lines = errors.iter().all(|(l, _)| marked.contains(l));
        let found = !errors.is_empty() || !resolver_rules.contains(&name.as_str());
        let ok = on_marked_lines && found;
        Some((!ok).then(|| format!("{name} (marked lines {marked:?}): {errors:?}")))
    });
    let checked = results.iter().flatten().count();
    let problems: Vec<String> = results.into_iter().flatten().flatten().collect();
    assert!(checked > 90, "only {checked} files checked");
    assert!(problems.is_empty(), "\n{}", problems.join("\n"));
}

/// `f` of each of `items`, in their order, worked out on as many threads
/// as the machine has (`RUST_TEST_THREADS` at most, when it is set).
fn in_parallel<T: Sync, R: Send>(items: &[T], f: impl Fn(&T) -> R + Sync) -> Vec<R> {
    let cores = std::thread::available_parallelism().map_or(1, |n| n.get());
    let limit = std::env::var("RUST_TEST_THREADS")
        .ok()
        .and_then(|n| n.parse().ok());
    let threads = limit.map_or(cores, |n: usize| cores.min(n.max(1)));
    let next = std::sync::atomic::AtomicUsize::new(0);
    let mut out: Vec<(usize, R)> = std::thread::scope(|s| {
        let workers: Vec<_> = (0..threads)
            .map(|_| {
                s.spawn(|| {
                    let mut done = Vec::new();
                    loop {
                        let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        let Some(item) = items.get(i) else {
                            return done;
                        };
                        done.push((i, f(item)));
                    }
                })
            })
            .collect();
        workers
            .into_iter()
            .flat_map(|w| w.join().unwrap())
            .collect()
    });
    out.sort_by_key(|(i, _)| *i);
    out.into_iter().map(|(_, r)| r).collect()
}
