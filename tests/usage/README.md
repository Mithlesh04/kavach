# tests/usage/

Every way to use every item of Kavach: keywords, operators, types, methods and standard library functions, one at a time and together. Each case is a small program, written from the [spec](../../docs/spec/README.md), with the result the spec says it must give ([decision 0189](../../docs/decisions/0189-usage-test-corpus.md)).

**Status: run before 1.0.0** (16 December 2026) on Linux, in `kavach run` and `kavach build`. A case marked `Known-bug:` fails until its bug is fixed. Any other case that fails is a bug in the compiler, or in the case: the spec decides which.

| File | Contents |
|---|---|
| [format.md](format.md) | How to write a case, a table or a matrix: folders, categories, dimensions, headers, rules |
| [values.toml](values.toml) | The sample, smallest and largest value of every built-in type, which tables and matrices take their values from |
| [docs/architecture/usage-tests.md](../../docs/architecture/usage-tests.md) | How the tool will read, run, index and export them (planned) |

## Groups

One row per group. Counts are cases written by hand plus table rows; matrices count once each, as the tool decides their combinations. The tool keeps this table (`kavach-usage-corpus index`); don't edit it by hand.

| Group | Covers | Items | Cases |
|---|---|---|---|
| [bigint/](bigint/README.md) | `BigInt` holds a whole number of any size. | 5 | 197 + 1 matrix |
| [bool/](bool/README.md) | `true` or `false`: the `Bool` type (2.1), its literals (1.7), and `and`, `or`, `not`, `==` and its order (1.8). | 0 | 40 + 1 matrix |
| [bytes/](bytes/README.md) | Raw data: the `Bytes` type, its fixed-length form `Bytes<len: n>`, its methods and `+` (2.13), and indexing and slicing (2.19). | 20 | 436 + 2 matrices |
| [channel/](channel/README.md) | `Channel<T>(capacity: n)` gives two ends, a `Sender<T>` and a `Receiver<T>`, that pass values between tasks in order. | 5 | 131 + 5 matrices |
| [char/](char/README.md) | One Unicode character: the `Char` type (2.1), its literals and escapes (1.7), its order (1.8), and the methods that say what kind of… | 6 | 210 + 1 matrix |
| [decimal/](decimal/README.md) | `Decimal` is an exact base-10 number with as many digits as it needs, for money: it has no size limit, and a division that doesn't end… | 7 | 384 + 2 matrices |
| [dict/](dict/README.md) | Dicts, `{K: V}` or `Dict<K, V>`: values found by key, kept in the order their keys were first added (2.2). | 13 | 435 + 14 matrices |
| [distinct/](distinct/README.md) | `type NetId = distinct Int` makes a type that holds a built-in number, `Bool`, `Char` or `String` and is never mixed with it or with… | 1 | 162 |
| [float/](float/README.md) | The float types: `Float`, 64-bit, and `Float32`, 32-bit, rounded to single precision at every step. | 13 | 520 + 2 matrices |
| [frozen/](frozen/README.md) | `Frozen<T>`: a value whose fields and items never change, made with `x.freeze()` and opened with `f.unfreeze()`; `Frozen<T, K>` is… | 2 | 156 |
| [gpu/](gpu/README.md) | Usage tests for running and drawing on the GPU: `gpu fn` and `map` (spec chapter 15) and `std.gpu` (spec 14.24). | 28 | 413 + 1 matrix |
| [habits/](habits/README.md) | What people used to other languages write in Kavach, and Kavach's way. | 10 | 129 |
| [int/](int/README.md) | The whole-number types: `Int` (64 bits, signed), the sized `Int8`, `Int16`, `Int32`, `UInt8`, `UInt16`, `UInt32` and `UInt64`, any width… | 29 | 1706 + 8 matrices |
| [interface/](interface/README.md) | Interfaces people declare (`interface Describe { fn describe(self) -> String }`), the types that implement them, and interface values… | 1 | 43 + 1 matrix |
| [json/](json/README.md) | `Json`, the built-in union for data whose shape is known only while the program runs: its literals, its reading methods, `match` on its… | 12 | 290 |
| [kavach-cli/](kavach-cli/README.md) | Every `kavach` command and option of spec 10.5, a folder per command. | 23 | 356 |
| [kavach-toml/](kavach-toml/README.md) | Every setting of `kavach.toml` and every environment variable a program reads, one folder per section. | 18 | 844 + 9 matrices |
| [list/](list/README.md) | Lists, `[T]` or `List<T>`: items of one type, in order, read by position (2.2). | 50 | 1721 + 51 matrices |
| [matrix/](matrix/README.md) | A matrix is a tensor of two dimensions, `Tensor<T, dims: 2>`, from `std.tensor` (2.17, 14.33). | 0 | 113 + 1 matrix |
| [operators/](operators/README.md) | Usage cases for the operators of spec 1.8, the optional operators of 2.7, `is` of 2.15, and the operators a program's own types get… | 10 | 852 + 28 matrices |
| [optional/](optional/README.md) | Optional types `T?`: a value or `none` (spec 2.7). | 2 | 125 + 1 matrix |
| [ptr/](ptr/README.md) | `Ptr<T>`: the address of `T` values in memory Kavach doesn't manage, as C has it. | 15 | 227 |
| [record/](record/README.md) | Records people declare with `type Name { field: Type … }` (spec 2.4), their methods (2.5), anonymous records (2.14) and the types made… | 10 | 493 + 13 matrices |
| [ring/](ring/README.md) | Rings, `Ring<T, max: n>`: the last `n` items pushed, oldest first. | 10 | 246 + 12 matrices |
| [set/](set/README.md) | Sets, `Set<T>`: each value held once, in the order first added (2.2). | 21 | 548 + 23 matrices |
| [shared/](shared/README.md) | `Shared<T>` is the only shared, changeable state: copies of a `Shared` are one value, and `update` takes its lock, so tasks on any… | 4 | 66 + 3 matrices |
| [std-agents/](std-agents/README.md) | Usage tests for `std.agents` (spec 14.16): the key of a durable call, and approval requests answered in code. | 3 | 12 |
| [std-ai/](std-ai/README.md) | Usage cases for `std.ai`: the models `ask` uses, the `Provider` interface and its `Anthropic` implementation, and what asks take (spec 8.4). | 12 | 142 |
| [std-app/](std-app/README.md) | Usage tests for `std.app` (spec 14.30): a program's own folders, the system's dialogs, keeping the screen awake, opening links, the… | 13 | 147 |
| [std-audio/](std-audio/README.md) | Usage tests for `std.audio` (spec 14.27). | 14 | 182 |
| [std-base64/](std-base64/README.md) | The `std.base64` module (14.20): bytes written as text and read back, in the standard or the URL-safe alphabet. | 2 | 39 |
| [std-cli/](std-cli/README.md) | Usage cases for `std.cli`: the program's arguments, parsing them into types, ending the program and holding its stop (spec 14.6). | 6 | 100 |
| [std-clipboard/](std-clipboard/README.md) | Usage tests for `std.clipboard` (spec 14.17). | 6 | 58 |
| [std-collections/](std-collections/README.md) | Usage cases for `std.collections`: `chunks`, `zip` and `flatten`, written in Kavach. | 3 | 84 |
| [std-compress/](std-compress/README.md) | Usage cases for `std.compress`: gzip, deflate, zstd, brotli and lz4. | 7 | 160 + 3 matrices |
| [std-crypto/](std-crypto/README.md) | Usage cases for `std.crypto`: hashes, message authentication, password hashing, signatures and encryption. | 21 | 307 |
| [std-devices/](std-devices/README.md) | Usage tests for `std.devices` (spec 14.18): serial ports. | 2 | 21 |
| [std-font/](std-font/README.md) | Usage tests for `std.font` (spec 14.31): fonts as values, shaped into glyphs and drawn into atlases. | 7 | 110 |
| [std-fs/](std-fs/README.md) | Usage cases for `std.fs`, files and folders (spec 14.3), with the narrower `Fs` capabilities of 8.1. | 30 | 632 |
| [std-grpc/](std-grpc/README.md) | Usage cases for `std.grpc`, gRPC clients and servers from Kavach types (spec 14.14). | 14 | 223 |
| [std-http/](std-http/README.md) | Usage cases for `std.http`, HTTP clients and servers, and its submodules `std.http.h2`, `std.http.h3` and `std.http.hpack` (spec 14.11). | 61 | 1419 + 1 matrix |
| [std-image/](std-image/README.md) | Usage tests for `std.image` (spec 14.29): pictures as values. | 8 | 135 |
| [std-input/](std-input/README.md) | Usage tests for `std.input` (spec 14.26): gamepads. | 4 | 69 |
| [std-io/](std-io/README.md) | Usage cases for `std.io`: reading lines, hidden input, writing without a line end, and asking whether output is a terminal (spec 14.6). | 5 | 74 |
| [std-json/](std-json/README.md) | The `std.json` module's functions (spec 2.12): reading JSON text, decoding it into typed values, encoding values, and describing types… | 11 | 318 |
| [std-log/](std-log/README.md) | Usage cases for `std.log`: events at four levels, traces and spans, metrics and sampling. | 12 | 206 |
| [std-math/](std-math/README.md) | Usage cases for `std.math`, the math functions and constants (14.5). | 59 | 1625 |
| [std-memo/](std-memo/README.md) | Usage cases for `std.memo`: a function's last result, kept while it is asked about the same props. | 2 | 62 |
| [std-net/](std-net/README.md) | Usage cases for `std.net`: TCP connections, UDP datagrams, TLS and QUIC, socket options, IP addresses and Unix sockets (spec 14.10),… | 28 | 380 + 4 matrices |
| [std-plugin/](std-plugin/README.md) | Usage cases for `std.plugin`: Kavach source a program loads while it runs, in a sandboxed process of its own, granted only the program's… | 1 | 33 |
| [std-process/](std-process/README.md) | Usage cases for `std.process`: other programs run from Kavach, and this program's own costs (spec 14.23). | 8 | 95 |
| [std-random/](std-random/README.md) | Usage cases for `std.random`: numbers from the system, numbers under a seed, and keys. | 13 | 194 + 6 matrices |
| [std-reflect/](std-reflect/README.md) | Usage cases for `std.reflect`: what a type or a module offers, and the type of a value. | 3 | 61 |
| [std-regex/](std-regex/README.md) | The `std.regex` module (14.8): `regex.new` and `regex.advanced`, and the methods of a `Regex`. | 10 | 210 |
| [std-system/](std-system/README.md) | Usage cases for `std.system`: what machine the program runs on, every part of it, its programs, ports and users, and its events (spec… | 32 | 246 |
| [std-table/](std-table/README.md) | Usage cases for `std.table`: tables of records kept as columns, with the methods of a list. | 22 | 275 |
| [std-tasks/](std-tasks/README.md) | Usage cases for `std.tasks`: a thread's priority, asked of the system for `main` or a `spawn thread` block. | 2 | 64 |
| [std-tensor/](std-tensor/README.md) | Usage cases for `std.tensor`, Kavach's one array type. | 74 | 1109 |
| [std-term/](std-term/README.md) | Usage cases for `std.term` (spec 14.13): colors and styles, progress bars and prompts. | 23 | 394 + 1 matrix |
| [std-test/](std-test/README.md) | Usage cases for `std.test` (spec 14.7): the one rule of close floats (`is_close`, `assert_close`, `assert_all_close`, with… | 8 | 141 |
| [std-text/](std-text/README.md) | The `std.text` module (14.9): finding numbers inside text, and the four Unicode normal forms. | 7 | 149 |
| [std-time/](std-time/README.md) | Usage cases for `std.time`: durations, dates, times of day, moments, zones, patterns and the frozen clock of tests. | 31 | 707 |
| [std-uuid/](std-uuid/README.md) | Usage cases for `std.uuid`: 128-bit identifiers, random or ordered by time, read from text and written as text. | 7 | 120 |
| [std-vec/](std-vec/README.md) | Usage cases for `std.vec`: vectors, matrices and quaternions over any number type. | 33 | 389 |
| [std-video/](std-video/README.md) | Usage tests for `std.video` (spec 14.38): pictures drawn into a canvas encoded into packets, sound encoded into AAC packets, and packets… | 3 | 29 |
| [std-window/](std-window/README.md) | Usage tests for `std.window` (spec 14.22): windows, their events, monitors, desktop preferences, pixels, menus, accessibility and… | 38 | 784 |
| [str-view/](str-view/README.md) | `StrView` is part of a string with nothing copied, for parsing: `s.view()` is all of `s`, and a slice of a view is a view (2.18). | 14 | 147 |
| [stream/](stream/README.md) | `Stream<T>`: a source of items that arrive one at a time and are read once. | 19 | 218 + 17 matrices |
| [string/](string/README.md) | Text: the `String` type (2.1), its literals and templates (1.7), how it prints (1.11), its methods (14.2), `bytes()` (2.13), views… | 31 | 861 + 1 matrix |
| [syntax/](syntax/README.md) | Keywords, statements and the other parts of the language that aren't a type or a module: one folder per item, written as format.md says. | 79 | 4311 + 88 matrices |
| [task/](task/README.md) | A `Task<T>` is what `spawn` gives (spec 9.1): `wait()` gives its result as `T ! Error`, and `cancel()` stops it (9.6). | 2 | 68 + 3 matrices |
| [text-builder/](text-builder/README.md) | Text being made, changed in place: the `TextBuilder` type (2.18). | 11 | 179 + 1 matrix |
| [tuple/](tuple/README.md) | Tuples, `(A, B, …)`: a fixed number of items, each with its own type, written `(200, "OK")` and read by position, `pair.0`, or taken… | 0 | 83 + 2 matrices |
| [union/](union/README.md) | Unions people declare: enums, variants with fields, variants that carry a number or text value, and inline unions (`String \| Int`). | 6 | 173 + 3 matrices |
| [unknown/](unknown/README.md) | `Unknown` holds one value of any type, which keeps its type. | 2 | 113 |
| **All** | | | **28501** (8365 hand-written, 20136 table rows) + 309 matrices |

## Not covered yet

`kavach-usage-corpus gaps` lists it: the items with a category missing, and, with `gaps spec`, the spec sections no case cites.

## Spec items with no cases

These sections only plan, measure or explain, and these names only help to build or debug the compiler; they hold no rule a case could check. `kavach-usage-corpus gaps spec` reads this table, and names every other section no case's `Spec:` header cites, and every environment variable, setting and command option no case uses.

| Item | Why it has no cases |
|---|---|
| 8.9 | Generated plans come in Phase 4; the section has no rule yet |
| 11.11 | When each part of testing arrives: a plan |
| 12.3 | Rebuilding only what changed is a speed promise, with no output to check |
| 13.1 | Where tokens go today: a measurement |
| 13.7 | Less to write: why Kavach code is short, with no rule of its own |
| 13.10 | Measuring the token savings: a method, not a rule |
| `KAVACH_CLIF` | prints the compiler's Cranelift code, for debugging the compiler |
| `KAVACH_COMMIT` | read when the compiler itself is built, not by a program |
| `KAVACH_FUSE_LOG` | prints the compiler's loop fusing, for debugging the compiler |
| `KAVACH_FUSE_SKELETON` | prints the compiler's loop fusing, for debugging the compiler |
| `KAVACH_LLVM_IR` | prints the compiler's LLVM code, for debugging the compiler |
| `KAVACH_SROA_LOG` | prints the compiler's record splitting, for debugging the compiler |
| `KAVACH_SROA_ONLY` | limits the compiler's record splitting, for debugging the compiler |
| `KAVACH_UNRECURSE_LOG` | prints the compiler's recursion rewriting, for debugging the compiler |
| `KAVACH_TEST_END_CHILD` | set by the runtime's own Rust tests, not by a program |
| `KAVACH_ISOLATED` | tells the runtime's own tests they run in a throwaway container |
| 13.11 | When each part of the AI tooling arrives: a plan |

## The dataset

Every case here is also a public dataset for training and evaluating AI models that write Kavach. It is exported with each release (`kavach-usage-corpus export`, planned) under the code's license, Apache-2.0 OR MIT. The fields are listed in [usage-tests.md](../../docs/architecture/usage-tests.md#the-dataset-export).

- **What a record is:** one complete program, a one-sentence description (`about`), and what it must do.
- **How it was checked:** each expected result is written from the spec, never copied from a run. At release, the program runs on the interpreter and as native code, and both must give it.
- **Wrong code is marked.** `valid: false` marks a program the compiler must refuse. Its `fix` holds the corrected program and the error's code.
- **Who wrote it:** `source` is `human`, `ai`, or `ai-reviewed` (an AI wrote it and a person checked it against the spec).
- **Held out:** about one case in ten is `eval`, the same cases in every version.
- **Schema:** 1.

## For AI tools

Don't read these folders to find something. Ask the tool, `kavach-usage-corpus` ([usage-tests.md](../../docs/architecture/usage-tests.md#commands-for-people-and-ai)): `gaps`, `show <id>`, `find <item>`, `map`; `failing` and `affected <spec section>` are planned. Otherwise read the group's README, then the item's README, and open only the case you need.
