# runtime/native (`kavach-runtime-native`)

The run-time library of native Kavach programs ([decision 0016](../../docs/decisions/0016-native-runtime-and-executables.md)): what compiled code calls for heap values, printing, panics and errors. Its output must match the interpreter exactly.

It is built two ways: as a Rust library the compiler uses for `kavach run --native`, and as a static library that `kavach build` links into every executable. Every function native code calls is an unmangled `extern "C"` symbol, so both ways find it.

This is the only crate with `unsafe` Rust: exporting unmangled symbols, calling the compiled entry function, and turning object pointers back into objects. Each use has a `SAFETY:` comment.

| File | Job |
|---|---|
| `src/lib.rs` | `start`, `run_entry`, and `kv_main`, the start of an executable; `kv_lib_enter` and `kv_lib_leave`, around each call into a library (decision 0026) |
| `src/heap.rs` | Object layout (read by generated code), reference counts, copy-on-write, freeing, the leak counter |
| `src/shapes.rs` | The program's heap types; reading text, lengths, items and slots out of objects |
| `src/text_items.rs` | Items of a list of text: short text inside the item, longer text as a pointer ([design](../../docs/architecture/flat-lists.md#lists-of-text)) |
| `src/text_items/in_place.rs` | An item of a list of text tested where it is (`contains`, `starts_with`, `ends_with`, `==`), with no object made |
| `src/radix.rs` | Radix sort for lists of integers |
| `src/lists.rs` | A list's buffer: changing it as a `Vec`, adding to it |
| `src/list_edits.rs` | `xs.insert(at, item)`, `xs.remove(at)` and `xs.remove_many(places)` (spec 2.2): items put into a list and taken out of it, in place |
| `src/ring.rs` | A push onto a full ring in O(1): its items a window that moves along a buffer with room for twice as many |
| `src/flat.rs` | Flat lists of plain records: boxing items for generic code, unboxing them back ([design](../../docs/architecture/flat-lists.md)) |
| `src/columns.rs` | Lists of `Columns` records, each field in a column: read as rows and laid out again for generic code (spec 2.26) |
| `src/pool.rs` | A pool for small objects: free lists per size, cut from 4 MB blocks on huge pages |
| `src/small_blocks.rs` | Small blocks for all that Rust code allocates: a free list per size per thread, cut from regions on huge pages |
| `src/text.rs` | Text contents: up to 30 bytes inside the object, longer text in a heap buffer |
| `src/table.rs` | The hash table behind maps and sets ([design](../../docs/architecture/hash-maps.md)); `src/table/grow.rs` doubles an index of integer keys in place; `src/table/view.rs` keeps the `IntView` generated code probes and sets integer keys through; `src/table/entries.rs` holds the entries in insertion order, laid out so generated code can add one |
| `src/rt.rs` | Printing, panics, integer checks, the stack limit |
| `src/rt_data.rs` | Run-time functions for heap values: text, lists, records, optionals; `kv_rt`, the core's entry for built-in operations |
| `src/rt_families.rs` | The entries of the core's families of built-in methods (lists, sorting and joining lists, maps, text, numbers), apart from `kv_rt`, so a program links only the families it uses (decision 0024) |
| `src/rt_numbers.rs` | `Decimal`, `wrapping_*`/`checked_*`, `parse` |
| `src/rt_whole.rs` | Whole numbers with their own limits (`UInt<bits: 12>`, `Int<range: 1..=65535>`, spec 2.1): each operation checked against them |
| `src/rt_wide.rs` | `bits` types wider than 64 (`Int<bits: 128>`): `BigInt` values, each operation checked through `runtime/core`'s `wide.rs` |
| `src/rt_par.rs` | `on cores` loops (decisions 0031, 0126): a kept pool of workers runs the chunks of one loop at a time, at most `cores(n)` of them; a loop that finds another running (tasks that each run one) runs alone on its own thread, and the workers stop helping while several run |
| `src/rt_errors.rs` | `context` and the error of a failed `parse` |
| `src/rt_text.rs` | More methods of text and lists: `replace`, `sort`, `join`, … (spec 14.2) |
| `src/rt_text_methods.rs` | Text methods from `runtime/core`: `capitalize`, `title`, `words`, padding and the rest (spec 14.2), an entry of their own |
| `src/rt_views.rs` | Text views and builders (spec 2.18), an entry of their own: a long `StrView` is its string's object and a byte range (`Data::View`), with nothing copied, as are its slices with `#`; a builder's `insert`, `remove` and `replace` change it in place, and `TextBuilder.capacity(n)` makes its room at once |
| `src/rt_std.rs` | `std.fs` (atomic writes), `std.time`, `std.math`, `std.io`, `std.cli` |
| `src/reads.rs` | The files a program reads, and those it writes or watches itself, noted for `kavach run --watch --native` (spec 10.5) through `runtime/core`'s `reads.rs` |
| `src/rt_fine_clock.rs` | `time.monotonic_ns` (spec 14.4): the CPU's time-stamp counter where it runs at a steady rate, measured once against the system's clock; the system's clock elsewhere |
| `src/rt_memory.rs` | The global allocator: an allocation the system refuses is a panic, `panic: out of memory` with exit code 101 (spec 5.6), not Rust's abort |
| `src/huge_pages.rs` | Blocks of 2 MB or more asked for on huge pages (`madvise` on Linux), as most Linux systems give them only when asked |
| `src/rt_stop.rs` | Ctrl+C, `SIGTERM` and closing the console (spec 5.8, decision 0063): the finishing end hooks run (`rt_end`), then exit code 130 or 143; a second one ends at once |
| `src/rt_zone.rs` | Time zones (spec 14.4): `time.zone_offset` through `runtime/core`; its own entry, so only programs that use zones link `jiff` and the zone data |
| `src/rt_clipboard.rs` | The clipboard (spec 14.17): text, pictures, HTML and lists of files through `runtime/core`; its own entry, so only programs that use it link `arboard` |
| `src/rt_process.rs` | `spawn process f(args)` (spec 9.8): the call run in a child, its value or error given back as JSON; its own entry, so only programs that use it link it |
| `src/rt_serial.rs` | Serial ports (spec 14.18): by number, through `runtime/core`; its own entry, so only programs that use them link `serial2` |
| `src/rt_tasks.rs` | Tasks (spec 9), taking turns through the scheduler in `runtime/core` |
| `src/unwind_tables.rs` | Registers the unwind tables of code the JIT made (decision 0065), so a panic stops only its task in `kavach run --native` too |
| `src/crash_stack.rs` | The functions running at a panic, for crash reports (spec 14.30): the stack walked with the system's unwinder, each frame named from the table a build gives, or LLVM's `prefix` mark before the function |
| `src/rt_task_errors.rs` | An error nobody reads (spec 9.1): printed when its task is freed, or when the program ends |
| `src/rt_waits.rs` | Waiting: for a time, a socket or a channel, while other tasks run; refused inside `Shared.update` |
| `src/rt_coroutines.rs` | Tasks as coroutines on the main thread, with `corosensei` (decision 0048): the context each switch saves and restores |
| `src/rt_drops.rs` | `Drop` (spec 6.1): a value's last release waits for its `drop`, which runs at the next statement boundary |
| `src/rt_end.rs` | What runs when a program ends: finishing hooks (logs, traces, GPU errors) however it ends, and freeing hooks (for the leak check) only when `main` returns; `end_now`, the end of a panic, `cli.exit` or a stop: output flushed, then no destructors or exit handlers |
| `src/rt_agents.rs` | Agents (spec 8.3): started agents' guards (bookkeeping from `runtime/core`), the stack of running agents, each call's checks |
| `src/rt_approvals.rs` | Approval requests answered in code (spec 14.16): `agents.waiting` and `answer`, in the project's agents folder, through `runtime/core` |
| `src/rt_replays.rs` | Events run again after a restart (decision 0072): each a task `start` waits for until it ends or asks a person; one left waiting is joined by a send of the same event, and its outcome goes to the audit log |
| `src/rt_ai.rs` | `ask<T>` (spec 8.4): the model call from `runtime/core`, the answer decoded as `T`, asked again when it doesn't fit |
| `src/opaque.rs` | A feature's own values (sockets, regexes) in heap objects, freed through the feature's functions so other programs don't link its code (decision 0024) |
| `src/rt_channels.rs` | Channels (spec 9.4), as in the interpreter |
| `src/rt_channels/try_take.rs` | `receive.try_take()` (spec 9.4): the next value if one is there, or `none`, never waiting |
| `src/rt_bytes.rs` | `Bytes` (spec 2.13): raw data in one buffer |
| `src/rt_net.rs` | `std.net` (spec 14.10): TCP, with the code in `runtime/core` |
| `src/rt_fake_window.rs` | The `Window` and `Input` fakes of a native test (spec 11.2): the interpreter's windows in memory, from `runtime/core`, with the script `kavach test` hands over; screens that draw nothing, dialogs that cancel, fake trays |
| `src/rt_fake_clock.rs` | The `Clock` fake of a native test (spec 11.2), given or from `time.freeze` on (14.4): the interpreter's clock, from `runtime/core` |
| `src/rt_fake_net.rs` | The `Net` fake of a native test (spec 11.2): connections to the interpreter's fake server, from `runtime/core` |
| `src/rt_writers.rs` | `FileWriter` (spec 14.3): its own entry, by the writer's number, which carries `FileReader` too |
| `src/rt_readers.rs` | `FileReader` (spec 14.3): a file read at any offset, by the reader's number |
| `src/rt_strings.rs` | Text: making it, string interpolation, its length, comparing and `+` (growing text with one holder in place); split from `rt_data.rs`, which re-exports these |
| `src/rt_scopes.rs` | Each task's scope stack: folders of `uses Fs(…)`, the program of `uses Process(…)`, spans and seeds of blocks given to a call (spec 4.8), swapped as tasks take turns |
| `src/rt_files.rs` | Files read as a `for` loop goes: `fs.lines`, `fs.chunks` (spec 14.3) |
| `src/rt_map.rs` | `fs.map` (spec 14.3): a file, or part of it, mapped into memory, read only, as the bytes of a `Bytes` value; let go with its last holder |
| `src/mapped_lists.rs` | Lists that read their numbers in place from a mapped file, behind `tensor.view_bytes` (spec 14.33, decision 0184): made, copied before any change, a view again for another thread, freed without their numbers |
| `src/mapped_lists/tests.rs` | Its tests: read in place, a set or a push copies, a task gets a view, the last holder lets the mapping go, numbers not aligned aren't viewed |
| `src/rt_nan.rs` | The NaN watch (spec 5.9): a watched float operation worked out and checked; its own entry, so only programs built with the watch link it |
| `src/send.rs` | Deep copies of a value for a task that runs ahead on another thread; cells that copies share (`Shared`, channels, tasks) |
| `src/send/shared.rs` | `Shared` values (spec 6.2): the cell and its lock (decision 0052), making one, `get`, `set` and printing its value, the leak check's list of cells, and `Weak`s around a cell |
| `src/send/update.rs` | `update`'s hold on a `Shared` value's lock while its function runs, and letting go of it after a panic (decision 0065) |
| `src/send/crossed.rs` | Waiting for a `Shared` value's lock; `update`s that would wait for each other panic in the task whose wait closes the circle (spec 6.2, decision 0153), a wait to print a `Shared` among them, at the `print`'s line |
| `src/live.rs` | Counting live objects for the leak check, per thread when tasks run at once |
| `src/never_panic_tests.rs` | A test that the runtime calls KIR lists as never panicking (decision 0160) hold no panic |
| `src/rt_regex.rs` | `std.regex`, with the engine from `runtime/core` |
| `src/rt_json_items.rs` | `json.items<T>` (spec 2.12): a stream that cuts the items of a JSON array out of a stream of bytes as it is read, and decodes each as `json.decode` does |
| `src/rt_json_decode.rs` | `json.decode<T>`: JSON into typed values by their shape, with record defaults passed in as templates; it tries `src/rt_json_pull.rs` first, which reads straight from the text |
| `src/rt_json_fields.rs` | The fields of a record or variant read from JSON: from the text, the type's template of defaults, or `none` |
| `src/rt_json_members.rs` | JSON read into an inline union (spec 2.6): the first member it fits, a `Json` member last |
| `src/rt_json_wholes.rs` | The plan of where whole numbers with their own limits (`UInt<bits: 12>`, `Int<range: …>`) and `Decimal<digits: d, places: p>`s are in a type `json.decode` reads, so their limits are checked |
| `src/rt_json_build.rs` | `json.parse` straight into `Json` values: maps made at their final size, repeated values shared |
| `src/rt_json.rs` | `std.json`: JSON text to and from `Json` values, with the parser from `runtime/core` |
| `src/rt_json_of.rs` | `json.of` of a dict of `Json` values: the dict becomes the object's map, shared, with no text in between |
| `src/rt_log.rs` | `std.log`'s lines (spec 14.12): written as `[log]` in `kavach.toml` says, with `runtime/core`'s log writer |
| `src/rt_journal.rs` | Durable agents (spec 8.5): each agent's journal (`runtime/core`), the events left unfinished, values to and from JSON; its own entry, so only programs with a durable agent link it |
| `src/rt_ptr.rs` | Raw memory (spec 6.4): `alloc` and `free` are C's `calloc` and `free`; text copied for C with a zero byte after it, and C's text copied back, UTF-8, UTF-16 or in the ANSI code page (10.7); text and errors across a library's boundary, `<package>_free` and `<package>_last_error` (10.10) |
| `src/rt_otlp.rs` | Log events, spans and metrics to an OpenTelemetry collector (spec 14.12), with `runtime/net`'s exporter; its own entry, so only programs that export link it |
| `src/rt_cli.rs` | `cli.parse<T>()`: reading and converting the arguments |
| `src/rt_maps.rs` | Map and set operations, `Shared`, `list[i] = v` |
| `src/rt_maps/known_keys.rs` | `map["key"]` for a constant key: each key's hash and entry kept by its address, and the key object held once found twice, so a JSON object's key is found by comparing addresses |
| `src/display.rs` | Printing (spec 1.11) |
| `src/equality.rs` | Equality (spec 1.8), ordering and hashing of values; map keys and set items where NaN equals NaN (spec 2.2) |
| `src/rt_crypto.rs` | `std.crypto` (spec 14.19): its own entry, so only a program that uses it links `ring` and `argon2` |
| `src/rt_base64.rs` | `std.base64` (spec 14.20): its own entry |
| `src/rt_compress.rs` | `std.compress` (spec 14.21): its own entry |
| `src/rt_console.rs` | Colors in the Windows console (spec 14.13): the console's virtual terminal mode turned on when a program or `kavach` starts |
| `src/rt_draw.rs` | `std.gpu`'s drawing (spec 14.24): its own entry, by number |
| `src/rt_gpu/check.rs` | `KAVACH_GPU=check` (spec 15.2): a `map`'s results on the GPU compared with the CPU's, floats with `near` |
| `src/rt_gpu/choice.rs` | Choosing a GPU (spec 15.6): the `GpuPlace` scope runtime/gpu asks, and the start's check that every GPU the program names is there |
| `src/rt_gpu/grouped.rs` | A sum per key on the GPU (spec 15.5): the kernel's table, read with keys in the order first seen, and the dict made from it; the CPU does it when a whole-number part leaves its type |
| `src/rt_gpu/keyed.rs` | Counts per key and first rows on the GPU (spec 15.5): the dict of counts, or the rows at each key's first place, from the kernel's table |
| `src/rt_gpu/range.rs` | `(a..b).map(f)` on the GPU (spec 15.2): the range's ends `GpuMap` gets, its first number and its length |
| `src/rt_gpu/slice.rs` | `xs[a:b:step]` of a list in GPU memory (spec 15.4): made there by the GPU when its items are only there or the slice stays there, else on the CPU |
| `src/rt_gpu/tensor.rs` | `std.tensor`'s operations on the GPU (spec 15.10, decisions 0254 and 0255): run where a tensor's numbers are, or with `KAVACH_GPU=on`; the result left only there until the CPU reads it; `where`'s three lists; `var`'s means first |
| `src/rt_gpu/tensor_rounding.rs` | `Float32` sums, means and variances along an axis on the GPU: each lane's exact parts divided and rounded once here, as `std.tensor.exact` does |
| `src/rt_gpu/kept.rs` | Lists kept in GPU memory while the program holds them (spec 15.7): brought back once when read, items set sent before the next GPU use, the one used longest ago let go when GPU memory is full |
| `src/rt_gpu/kept_table.rs` | The table of kept lists, one for each home: shared by tasks that take turns, a thread's own in an LLVM build (spec 15.7) |
| `src/rt_gpu/run.rs` | `gpu.run` on the GPU (spec 15.7): the kernel run where its lists are, which stay there; the CPU runs it when a list it sets is held elsewhere, or the work is small; `KAVACH_GPU=check` compares; a kernel's atomics (64-bit ones too) and subgroup calls on the CPU, lists of `Int`s sent and brought back each run, and `gpu.features()` (15.8) |
| `src/rt_gpu/groups.rs` | An unsafe kernel's groups on the CPU (spec 15.9): each number a coroutine that gives way at each barrier, the kernel's `inout` lists and the group's memory handed from number to number |
| `src/rt_gpu/written.rs` | `xs[i] = v` and `xs[a:b:step] = ys` on a kept list, in place with only those items sent; a draw's lists kept, and its indices checked once until they change (spec 15.7) |
| `src/rt_run.rs` | `std.process` (spec 14.23): its own entry, by the child's number; waiting lets other tasks run. Also `app.open` (14.30), which starts the system's program |
| `src/rt_window.rs` | `std.window` (spec 14.22): its own entry, so only programs with windows link `winit` |
| `src/rt_input.rs` | `std.input` (spec 14.26): its own entry, so only programs that read gamepads link SDL3 |
| `src/rt_audio.rs` | `std.audio` (spec 14.27): its own entry, so only programs with sound link `cpal` (on Linux, the code that loads ALSA on first use) |
| `src/rt_watch.rs` | `std.fs`'s `Watcher` (spec 14.3): its own entry, so only programs that watch files link `notify` |
| `src/rt_image.rs` | `std.image` (spec 14.29): its own entry, so only programs with images link the decoders |
| `src/rt_font.rs` | `std.font` (spec 14.31): its own entry, so only programs with fonts link the shaper |
| `src/rt_clib.rs` | Libraries loaded while running (spec 10.7): `dlopen` and `dlsym`, or `LoadLibraryW` and `GetProcAddress`; its own entry, so only programs that load libraries link it. `load_for_run` loads a package's C files, built into a shared library, for `kavach run --native` |
| `src/rt_c_threads.rs` | Callbacks on C's own threads (spec 10.7): the threads that run Kavach code mark themselves; the function C calls for a callback checks the mark first and ends the program, naming the callback, on a thread C started itself |
| `src/rt_tracy.rs` | `kv_tracy_start`, which `main` calls in a program built with `--tracy` (decision 0123), so only such a program links Tracy |
| `src/rt_app.rs` | `std.app` (spec 14.30): folders and crash reports, the system's secret store (`kavach_runtime_process::keychain`), and the dialogs in an entry of their own, so only programs with dialogs link `rfd` |
