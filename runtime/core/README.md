# runtime/core (`kavach-runtime-core`)

Code that both the interpreter and native code use, so the two give exactly the same results.

| File | Job |
|---|---|
| `src/lib.rs` | The crate's modules, and what it gives at its root |
| `src/print.rs` | How values print (spec 1.11): a `Float` or `Float32` in its shortest exact form, text between quotes |
| `src/numbers.rs` | Whole-number powers (spec 1.8), and whether two floats are near (spec 14.2) |
| `src/number_text.rs` | `x.text(places:, thousands:)` (spec 14.2): a number as text for people, the same in both engines |
| `src/messages.rs` | The texts of panics and warnings both engines show: full collections (spec 2.2, 2.9), indexes past the end, leaks a cycle kept (spec 6.2) |
| `src/place.rs` | Where work runs (spec 4.9, decision 0126): how many cores a program may use, where GPU work goes, how many `on threads` rounds run at once |
| `src/decimal.rs` | `Decimal`: exact base-10 numbers (spec 2.1) |
| `src/decimal_places.rs` | `Decimal<digits: d, places: p>` (spec 2.1): a value rounded to its places and checked against its digits, for the interpreter and native code |
| `src/wide.rs` | `bits` types wider than 64 bits (`Int<bits: 128>`, spec 2.1): their limits, and each operation checked against them, for the interpreter and native code |
| `src/file_info.rs` | A file's details, permissions and owner, renaming and removing a folder with its contents (spec 14.3), for the interpreter and native code |
| `src/copy_all.rs` | Copying a file (`fs.copy`) and a folder with everything in it (`fs.copy_all`, spec 14.3): each file complete before it replaces another, links copied as links, a path copied onto or into itself refused (tests of paths that meet in `src/copy_all_tests.rs`) |
| `src/env_file.rs` | Environment variables and `.env` files (spec 10.13, decision 0084): reading a file, and which value wins (`--env`, the real environment, then the file); the `Env` fake of `kavach test` (spec 11.5) |
| `src/json.rs` | JSON text (spec 2.12): a strict parser with limits and line/column errors, and the words decoding uses in its errors (its loop in `src/json/parse.rs`, the pieces of text in `src/json/read.rs`, writer in `src/json/write.rs`, tests in `src/json/tests.rs`); values are made by a `Build`er, a tree or a program's own values, or read piece by piece for decoding (`src/json/pull.rs`); an array cut into its items as its bytes come, for `json.items` (`src/json/items.rs`); the records JSON holds as text, `std.time`'s dates in `src/json/dates.rs` and `std.net`'s `IpAddress` and `Cidr` in `src/json/addresses.rs` (spec 14.10); the camelCase rule and the messages of *JSON names* in `src/json/names.rs` |
| `src/input.rs` | A line typed without being shown (`io.read_hidden`, spec 14.6, decision 0036) |
| `src/fs_error.rs` | Which path the `FsError` of a rename, a copy or a link names (spec 14.3): the one that caused it |
| `src/fs_scope.rs` | What a narrowed `uses` allows while its function runs: folders file access is kept inside (`uses Fs("./data")`, spec 8.1), resolving a path's `..` and links, and the programs that may run (`uses Process("git")`, 14.23); and the spans and seeds of blocks given to a call (4.8): the current span, what a spawned task keeps, ending spans; native code's provided values (3.12) in `src/fs_scope/provided.rs` |
| `src/gpu_setting.rs` | What `KAVACH_GPU` and `[run] gpu` ask for (spec 15.6): the system's choice, the CPU, a device's number or a vendor; and where a GPU `map` runs (spec 15.2) |
| `src/trace.rs` | Span ids and the W3C `traceparent` header (spec 14.12, decision 0107) |
| `src/writers.rs` | Files written piece by piece (`fs.create_writer`, spec 14.3): open writers by number, 64 KB gathered at a time, an unfinished file deleted |
| `src/files/readers.rs` | Files read at any offset (`fs.open`, spec 14.3): open readers by number, each read clamped to the file as a slice is |
| `src/secret_text.rs` | A panic's message with its values as `<secret>` (spec 8.7); `runtime/bare` includes it too |
| `src/seeded.rs` | `random.seeded`'s numbers: xoshiro256** seeded through SplitMix64 (spec 14.15) |
| `src/inbox.rs` | Events a thread of the runtime hears (a child's lines, its end), kept for the task waiting for them, which is woken at the next one |
| `src/tasks.rs` | The scheduler tasks take turns by (spec 9.7), for the interpreter and native code alike: passing the turn in `src/tasks/turns.rs`, choosing a worker's next task in `src/tasks/pick.rs` (one turn per worker, decision 0049), tasks waiting for sockets in `src/tasks/io.rs` (decision 0046), tests in `src/tasks/tests.rs` |
| `src/reads.rs` | The files a program read while it ran, less those it wrote or watches itself, for `kavach run --watch` and `--hot` (spec 10.5): noted by the interpreter and native code, kept in memory or appended to the file `KAVACH_WATCH_READS` names |
| `src/processes.rs` | `spawn process` (spec 9.8, decision 0075): starting the program again to run one call, reading what the child prints, and in the child, which call and its arguments |
| `src/zones.rs` | Time zones (spec 14.4, decision 0064): a zone's offset from UTC at a moment, through `jiff`, and on Windows the zone the system is set to, by its IANA name |
| `src/clipboard.rs` | The system clipboard (spec 14.17, decisions 0066, 0176): text, pictures, HTML and lists of files, through `arboard` |
| `src/serial.rs` | Serial ports (spec 14.18, decision 0068): the open ports by number, through `serial2` |
| `src/text_methods.rs` | Text methods the interpreter and native code share: `capitalize`, `title`, `words`, padding, `truncate`, `is_blank`, `last_index_of`, `count`, removing a prefix or suffix, `repeat` (spec 14.2) |
| `src/regex.rs` | Regular expressions (spec 14.8): a linear-time engine, and an advanced one with a backtracking limit |
| `src/agents.rs` | The bookkeeping of agents' guards (spec 8.3, 8.5, 8.6): asking a person; limit totals over rolling windows, shared by an agent's handles, in `src/agents/totals.rs`, the audit log in `src/agents/audit.rs`, the state file in `src/agents/state.rs`, a `test` block's scripted approvals in `src/agents/scripted.rs` (tests in `src/agents/tests.rs`) |
| `src/app.rs` | `std.app`'s folders by each system's rule, and the crash report a panic writes (spec 14.30) |
| `src/chrome_trace.rs` | Spans written as a Chrome trace when `KAVACH_TRACE` names a file (spec 14.12) |
| `src/fake_clock.rs` | The `Clock` fake of `kavach test` (spec 11.5), for the interpreter and native code: it starts at 2026-01-01, and sleeping moves it on at once |
| `src/fake_fs.rs` | The `Fs` fake of `kavach test` (spec 11.5), for the interpreter and native code: files in memory, decided from the case's seed or empty, with the permission bits set on them and links; moves and copies in `src/fake_fs/moves.rs`, readers and writers by number in `src/fake_fs/opened.rs`, and what a dry run puts in its place in `src/fake_fs/layer.rs` (tests in `src/fake_fs_tests.rs`) |
| `src/driver_threads.rs` | Work in the GPU's driver on threads of their own (opening a device for later, compiling kernels ahead), counted, so the program's end waits for it (`settle`): a process ended in the middle can hang. Here, not in `runtime/gpu`, as every program's end asks |
| `src/dry_disk.rs`, `src/dry_disk/` | The files of `kavach run --dry-run` (spec 8.5): the real disk, with the run's changes over it in memory |
| `src/fake_window.rs` | The `Window` and `Input` fakes of `kavach test` (spec 11.5, 11.8), for the interpreter and native code: windows in memory, their settings read back, generated or scripted events that end, generated gamepads or those scripted pad events move (`fake_window/`: one window, generated events, the script and its text, tests) |
| `src/fake_net.rs` | The `Net` fake of `kavach test` (spec 11.5), for the interpreter and native code: a connect fails or reaches a fake server, decided from the case's seed and the address; the server answers once, with HTTP to an HTTP request |
| `src/fine_clock.rs` | A nanosecond clock that never jumps, and the spin at the end of a precise wait (spec 14.4) |
| `src/journal.rs` | The journal of a durable agent (spec 8.5, decision 0025): events, call outcomes and ends as JSON lines, and the events a crash left unfinished; which event a durable agent's send has in the receiver's journal (`src/journal/sends.rs`, decision 0314); and the journal of a whole run in `src/journal/run.rs` (spec 10.18, decision 0173): each answer from outside written down under `kavach run --record`, given back in order under `--replay` |
| `src/journal/calls.rs` | Which outcome in the journal is which call's (decision 0312): a call's number, the place of a clock reading or a time limit |
| `src/log.rs` | Where `std.log` writes (spec 14.12): the console, and a file set aside when it grows past a size (tests in the file); whether standard output shows colors (`io.colors()`, spec 14.6) |
| `src/math.rs` | `std.math`'s inexact functions (`pow`, `sin` to `atan2`, `exp`, `ln`) from the pure-Rust `libm` crate, the same bits on every system (spec 14.5, decision 0122) |
| `src/profiler.rs` | The hooks a live profiler sets (spec 14.12, decision 0123): a span begins and ends, and the GPU's timed work; `runtime/tracy` sets them |
| `src/base64.rs` | `std.base64` (spec 14.20): standard and URL-safe base64, decoded strictly |
| `src/compress.rs` | `std.compress` (spec 14.21): gzip, deflate, zstd, brotli and lz4, decoding stopped at a limit |
