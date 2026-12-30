# compiler/interp (`kavach-interp`)

A development interpreter ([decision 0014](../../docs/decisions/0014-development-interpreter.md)). It runs a checked program straight from its syntax tree for `kavach run`, `kavach test` (including generated tests) and the conformance tests. Shipped programs will be compiled to native code; the interpreter is the reference they must match.

It follows the spec's run-time rules: integer overflow and division by zero panic (5.6), contracts are checked (7.4), exact `Decimal` math (2.1), values print like literals (1.11), and exit codes are 1 for an error from `main` and 101 for a panic (5.8).

Not supported: C functions and raw memory (`Ptr`, spec 10.7 and 6.4), which run only in native code; a program that reaches them is told to run with `kavach run --native`. Under `kavach test`, the examples and `test` blocks that reach them are set aside and run in native code (spec 11.2).

| File | Job |
|---|---|
| `src/lib.rs` | `run` and `test`, run on a thread with a large stack, or on the engine's own thread in WebAssembly |
| `src/left_out.rs` | What a build without the `system` feature leaves out, for the browser playground (decision 0170): windows, input, sound, file watching, dialogs, GPUs, other programs, sockets and tasks, and without `crypto`, `std.random`'s and `std.crypto`'s generator. Each call fails with the spec's `Unavailable` where there is one, or stops the run saying so |
| `src/interp.rs` | State: the interpreter's fields and each call's frame, the time budget's steps, panics and literals' types |
| `src/tables.rs` | The checker's facts read at almost every step (what a name stands for, types, literals' types, whether anything is noted at an expression), put in fast maps once for each program and each generation running hot |
| `src/fast_map.rs` | Maps keyed by the compiler's own numbers, with a fast hash in place of SipHash: their keys never come from a program's input |
| `src/vars.rs` | A call's variables, each in a slot at its definition's distance from the first, so reading or writing one is an index, not a hash |
| `src/call_frames.rs` | A call of a program's function: its frame, arguments given to parameters, `require` and `ensure` checked (spec 7), `inout` values kept (3.9); C functions and too-deep calls refused |
| `src/contracts.rs` | Contracts while the program runs (spec 7): `require`, `ensure` and record invariants |
| `src/receivers.rs` | A method call's receiver, worked out before its arguments (spec 3.10), and the methods that change it in place |
| `src/places.rs` | The place an assignment stores into: a variable's field, item, slice or tuple element, reached step by step |
| `src/destructure.rs` | Destructuring (spec 1.12): one part of a list, map or record, with its default where it is missing |
| `src/eval.rs` | Expressions |
| `src/compiled/` | Function bodies compiled to closures once, falling back to the tree walk for what isn't compiled yet ([its README](src/compiled/README.md)) |
| `src/names.rs` | Names in expressions: variables, functions, variants, and the totals a `limit` rule reads (spec 8.3) |
| `src/module_consts.rs` | Module constants (spec 1.13): each worked out on first read and kept, all before `main` |
| `src/reflect.rs` | `std.reflect`'s answers (spec 14.32), given as the compiler worked them out, and `reflect.type_of` |
| `src/members.rs` | Inline unions (spec 2.6): values made members with their tag, `s: String` arms, `x is T` (2.15), and JSON decoded into a member |
| `src/method_args.rs` | A built-in method's arguments in its parameters' order: those given by name in place, those left out filled in |
| `src/type_args.rs` | A generic record's or union's type arguments, kept in the value where it is made, so `x is Slot<Int>` and `reflect.type_of` (spec 2.15, 14.32) agree with native code |
| `src/text_views.rs` | Text views and builders (spec 2.18): a view is its text, a builder text changed in place |
| `src/stmts.rs` | Statements, loops, assignment into fields and lists |
| `src/patterns.rs` | Pattern matching and `match`: the names a pattern binds, ended with their block (spec 6.1) |
| `src/leaks.rs` | The report of `Shared` values still alive when a program ends (spec 6.2) |
| `src/drops.rs` | `Drop` (spec 6.1): the identity copies share, and running `drop` at statement boundaries |
| `src/calls.rs` | Calls: functions, closures, methods |
| `src/construct.rs` | Making records and variants: defaults for the type arguments it is made with (spec 2.4, 2.9), and invariants |
| `src/frozen.rs` | `x.freeze(key: k)` and `f.unfreeze(key: k)` (spec 2.20): the sealed value made as the hidden record `Sealed<T, K>`, which prints, compares, hashes and encodes as its value; its key checked, its value given back |
| `src/inout.rs` | `inout` arguments: lent to a call that can't fail, then written back (spec 3.9) |
| `src/ops.rs` | Operators, with overflow checks per integer type |
| `src/big_stack.rs` | Where a program runs: a thread with a big stack, and a thread for each task it spawns (spec 9) |
| `src/bigint.rs` | `BigInt` (spec 2.1, decision 0041): the constants the checker worked out, arithmetic and conversions |
| `src/wide.rs` | Whole numbers of a `bits` type wider than 64 (spec 2.1), worked through `kavach_runtime_core::wide` as native code does |
| `src/conversions.rs` | `T(value)` between built-in types (spec 2.1): a number that doesn't fit panics, or under `try` fails with a `SizeError` |
| `src/decimal_places.rs` | `Decimal<digits: 10, places: 2>` (spec 2.1): each operator's result and each conversion rounded to the places and checked against the digits; JSON numbers that fit it |
| `src/distinct.rs` | Distinct types (spec 2.21): a value is the value it holds, as in native code |
| `src/error_values.rs` | The error a `catch` or a `match` names, without its `context` where it is read as its own type (spec 5.7), and an error made a union's member by `try` |
| `src/enums.rs` | Enums (spec 2.6): `Type.all()`, `Type.parse`, `Type.from`, `v.name()` and `v.value()` |
| `src/slicing.rs` | Indexing and slicing (spec 2.19), with the rules native code shares in `kavach_runtime_core::slices` |
| `src/items.rs` | A list's items, and the most it may hold when made with `List.capacity(n)` (spec 2.2) |
| `src/panic_places.rs` | Where a panic is shown: one from the standard library's code, leaving it for the program's, points at the program's call, and under it come the calls that led there (spec 5.6, decision 0293); the functions a crash report lists (14.30) |
| `src/builtins.rs` | Prelude functions and methods of built-in types |
| `src/range_reads.rs` | What a range answers from its ends, with no list: `contains`, `len`, `last` (spec 2.2) |
| `src/shared_update.rs` | `update` and `update_with` on a `Shared` (spec 6.2): the function runs held, and an `update` inside its own `update` panics |
| `src/shown.rs` | Values as `print` shows them, `Display` too (spec 1.11); `print` and `debug` with several values, `sep:` and `end:` (1.10); a call's line in the audit log (8.6) |
| `src/bytes.rs` | `Bytes` (spec 2.13) |
| `src/net.rs` | `std.net` (spec 14.10): TCP, with the code in `runtime/core` |
| `src/fakes.rs` | The fakes of `Fs` and `Clock` in generated tests (spec 11.5): files in memory, a clock that jumps |
| `src/generics.rs` | The type arguments of a generic function's call, for what needs the type at run time (`json.decode<T>`) |
| `src/sizes.rs` | Numbers in types (spec 2.9) while running: limits from a type, `try List<Int, max: 2>(xs)`'s `SizeError`, number parameters' values |
| `src/fake_net.rs` | The fake network of generated tests (spec 11.5): connections that fail, or reach a fake server answering HTTP with HTTP |
| `src/fake_script.rs` | The capabilities a `test` block fakes, and the window events of `fake(events: [...])` and `fake(frames: [...])` (spec 11.8); the fake windows themselves are `runtime/core`'s |
| `src/files.rs` | Files read as a `for` loop goes: `fs.lines`, `fs.chunks` (spec 14.3), from disk or from a generated test's memory |
| `src/tasks.rs` | Tasks (spec 9): each on its own thread, taking turns through the scheduler in `runtime/core` |
| `src/baton.rs` | How values cross between task threads (spec 9, decision 0146): only the task holding the turn touches a value |
| `src/arena.rs` | `arena { … }` (spec 6.3): it waits for the tasks spawned in it before it ends, as native code does |
| `src/task_errors.rs` | An error nobody reads (spec 9.1): printed when the last holder of its task lets it go |
| `src/task_runs.rs` | What a task's thread does: runs its work when its turn comes, lets go of what it held, and hands over its result |
| `src/task_waits.rs` | Waits in a task: for another task, until a time, for the tasks a call spawned; where a cancelled task stops (spec 9.1, 9.2, 9.6) |
| `src/parallel_map.rs` | `items.parallel_map(f, max: m)` (spec 9.3): a task for each item, the first error in order ends the call |
| `src/on_threads.rs` | `on threads(n) for …` (spec 4.9): each round a task, at most `n` at once, its slot writes and sums applied in round order |
| `src/timeouts.rs` | `x.timeout(d)` (spec 9.6): a wait or a network call for at most `d`; `spawn … within d` |
| `src/processes.rs` | `spawn process f(args)` (spec 9.8): the call run in a child started with the command `kavach run` gives, its lines printed in turn; in the child, running only that call |
| `src/plugin_child.rs` | A plugin's calls in its host program (spec 8.10): its functions called by name with JSON arguments and a budget of steps, the reply as JSON, and its capability calls sent to the game |
| `src/channels.rs` | Channels (spec 9.4): `put` waits while full, `take` while empty |
| `src/value.rs` | Run-time values |
| `src/fields.rs` | A record's or a variant's fields, shared by its copies until one changes (copy-on-write), and let go of without a call for each level of a deep value |
| `src/shapes.rs` | The names a record or a variant is made with, made once for each declaration and shared by every value of it |
| `src/printed.rs` | How run-time values print (spec 1.11) |
| `src/map.rs` | Maps (and sets): insertion order plus a hash index |
| `src/markup.rs` | A tag's content (spec 1.16): the items each `Content` gives, as the checker planned them |
| `src/stack.rs` | How deep calls may go: the stack in use, measured, before a call is a stack overflow (spec 3.8) |
| `src/statics.rs` | Functions of built-in types called on the type's name: `Bytes.of`, `Bytes.of_list`, `Float.from_bits`, `TextBuilder.capacity`, `Set.of`, `capacity` |
| `src/std_lib.rs` | The standard library's `std` modules (spec 14) |
| `src/std_ops.rs` | Standard library functions the catalog gives an op (decision 0168), carried out by op: files, the console, the command line, regular expressions |
| `src/more_methods.rs` | More methods of built-in types: of text, lists, regular expressions and sets (spec 14.2); lists' and rings' by op from the catalog |
| `src/std_agents.rs` | Approval requests answered in code: `agents.waiting` and `answer` (spec 14.16) |
| `src/std_devices.rs` | The clipboard and serial ports (spec 14.17, 14.18) |
| `src/named_numbers.rs` | The methods of numbers by a name found once, and `min`, `max` and `clamp` of `Float`s and integers with no copies made |
| `src/numbers.rs` | Methods of numbers: `abs`, `min`, `max`, `clamp`, `div_floor`, `mod`; by op from the catalog, `near`, `bits`, `round`, `round_even` (spec 14.2) |
| `src/std_time.rs` | `std.time` (spec 14.4): clocks, sleeping, intervals, `time.after` |
| `src/json_decode.rs` | `json.decode<T>`: JSON into typed values, with defaults and exact error paths |
| `src/json_dates.rs` | `std.time`'s `Date`, `Time` and `DateTime` read by `json.decode` from their ISO 8601 text (spec 2.12) |
| `src/json/names.rs` | The names fields have in JSON (spec 2.12, *JSON names*): on each field of a value, and which name decoding reads |
| `src/json/problems.rs` | The problems decoding JSON has found so far, and what it does with fields a type doesn't have (spec 2.12, decision 0306) |
| `src/json.rs` | `Json` and `std.json` (spec 2.12): parsing, writing, encoding, literals, `j["key"]`, printing |
| `src/json_items.rs` | `json.items<T>` (spec 2.12): a stream of the items of a JSON array, cut out of a stream of bytes and decoded one at a time |
| `src/json_encode.rs` | Values as JSON (spec 2.12, decision 0132): `secret` fields hidden by `json.of`, whole values kept for the journal and other processes |
| `src/json_texts.rs` | `json.decode_texts<T>` and `json.encode_texts` (spec 2.12): a record read from, and written as, one text for each field |
| `src/joined.rs` | Chains joined into one loop (spec 6.1): item by item over a list or range, no list between steps; a failure found by running the steps again one at a time; a chain that can't be joined runs step by step |
| `src/grouped_sums.rs` | `xs.group_by(key).map_values(g => g.sum(f))` in one pass, with no groups made, as native code runs it (spec 14.2) |
| `src/cli.rs` | `cli.parse<T>()`: options from a record's fields, and the usage text |
| `src/agents.rs` | Agents (spec 8.2, 8.3): `start`, handlers, capability calls through the guard, dry runs and test fakes |
| `src/own_impls.rs` | Capabilities that are their own implementation (spec 8.2): what `start` holds when none is given, and the answer in place of a body under `kavach test` |
| `src/guard.rs` | An agent's limits and approvals, evaluated per call; the bookkeeping is `runtime/core`'s |
| `src/ai.rs` | `ask<T>` (spec 8.4): through the guard, the model call, the answer checked against `T` |
| `src/ai/count.rs` | `ai.count(prompt)` (spec 8.4): a prompt's input tokens, counted by the model's provider or estimated offline |
| `src/ai_checks.rs` | Each `Model` checked by its provider's `check` while the program is compiled (spec 8.4) |
| `src/literal_checks.rs` | Tagged literals checked while the program is compiled (spec 10.15): each tag's checker runs on its literals' text |
| `src/tagged_templates.rs` | Tagged templates with parameters (spec 10.15, decision 0142): the tag's record, its `params` holding the values |
| `src/journal.rs` | Durable agents (spec 8.5, decision 0025): events and calls written to the journal (`runtime/core`), and events run again after a crash |
| `src/sends.rs` | A send to an agent (spec 8.8): its handler run, and after a restart the same send of a durable agent finding its event again (decision 0314) |
| `src/one_fn.rs` | `--fn` and `--test`: one function run instead of `main`, and the function or `test` block a name names |
| `src/run.rs` | The two ways to run a file: `main` and its tests (`example` and `test`) |
| `src/std_crypto.rs` | `std.crypto` (spec 14.19), from `runtime/net` |
| `src/std_base64.rs` | `std.base64` (spec 14.20), from `runtime/core` |
| `src/std_compress.rs` | `std.compress` (spec 14.21), from `runtime/core` |
| `src/std_writers.rs` | `FileWriter` (spec 14.3), on real files or the fake file system of `kavach test` |
| `src/std_readers.rs` | `FileReader` (spec 14.3), read at any offset, on real files or the fake file system of `kavach test` |
| `src/std_fs.rs` | A file's details, permissions and owner, renaming, and copying and removing a folder (spec 14.3), through `kavach_runtime_core::file_info` and `copy_all` |
| `src/std_log.rs` | `std.log` (spec 14.12): events, spans and seeds run as blocks given to a call (4.8), metrics, to the collector of `[log.otlp]` |
| `src/std_gpu.rs` | `std.gpu`'s drawing (spec 14.24), from `runtime/gpu/src/draw.rs` |
| `src/gpu_choice.rs` | Choosing a GPU (spec 15.6): the start's check of every GPU the code names, and `gpu.on`, `on:` and `on gpu(n)`, whose maps run on the CPU here |
| `src/std_process.rs` | `std.process` (spec 14.23), from `runtime/process`; waiting for a child lets other tasks run |
| `src/std_random.rs` | Random bits for `std.random` (spec 14.15), from a `random.seeded` block, the `Random` fake or the system, and many numbers at once for `tensor.random_int` (14.33) |
| `src/std_window.rs` | `std.window` (spec 14.22), from `runtime/window`, and `std.input`'s gamepads (14.26), from `runtime/input` |
| `src/std_window_access.rs` | A window's accessibility tree (spec 14.22.8), kept and checked by `runtime/window`, or by the fake window under `kavach test` |
| `src/std_audio.rs` | `std.audio` (spec 14.27), from `runtime/audio`: sounds and voices by number |
| `src/std_watch.rs` | `std.fs`'s `Watcher` (spec 14.3), from `runtime/watch`; on the fake file system of `kavach test`, no changes |
| `src/std_image.rs` | `std.image` (spec 14.29), from `runtime/image` |
| `src/std_font.rs` | `std.font` (spec 14.31), from `runtime/font` |
| `src/hot.rs` | `kavach run --hot` (spec 10.5): the program's generations, each call and lambda run in its own, calls finding the newest version of a function, and a reload at a call when only bodies changed, or a restart saying why (the driver's `hot_changes.rs`) |
| `src/reads.rs` | What each `std.fs` call does to its paths for `kavach run --watch` and `--hot` (spec 10.5): a file read, or one left to the program (written, or watched itself), noted in `runtime/core`'s `reads.rs` |
| `src/recorded.rs` | Recording and replaying a run (spec 10.18, decision 0173): the clock, waits, random numbers, environment variables and file reads answered through the run journal (`runtime/core`) |
| `src/std_app.rs` | `std.app` (spec 14.30): folders, crash reports, dialogs, the person's languages and region, and keeping the screen awake; under `kavach test`, fake folders |
| `src/std_math.rs` | `std.math`'s functions of floats (spec 14.5): a `Float32` worked out as a `Float` and rounded once |
| `src/std_matrix.rs` | `matrix.product_id`, behind `std.tensor`'s `@` (spec 14.33), through `kavach_runtime_matrix` as native code does |
| `src/text_methods.rs` | Built-in methods the catalog gives an op (decision 0168), carried out by op: text (spec 14.2, with `runtime/core`'s text methods), a `Char`'s kind checks, dicts, sets, `Shared` and `Weak`, tasks' `wait` and `cancel`, and channels' `put`, `try_put`, `close`, `take` and `try_take` |
| [src/testing/](src/testing/README.md) | Generated tests: values, shrinking, found cases, fix suggestions (spec 11) |
| `src/tests.rs` | Tests of whole programs run by the interpreter: speed traps, and what `kavach test` finds |

Tests live in [tools/cli/tests/conformance.rs](../../tools/cli/tests/conformance.rs), which runs every conformance test, and in `src/tests.rs`.
