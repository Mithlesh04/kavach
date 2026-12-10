# Decision Records

One file per important decision: what was decided, why, and what was rejected. Future contributors, and our future selves, can see *why* Kavach is the way it is.

## Index

| # | Decision | Status |
|---|---|---|
| [0001](0001-braces-for-blocks.md) | Braces for blocks, no semicolons | Accepted |
| [0002](0002-static-types-with-inference.md) | Static types with inference | Accepted |
| [0003](0003-memory-model.md) | Automatic memory without GC, with opt-in control | Accepted |
| [0004](0004-compiler-written-in-rust.md) | Write the first compiler in Rust | Accepted |
| [0005](0005-backends-cranelift-llvm-wasm.md) | Cranelift for development, LLVM for release and WASM | Accepted |
| [0006](0006-name-and-file-extension.md) | Name: Kavach; extension: `.kav` | Accepted |
| [0007](0007-errors-as-values.md) | Errors are values; no exceptions | Accepted |
| [0008](0008-capabilities-in-signatures.md) | Capabilities are part of function signatures | Accepted |
| [0009](0009-size-limits-and-enforced-architecture.md) | 500-line file limit and enforced architecture | Accepted |
| [0010](0010-tests-from-contracts.md) | Tests are generated from types and contracts | Accepted |
| [0011](0011-license-apache-or-mit.md) | License: Apache-2.0 OR MIT | Accepted |
| [0012](0012-return-types-are-written.md) | Return types are always written | Accepted |
| [0013](0013-core-language-decisions.md) | Core language decisions for Phase 1 | Accepted (labeled `break`: replaced by 0054) |
| [0014](0014-development-interpreter.md) | A development interpreter before the native backend | Accepted |
| [0015](0015-token-efficient-ai-tooling.md) | Token efficiency for AI is a design goal | Accepted |
| [0016](0016-native-runtime-and-executables.md) | A native runtime library, linked into executables | Accepted |
| [0017](0017-native-platform-and-speed-targets.md) | A native platform, and speed targets we can prove | Accepted (amended by [0191](0191-ui-frameworks-as-packages.md)) |
| [0018](0018-llvm-backend-through-llvm-tools.md) | The LLVM backend writes LLVM IR text and uses rustup's LLVM tools | Accepted |
| [0019](0019-json-values.md) | A built-in `Json` union for dynamic values | Accepted |
| [0020](0020-tasks-take-turns.md) | Tasks take turns, in a defined order, before they use all cores | Accepted |
| [0021](0021-tls-through-rustls.md) | TLS through rustls, with root certificates built in | Accepted |
| [0022](0022-http2-and-http3.md) | HTTP/2 written in Kavach; HTTP/3 over quinn-proto | Accepted |
| [0023](0023-logging-needs-no-capability.md) | Logging needs no capability | Accepted |
| [0024](0024-pay-only-for-what-you-use.md) | Pay only for what you use: modules, functions and runtime features | Accepted |
| [0025](0025-agents-resume-by-replaying-a-journal.md) | Agents resume after a crash by replaying a journal | Accepted |
| [0026](0026-a-library-for-other-languages.md) | A library for other languages through the C ABI | Accepted |
| [0027](0027-grpc-as-a-module.md) | gRPC as a Kavach module, driven by a type's JSON Schema | Accepted |
| [0028](0028-anonymous-records.md) | Anonymous records: Python's speed of writing, fully typed | Accepted |
| [0029](0029-interface-values.md) | Interface values: runtime polymorphism without inheritance | Accepted |
| [0030](0030-byte-packed-lists.md) | Byte-packed lists: one byte per byte | Accepted |
| [0031](0031-loops-on-all-cores.md) | Math loops on all cores, with the plain loop's exact results | Replaced by [0126](0126-loops-on-one-core-unless-on-cores.md) |
| [0032](0032-json-on-a-tape.md) | JSON on a tape: one buffer per document | Accepted |
| [0033](0033-docs-site-in-the-repo.md) | The docs site lives in this repository | Accepted; point 1 replaced by [0047](0047-docs-one-idea-per-page.md) |
| [0034](0034-const-and-let.md) | `const` for values that never change, `let` for variables (no `var`) | Accepted |
| [0035](0035-library-calls-overlap.md) | Library calls compute at the same time, and take turns for effects | Accepted |
| [0036](0036-hidden-input-through-rpassword.md) | Passwords are read unseen through `rpassword` | Accepted |
| [0037](0037-destructuring-as-javascript-does.md) | Destructuring as JavaScript does, with Kavach's types | Accepted |
| [0038](0038-inout-parameters.md) | `inout` parameters: a function changes its caller's variable, safely | Accepted |
| [0039](0039-equality-is-deep-and-fast.md) | Equality compares contents, ignores map order, and skips shared parts | Accepted |
| [0040](0040-chained-comparisons.md) | Comparisons chain, as in Python | Accepted |
| [0041](0041-bigint-is-built-in.md) | `BigInt` is a built-in number type, and big constants infer it | Accepted |
| [0042](0042-decimal-has-no-size-limit.md) | `Decimal` has no size limit | Accepted |
| [0043](0043-constants-are-exact.md) | Constants are worked out exactly, then rounded once | Accepted |
| [0044](0044-gpu-through-wgpu.md) | GPU code: `gpu fn`, run by `map`, through `wgpu` | Accepted |
| [0045](0045-packed-lists-of-small-numbers.md) | Packed lists of 16- and 32-bit numbers | Accepted |
| [0046](0046-io-event-loop-through-mio.md) | The I/O event loop, through `mio` | Accepted |
| [0047](0047-docs-one-idea-per-page.md) | The docs teach one idea per page: parts → pages → sub-pages | Accepted |
| [0048](0048-tasks-as-coroutines-per-core.md) | Tasks as coroutines, then coroutines on every core | Accepted |
| [0049](0049-tasks-on-all-cores-keep-the-programs-order.md) | Tasks on all cores keep the order the program gives | Accepted |
| [0050](0050-match-on-an-error-names-its-type.md) | A `match` on an `Error` names the error's type | Accepted |
| [0051](0051-number-and-text-defaults-keep-their-speed.md) | Number and text defaults keep their speed | Accepted |
| [0052](0052-shared-update-holds-its-lock-and-never-waits.md) | `Shared.update` holds its lock, and never waits | Accepted; amended by [0153](0153-crossed-updates-panic.md) |
| [0053](0053-terminal-questions-are-prompt.md) | Terminal questions are `prompt`, not `ask` | Accepted |
| [0054](0054-loops-can-have-labels.md) | Loops can have labels | Accepted |
| [0055](0055-gpu-results-stay-until-read.md) | GPU results stay on the GPU until the CPU reads them | Accepted; the cap of 4 lists replaced by [0172](0172-lists-kept-on-the-gpu.md) |
| [0056](0056-the-model-is-chosen-in-code.md) | The AI model is chosen in the code | Accepted |
| [0057](0057-ask-puts-the-type-in-the-prompt.md) | `ask` puts the type in the prompt, and checks the answer | Accepted |
| [0058](0058-dates-in-std-time.md) | Dates in `std.time`, and reading the clock needs no capability | Accepted |
| [0059](0059-model-settings-follow-the-providers.md) | A `Model`'s settings follow the providers | Accepted |
| [0060](0060-agent-settings-are-chosen-in-code.md) | An agent's settings are chosen in code | Accepted |
| [0061](0061-gpu-maps-dont-wait.md) | A GPU `map` whose list stays on the GPU doesn't wait for it | Accepted |
| [0062](0062-crashes-restarts-and-clocks.md) | What crashes, restarts and clock changes do | Accepted |
| [0063](0063-stop-signals-through-libc-and-windows-sys.md) | Ctrl+C and `SIGTERM` through `libc` and `windows-sys` | Accepted |
| [0064](0064-time-zones-through-jiff.md) | Time zones through `jiff`, with the operating system's rules | Accepted; amended by [0150](0150-zone-data-built-in-on-linux.md) and [0196](0196-reading-the-machines-zone.md) |
| [0065](0065-a-panic-stops-only-its-task.md) | A panic stops only its task: how native code gets there | Accepted; amended by [0160](0160-a-panic-frees-what-its-task-held.md) |
| [0066](0066-clipboard-through-arboard.md) | The clipboard through `arboard` | Accepted |
| [0067](0067-streaming-data-through-the-gpu.md) | Streaming data through the GPU | Accepted |
| [0068](0068-serial-ports-through-serial2.md) | Serial ports through `serial2` | Accepted |
| [0069](0069-each-task-chooses-how-it-runs.md) | Each task chooses how it runs, where it is spawned (`spawn`, `spawn thread`, `spawn cores`) | Accepted |
| [0070](0070-variants-are-written-with-their-type.md) | Variants are written with their type: `Status.Pending`, in `match` cases too | Accepted |
| [0071](0071-json-numbers-keep-their-digits.md) | JSON numbers keep their digits (`Json.Number(digits)`); `json.parse(text, comments: true)` for JSONC | Accepted |
| [0072](0072-approvals-that-wait-across-restarts.md) | Approvals that wait across restarts: a journaled wait with a deadline, answered by command or in code | Accepted |
| [0073](0073-durable-agents-across-restarts.md) | Durable agents: an event that never finishes is set aside, one program per agent, an audit log that must be written | Accepted |
| [0074](0074-gimli-for-unwind-tables.md) | `gimli` writes the unwind tables of `kavach build` (decision 0065, step 1) | Accepted |
| [0075](0075-cancelling-tasks.md) | Cancelling tasks: `task.cancel()` for every kind, checks so stuck loops stop, `spawn process` for code Kavach can't check, errors nobody reads are printed | Accepted |
| [0076](0076-every-send-to-an-agent-can-fail.md) | Every send to an agent can fail: a handler's panic is audit-logged and the send fails with `panicked: …` | Accepted |
| [0077](0077-kernels-whose-loops-end.md) | Kernels whose loops always end skip wgpu's loop counter: one `unsafe` call in `runtime/gpu` | Accepted |
| [0078](0078-browser-playground.md) | The docs site's playground runs the checker in the browser, as a WASI build of `tools/playground` | Accepted |
| [0079](0079-listen-queue-through-socket2.md) | Listeners ask for the system's longest queue of waiting connections, through `socket2` | Accepted |
| [0080](0080-installing-kavach.md) | An install holds `kavach`, the runtime library and LLVM's tools; the linker is checked, not bundled; archives and install scripts come first | Accepted |
| [0081](0081-packed-executables.md) | `kavach build --compress` packs a program (deflate, or xz with `=max`) behind a small C starter, carried inside `kavach`, that unpacks it once into a cache folder | Accepted |
| [0082](0082-the-json-tape-as-built.md) | A parsed JSON document is one list of words; `Json` arrays and objects point into it and make their list or map only when matched; reads in native code go straight to the tape | Accepted |
| [0083](0083-dependencies-by-path-and-git.md) | Dependencies by `path` and `git` with `kavach.lock`, before a registry; a dependency's modules are named after it, and `unsafe` is allowed per dependency | Accepted |
| [0084](0084-environment-variables-and-granted-capabilities.md) | Capabilities granted per dependency (`can`); `env` values are secrets; `.env` files read by `kavach run`, `kavach test` and built programs, never compiled in | Accepted |
| [0085](0085-function-types-with-errors-and-uses.md) | Function types say their errors and `uses`; a lambda's `try` is its own; built-in methods pass a function's error on; `json.describe(f)` | Accepted |
| [0086](0086-decoding-reports-every-problem.md) | Decoding lists every problem in one `Invalid` error; decoded values are checked against their invariants, a broken one being a problem | Accepted |
| [0087](0087-http-headers-and-server-limits.md) | HTTP headers as a list of `Header`s with `header(name)` and `headers_named(name)`; `http.serve` takes one `limits: ServeLimits` record with safe defaults | Accepted |
| [0088](0088-finishing-before-a-stop.md) | `cli.on_stop(grace)` holds a program's stop so it can finish its work; `http.serve` drains by itself on a stop signal | Accepted |
| [0089](0089-streamed-http-bodies.md) | HTTP request bodies whole up to `buffered_body`, larger ones read with `r.read_body()`; responses can stream a reader, `http.file(path)` | Accepted |
| [0090](0090-forms-read-part-by-part.md) | `http.form(r)` reads a `multipart/form-data` body part by part, each part's data as it comes; `Bytes.index_of` | Accepted |
| [0091](0091-workspaces.md) | `[workspace] members` in the root `kavach.toml`: one lock and one `kavach_modules/` for every member, commands at the root run on each; `dir` for a package in a folder of a repository | Accepted |
| [0092](0092-websockets-and-server-sent-events.md) | A handler returns `http.websocket(r, session)` or `http.events(r, feed)`, a response that takes over the connection; `ring` named directly for the handshake's SHA-1 | Accepted |
| [0093](0093-std-crypto.md) | `std.crypto` from `ring` (already used for TLS) and `argon2` for passwords; no capability | Accepted |
| [0094](0094-secret-results.md) | A function that returns a secret writes `-> secret T`; returning one without it is a compile error | Accepted |
| [0095](0095-shared-update-gives-a-result.md) | `Shared.update` gives the new value; `update_with` gives its function's result beside it | Accepted |
| [0096](0096-unknown-fields-are-refused.md) | Decoding refuses fields the type doesn't have; `unknown: JsonUnknown.Ignore` skips them, as `std.http`'s client does | Accepted |
| [0097](0097-take-gives-taken.md) | `receive.take()` gives `Taken<T> = Item(value: T) \| Closed`, so a sent `none` isn't a closed channel | Accepted |
| [0098](0098-kavach-written-modules-in-their-own-repositories.md) | Modules written in Kavach (`std.http`, `std.grpc`, `std.term`'s prompts) move to repositories of their own; what is native stays | Accepted |
| [0099](0099-client-certificate-names.md) | A client certificate's names with mutual TLS (`conn.client_cert()`, `r.client_cert`), read with `x509-cert` | Accepted |
| [0100](0100-tagged-literals.md) | Tagged literals (`sql"…"`), declared by a package with a pure checker the compiler runs | Accepted |
| [0101](0101-re-exports.md) | Re-exports with `pub use`: a module shows names declared in another, the same declarations | Accepted |
| [0102](0102-unicode-normalization.md) | Unicode normal forms in `std.text` (`text.nfc`, `nfd`, `nfkc`, `nfkd`), from `unicode-normalization` | Accepted |
| [0103](0103-std-compress.md) | `std.compress`: gzip, deflate, zstd, brotli and lz4 through one `encode`/`decode` pair with a `Format` value; decoding stops at `most` (64 MB) | Accepted |
| [0104](0104-windows-through-winit.md) | `std.window`: windows through `winit`; `Window` and `Input` capabilities; events read with `events()` or `poll()`, and a callback form | Accepted |
| [0105](0105-std-process.md) | `std.process`: other programs run with no shell, as trees that end together; `Process` and `Process("name")`; our own system calls in `runtime/process`, allowed `unsafe` | Accepted |
| [0106](0106-drawing-on-the-gpu.md) | Drawing on the GPU: shaders as `gpu vertex fn` and `gpu fragment fn`, a thin `std.gpu`, GPU lists drawn with no copy, pipelines built ahead | Accepted; extended by [0172](0172-lists-kept-on-the-gpu.md) |
| [0107](0107-traces-and-metrics.md) | Traces and metrics in `std.log`: `log.span(name) { … }` blocks, the trace kept per task, `http` joining traces by `traceparent`, `log.count`/`gauge`/`histogram`; blocks given to a call, also for `random.seeded` | Accepted |
| [0108](0108-no-user-defined-decorators.md) | No user-defined decorators: what they do elsewhere is said in the signature (contracts, `uses`, `example`) or in plain code; a recurring need becomes a checked clause | Accepted |
| [0109](0109-operators-through-interfaces.md) | Operators for a program's own types through built-in interfaces (`Add` … `Neg`, `Comparable`); the other operand the same type or one other per operator; operator methods pure | Accepted (one other operand per operator: replaced by [0136](0136-tensor-the-one-array-type.md)) |
| [0110](0110-std-system.md) | `std.system`: the machine's system, cores, memory, processor and GPUs; the basics free, the rest behind a new `System` capability; system calls in `runtime/process`, no new dependency | Accepted |
| [0111](0111-matrices.md) | Matrices: `Matrix<T>` written in Kavach over a flat list, `a @ b` through a new `MatMul` operator interface, the same bits by default, `fast: true` through the `gemm` crate | Accepted (`Matrix<T>`: replaced by [0136](0136-tensor-the-one-array-type.md)) |
| [0112](0112-every-detail-of-the-machine.md) | Every detail of the machine in `std.system`, then events, then controls; typed records plus one device list; `System`, and `System.critical.read` and `.write`, which `System` doesn't cover | Accepted |
| [0113](0113-gamepads-through-gilrs.md) | Gamepads through `gilrs`, in the standard layout, both as window events and as `input.pads()` state, behind `Input`; `libudev` linked only into Linux programs that read pads | Replaced by [0124](0124-gamepads-through-sdl3.md) |
| [0114](0114-sound-through-cpal.md) | Sound through `cpal`: a runtime mixer first (`audio.play` giving a `Voice`), a checked Kavach callback later; `Audio` to play, `Microphone` to record; WAV and Ogg Vorbis (`lewton`) in std; `libasound` linked only into Linux programs with sound | Accepted; amended by [0151](0151-alsa-loaded-on-first-use.md) and [0193](0193-sound-files-through-symphonia.md) |
| [0115](0115-generic-math-and-std-vec.md) | Generic math through two built-in bounds, `T: Number` and `T: Floating`, compiled once per type; the number types meet the operator interfaces; vectors in `std.vec`, written in Kavach, as WGSL's own types on the GPU | Accepted |
| [0116](0116-watching-files-through-notify.md) | Watching files and folders through `notify`: `fs.watch(path)` gives a `Watcher` read by `next()` or `poll()`, behind `Fs.read` | Accepted |
| [0117](0117-images-png-and-jpeg.md) | Images in `std.image`: PNG and JPEG decoded to RGBA pixels through `png` and `jpeg-decoder`, PNG written, no capability | Accepted; amended by [0192](0192-gif-and-webp-images.md) |
| [0118](0118-app-folders-crash-reports-and-dialogs.md) | `std.app`: per-user data, config and cache folders by Kavach's own code, crash reports on panic, and dialogs through `rfd` | Accepted |
| [0119](0119-bounds-on-one-method.md) | Bounds on one method: `where T: Floating` on a method of a generic type; `std.vec`'s vectors over `T: Number` | Accepted |
| [0120](0120-windows-icon-and-manifest.md) | An icon and a manifest for Windows executables: a `.res` file Kavach writes itself, the icon from `[build] icon` | Accepted |
| [0121](0121-fonts-through-rustybuzz.md) | Fonts in `std.font`: loaded by `ttf-parser`, shaped by `rustybuzz`, glyphs drawn into an SDF atlas by Kavach's own code | Accepted |
| [0122](0122-floats-give-the-same-bits-everywhere.md) | Floats give the same bits everywhere: no fused multiply-adds, and `std.math`'s functions from the pure-Rust `libm` crate on every system | Accepted |
| [0123](0123-tracy-for-live-profiling.md) | Tracy for live profiling through `tracy-client`, linked only with `--tracy`; the GPU's own time from timestamp queries in the Chrome trace | Accepted |
| [0124](0124-gamepads-through-sdl3.md) | Gamepads and their gyroscopes through SDL3, built from source and linked in; building Kavach needs CMake, and says how to install it | Accepted |
| [0125](0125-kavach-for-ai-work.md) | Kavach for AI work: checked first, fast where it counts | Accepted |
| [0126](0126-loops-on-one-core-unless-on-cores.md) | Loops on one core unless `on cores` says otherwise | Accepted |
| [0127](0127-pub-out-for-what-a-package-offers.md) | `pub(out)` for what a package offers to other packages | Accepted |
| [0128](0128-arenas-as-regions.md) | Arenas as regions: made fast, freed at once | Accepted |
| [0129](0129-maps-written-with-braces.md) | Maps written with braces | Accepted |
| [0130](0130-map-renamed-dict.md) | `Map` renamed `Dict` | Accepted |
| [0131](0131-plain-strings-and-backtick-templates.md) | Plain strings in quotes, templates in backticks | Accepted |
| [0132](0132-json-for-every-value.md) | JSON for every value and key | Accepted |
| [0133](0133-license-headers.md) | A short license header in every source file | Accepted |
| [0134](0134-slicing-and-indexing.md) | Slicing with `xs[a:b:step]`, `#k` from the end, and indexing through interfaces | Accepted |
| [0135](0135-tables-and-grouping.md) | Tables and grouping, for researchers | Accepted |
| [0136](0136-tensor-the-one-array-type.md) | `Tensor` is the one array type, like NumPy's `ndarray`; `Matrix` goes (a 2-D tensor, `Tensor<T, dims: 2>`, does its job); NumPy's methods in six steps, the same bits on CPU and GPU | Accepted |
| [0137](0137-numbers-in-types.md) | Numbers in types: types positional, numbers named (`List<Int, max: 2>`, `Int<bits: 24>`, `Tensor<Float, dims: 2>`) | Accepted |
| [0138](0138-spawn-arguments-first.md) | A spawned call's arguments are worked out at the spawn, as Go's `go f(x)` | Accepted |
| [0139](0139-choosing-gpus.md) | Several GPUs: the system chooses, and code can say where | Accepted |
| [0140](0140-ai-providers.md) | AI providers other than Anthropic: a provider is a Kavach interface that translates, the runtime sends; errors a program can tell apart; prices that say how far to trust them | Accepted |
| [0141](0141-freeze.md) | Frozen values: `x.freeze()` gives a `Frozen<T>` that never changes, deep by default, sealed with a key; it goes where a `T` is written only to a function that only reads it | Accepted |
| [0142](0142-tagged-template-parameters.md) | Parameters in a tagged template: `` sql`…{x}…` `` writes each `{…}` as the tag's `param` function says (`$1`, `?`), and holds the values in the record's `params: [P]` | Accepted |
| [0143](0143-text-over-lines-in-backticks.md) | Text over lines only in backticks: `"""…"""` and `sql"""…"""` are compile errors that show the template form | Accepted |
| [0144](0144-one-map-across-gpus.md) | One big `map` across several GPUs: parts sized to each device's speed, run at once, results in order; only when nothing chooses the device and the size pays | Accepted |
| [0145](0145-volatile-pointer-access.md) | Volatile reads and writes through `Ptr` (`read_volatile`, `write_volatile`, `Ptr.at`), Cranelift's atomics standing in for volatile; `kavach svd` makes register blocks from SVD files | Accepted |
| [0146](0146-interpreter-task-hand-off.md) | One `unsafe` hand-off between the interpreter's task threads, bounded to four kinds in `compiler/interp/src/baton.rs`, every task value let go of before its turn passes | Accepted |
| [0147](0147-interfaces-declare-uses.md) | Interface methods declare their `uses`; an implementation may use only that, and calls through the interface or a generic bound need it | Accepted |
| [0148](0148-default-capabilities.md) | `[capabilities] default` in kavach.toml: what every function may use without writing `uses`, `["Console"]` when left out, removable; agents get none | Accepted |
| [0149](0149-is-checks-a-type.md) | `x is T` checks a value's type and narrows it inside the `if`; replaces 0029's "no cast back" for interface values | Accepted |
| [0150](0150-zone-data-built-in-on-linux.md) | Linux builds the zone database in too, used only when the system has none; UTC needs no database (amends 0064) | Accepted |
| [0151](0151-alsa-loaded-on-first-use.md) | On Linux, `runtime/audio` opens `libasound` through `libloading` the first time a program plays or records sound, so `kavach` starts without ALSA; `unsafe` allowed there for those calls (amends 0114) | Accepted |
| [0152](0152-embedded-files.md) | `embed`, `embed_text` and `embed_dir` are prelude functions that read a file of the package when the program is compiled, by a path from the package's root that stays inside it; no `Fs` needed | Accepted |
| [0153](0153-crossed-updates-panic.md) | When `update`s inside `update`s would wait for each other in a circle, the task whose wait would close it panics and the other goes on; the panic depends on timing (amends 0052) | Accepted |
| [0154](0154-c-for-system-apis.md) | C for system APIs: a `Ptr<UInt16>` parameter takes a `String` as UTF-16; `Ptr<fn(…)>` with `.call`; a `Shared<T>` is C's `user_data`; `const name: Ptr<T>` is a C variable's address; `union Name { … }` in `extern c` is C's union; callbacks take records by value; Arm64's rules for records | Accepted (chosen while a maintainer was away, 2026-11-30; for review) |
| [0155](0155-desktop-preferences.md) | Desktop preferences: `window.preferences()` gives the theme, accent colour, high contrast, reduced motion and text scale, behind `Window`; one `PreferencesChanged` event, noticed at a theme change or focus; read-only system calls in `runtime/process`; fixed or generated under `kavach test` | Accepted (chosen while a maintainer was away, 2026-11-30; for review); amended by [0198](0198-dbus-on-linux.md) |
| [0156](0156-app-bundles-and-version-information.md) | App bundles and version information: every Windows executable carries a version resource; `kavach build --bundle` writes a Linux `.desktop` file and icon, or a macOS `.app` folder, for the system it is built on; new `[package] description` and `[build]` `display_name`, `company`, `copyright`, `categories`, `identifier` | Accepted (chosen while a maintainer was away, 2026-12-01; for review) |
| [0157](0157-drawing-without-a-usable-gpu.md) | Drawing without a usable GPU: drawing falls back to a software GPU by itself (`map`s don't); `software` and `low-power` as `KAVACH_GPU` and `[run] gpu` values, low power a setting of the program; `gpu.screen(win, present:)` with `Vsync`, `Mailbox` and `Immediate`, falling back with no error; a pixel buffer shown with no GPU through `softbuffer` (`win.present`, amended) | Accepted (chosen while a maintainer was away, 2026-12-01; for review); amended 2026-12-01 |
| [0158](0158-watching-the-files-a-program-reads.md) | Watching the files a program reads: `kavach run --watch` and `--hot` also watch each file inside the project the program read with `std.fs` while it ran, except files it writes and folders it watches itself; `--hot` runs again when one changes; every message says why, with paths from the project's root | Accepted (chosen while a maintainer was away, 2026-12-01; for review) |
| [0159](0159-iocp-reads-and-writes-on-windows.md) | Completion-based socket I/O on Windows: a completion port of our own per worker replaces `mio` there; overlapped reads, writes, accepts and datagrams into buffers the runtime owns until each completion; `unsafe` allowed in `runtime/net/src/net/iocp/` only; Linux and macOS keep epoll and kqueue | Accepted (a maintainer's choice, 2026-12-01) |
| [0160](0160-a-panic-frees-what-its-task-held.md) | A panic frees what its task held: LLVM builds release each function's heap locals on the way out (`invoke` with one cleanup block), and the interpreter runs the `drop`s it used to throw away; they run at the task's catch, innermost first, and a `drop` that panics then ends the program (101); Cranelift's code still frees nothing (amends 0065) | Accepted (a maintainer's choice, 2026-12-02) |
| [0161](0161-hooks-marked-and-checked.md) | Hooks: `hook fn` marks a function whose calls the compiler numbers; `site_id()` gives the call's id inside it (combined with the calling hook's id); a call under `if`, `match`, a loop, a lambda or `spawn`, or as a function value, is a compile error | Accepted (a maintainer's choice, 2026-12-02) |
| [0162](0162-provided-values.md) | Provided values: `provide Name = value { … }` gives a value of a program's own type to everything its block runs; `Name.current()` gives `Name?`, `none` when nothing provides one; an inner block hides an outer one; the value ends with its block however it ends; tasks keep what was provided where they were spawned | Accepted (a maintainer's choice, 2026-12-02) |
| [0163](0163-tagged-literals-give-values.md) | A tagged literal's checker may be `fn(text: String) -> T ! [LiteralProblem]`: it runs once when the program is compiled and its value goes into the program as a constant (numbers, `Bool`, `Char`, `String`, lists, records and unions of them); such a tag takes no `param` | Accepted (a maintainer's choice, 2026-12-02) |
| [0164](0164-split-kir-and-linking.md) | `kavach-kir` keeps only the IR, `RtOp`, `Shape`, layouts and the C ABI, and depends on no other Kavach crate; lowering (`kavach-lower`), the passes (`kavach-passes`), linking (`kavach-link`, out of the Cranelift backend) and the stage timer (`kavach-times`, out of the driver) are crates of their own, so the runtime and the backends no longer depend on the front end | Accepted (compiler architecture is a maintainer's priority, 2026-12-02) |
| [0165](0165-message-codes-carried-by-the-message.md) | Each compiler message is made with its stable code (spec 13.6), a `Code` enum set where the message is made, instead of the driver finding the code by matching words in the text | Accepted |
| [0166](0166-the-driver-owns-the-pipeline.md) | One API owns the whole pipeline: `kavach-pipeline`, above the driver, the interpreter, lowering and the backends, reads the settings, checks (with the literal checks), lowers and chooses the backend; the CLI, the language server, the AI tools and the test harnesses call it instead of putting the steps together | Accepted |
| [0167](0167-socket-options.md) | Socket options: `TCP_NODELAY` on for every TCP connection (`conn.set_no_delay(false)` turns it off), `net.listen(address, reuse_port: true)` (refused on Windows), `sock.join_multicast(group)` and `leave_multicast`; methods and a listen argument, no options record | Accepted |
| [0168](0168-one-built-in-catalog.md) | One built-in catalog: the op lists (`rt_op/ops/*.ops`) also name, under each op, the built-in methods it carries out with their signatures; `build.rs` makes `kavach_kir::catalog`, from which the checker types them and lowering and the interpreter find their op | Accepted |
| [0169](0169-sealed-values-as-a-record.md) | A sealed value is held while running as a hidden built-in record `Sealed<T, K>`, not the pair `(value, key)`; `print`, text, `==`, ordering, hashing and JSON use only the value, everywhere, in both engines (amends 0141) | Accepted (a maintainer's choice, 2026-12-04) |
| [0170](0170-editable-playground.md) | The playground runs programs: the interpreter as WebAssembly in a Web Worker, no server; files in memory, network and devices refused, no `spawn`, a time, memory and output limit (replaces 0078's milestone 2) | Accepted |
| [0171](0171-data-labels.md) | Data labels: `label Confidential may Fs("./designs"), Process` names a kind of data and the capabilities it may reach; `labeled L` marks fields, parameters and results and follows 8.7's secret rules; `reveal(v, L)` lets it out, listed by `kavach audit`; options B (a label on a distinct type) and C (`deny` capabilities for a whole program) compared | Accepted |
| [0172](0172-lists-kept-on-the-gpu.md) | Lists kept on the GPU, extending 0106: a list stays in GPU memory while the program holds it, with no type or call; `xs[a:b] = ys` sends only those items; `gpu kernel fn` run by `gpu.run(f, n, …)` writes `inout` lists, in the program's order; `gpu.atomic_add`, `atomic_min`, `atomic_max` and `compare_exchange` on `Int32` and `UInt32` items; no raw buffers | Accepted |
| [0173](0173-record-and-replay.md) | Record and replay a run: `kavach run --record` writes each answer from outside (clock, random numbers, environment, file reads) as the agent journal's call lines (0025), `--replay` gives them back in order and stops where the run differs; network, processes and AI answers next | Accepted |
| [0174](0174-gpu-pipeline-cache-on-disk.md) | The GPU driver's pipeline cache saved on disk: in the program's cache folder (14.30), read when the GPU opens and written at the end, Vulkan only, given to `wgpu`'s `unsafe` `create_pipeline_cache` only after Kavach's own checksum | Proposed |
| [0175](0175-tracy-fibers.md) | Tracy's fibers: native tasks that are coroutines show as one row each, through two `unsafe` calls in `runtime/tracy` (`___tracy_fiber_enter` and `___tracy_fiber_leave`, around each coroutine's `resume`), with `'static` names; programs built without `--tracy` hold none of it | Accepted (a maintainer's choice, 2026-12-05) |
| [0176](0176-clipboard-images.md) | Pictures on the clipboard: `arboard`'s `image-data` feature turned on (it brings the `image` crate 0.25 with only the formats each system's clipboard uses), `clipboard.read_image() -> Image?` and `write_image(img)` as `std.image`'s RGBA `Image`; amends 0066 | Accepted (a maintainer's choice, 2026-12-05) |
| [0177](0177-streams.md) | Joined chains, then one `Stream<T>` type: a chain of list methods over a list or range runs as one loop with no list between steps, in every engine, where nothing can tell (quiet steps always; a loud one only with no other step that is loud, fails or panics); `Stream<T>` for file lines and chunks, HTTP bodies, `json.items<T>`, channels, with the list's reading methods, item by item; a list is accepted as a stream, a stream as a list is an error naming `.to_list()`, and a stream is read once | Accepted (a maintainer's choice, 2026-12-06) |
| [0178](0178-run-entry-unsafe.md) | `run_entry` is an `unsafe fn`; its call in the Cranelift JIT is that crate's one `unsafe` block, allowed on that statement only | Accepted (a maintainer's choice, 2026-12-06) |
| [0179](0179-the-unknown-type.md) | The `Unknown` type, as TypeScript's `unknown` and not its `any`: any value goes in with its whole type, nothing comes out until `is` or `match` checks it; `==`, printing, `reflect.type_of`, keys and `json.of` work without a check; checks are exact; never inferred; secrets stay secret; decoding into it is an error naming `Json` | Accepted (a maintainer's choice, 2026-12-06) |
| [0180](0180-system-certificate-roots.md) | TLS can trust the system's certificate store, opt-in: `roots: "system"` on `connect_tls`, `start_tls` and `connect_quic` uses it instead of the built-in roots, read once through `rustls-native-certs`; `SSL_CERT_FILE` and `SSL_CERT_DIR` stand in for it; a store that can't be used fails with a `roots:` reason | Accepted (a maintainer's choice, 2026-12-06) |
| [0181](0181-keyed-random-numbers.md) | Keyed random numbers, as JAX's: Threefry-2x32-20 (only add, rotate and xor, as WGSL has), `random.key(seed)`, `key.split(n)` and `key.fold(i)` from counters draws never use, pure with no `uses Random`; exact `Float32` and `Float` uniforms, `Float32` normals from a frozen quantile table in `+` and `*`, `Float` normals by Box–Muller; `categorical` and `shuffle`; the same bits on the CPU and the GPU whatever the thread count; `random.seeded` stays | Accepted (a maintainer's choice, 2026-12-06) |
| [0182](0182-packages-carry-c-sources.md) | Packages carry C sources: `[c] sources` and `defines` in `kavach.toml`, compiled by the system's C compiler (MSVC `cl.exe`; else `CC`, `cc`, `clang`, `zig cc`) into objects kept in `.kavach/tmp/c/` and linked; `extern c "<package name>"` names them; prebuilt libraries later | Accepted (a maintainer's choice, 2026-12-06) |
| [0183](0183-a-typed-error-for-big-allocations.md) | A big allocation (a range's `to_list()` past 1 GB, `std.tensor`'s making functions) fails with a built-in `MemoryError`; a call whose only error is `MemoryError` may go unhandled, and is then a panic as before; no size threshold; the message names a streamed form where one exists; GPU memory never fails a call | Accepted |
| [0184](0184-copy-free-views-of-mapped-bytes.md) | Copy-free views of mapped `Bytes`: `tensor.view_bytes<T>(b, shape)` reads the numbers of an `fs.map` in place and copies them on the first change; numbers not aligned to their size are copied; a named exception to 6.1 (another program's writes show through); the interpreter copies; a task gets a view, the GPU uploads from the mapping | Accepted |
| [0185](0185-types-made-from-other-types.md) | Types made from other types: `without` and `only` keep some fields of a record (an anonymous record, no methods or invariants, secrets stay secret; `u.without(password)`, `u.only(id)`; a whole record never fits on its own), some members of an inline union, or some variants of a declared union (`! DbError without NotFound`, narrowed by `match` and `is`); `partial` makes every field left out, given or cleared, as JSON Merge Patch, and `x with changes` applies it | Accepted (a maintainer chose 2026-12-06: without/only on records and on inline and declared unions, partial with `with`, and the syntax) |
| [0186](0186-audit-records-in-a-hash-chain.md) | Audit records in a hash chain: each record ends with the SHA-256 of the one before (64 zeros for the first), always on; optionally signed with Ed25519, the key in an environment variable named by `Audit(signing_key_env:)`; `kavach audit verify <log> [--key]` checks it | Accepted |
| [0187](0187-a-tag-checker-reads-one-file.md) | A tag's checker may read one file of the project: `schema "db/schema.sql"` on the tag's line gives the checker `fn f(text: String, schema: String)` the file's text, read from the root of the package each literal is in, with `embed`'s path rules, once per build, watched as embedded files are; a file that can't be read is one compile error at its first literal | Accepted (points for a maintainer's review); amended 2026-12-09 |
| [0188](0188-peer-credentials-through-rustix.md) | A Unix socket's peer user through `rustix`: `conn.peer_user()` reads `SO_PEERCRED` on Linux with `rustix`'s safe call, a Linux-only dependency at the version the tree already has; `none` on other systems and on TCP | Accepted |
| [0189](0189-usage-test-corpus.md) | Usage tests in `tests/usage/`: every way to use every item, at every stage (check, run, build, release, test), in 14 categories for things called and 6 dimensions for things stored; `.kav` cases, `.cases.toml` tables and `.matrix.toml` matrices (pairwise by default, one bad value per combination); layout variants made by the tool; expected results from the spec, errors by their 13.6 code; `Source`, `Fix`, `Known-bug`, `Schema` headers; `Since` stamped once, `1.0.0` before 1.0; indexes and the repo-only `kavach-usage-corpus` tool commands; a public dataset each release; written now, run before 1.0 | Accepted (a maintainer chose 2026-12-07 and 2026-12-08) |
| [0190](0190-stable-and-experimental-features.md) | Every feature is stable unless spec 12.8 lists it as experimental; after 1.0 a stable feature changes only in a major version; usage tests cover an experimental one with `basic` cases only; first list: GPU drawing and kernels, agents, std.window/audio/input/app/font/image, std.tensor/table/vec | Accepted (a maintainer chose 2026-12-08) |
| [0191](0191-ui-frameworks-as-packages.md) | UI frameworks are packages: no `std.ui`; the native parts a UI needs go into the modules that own them (`std.window`, `std.gpu`, `std.font`, `std.app`), general enough for games and tools; amends 0017 | Accepted |
| [0192](0192-gif-and-webp-images.md) | GIF and WebP in `std.image` through `gif` and `image-webp` (pure Rust); `image.decode_frames` gives every animated frame whole, with its duration; `most` counts all frames, and sides outside 1 to 65,535 are refused from the header | Accepted |
| [0193](0193-sound-files-through-symphonia.md) | Sound files through Symphonia 0.6.1 (MPL-2.0, used unchanged: Kavach and its programs stay Apache-2.0 or MIT, a notice says where its source is): MP3, AAC-LC (ADTS and MP4), FLAC, and Ogg Vorbis moved from `lewton`; a cut file is `BadSound`; `decode` holds at most 2^28 samples; `voice.position_ms()` and `voice.seek(ms)`, exact to the frame in streams too; Opus later through `libopus` (amends 0114) | Accepted (a maintainer's choice, 2026-12-08) |
| [0194](0194-exploit-mitigations-on-by-default.md) | Cheap exploit mitigations on by default, no setting: every program and library `kavach build` links gets ASLR and DEP (`/DYNAMICBASE /HIGHENTROPYVA /NXCOMPAT` on Windows; `-pie`, `-z noexecstack` on Linux) and on Linux full RELRO (`-z relro -z now`); macOS's linker gives them already; the backends' objects already load anywhere; CFG, CET, a stack protector and signing later | Accepted (a maintainer's choice, 2026-12-08) |
| [0195](0195-dependency-sums-through-sha2.md) | A dependency's sum in `kavach.lock` is computed with `sha2` (pure Rust, already in the build), so the driver needs no C | Accepted |
| [0196](0196-reading-the-machines-zone.md) | Reading the machine's own time zone: `time.local_zone()` from `TZ`, then the system's setting (`/etc/localtime`, `/etc/timezone`, Windows' through `jiff`), `UTC` with none and on a test's fake or frozen clock; no capability; amends 0064 | Accepted |
| [0197](0197-std-memo.md) | `std.memo`: a function's last result, kept while its props stay the same; the one module where `==` may compare values holding functions, each as the very same function value (a named exception to spec 1.8) | Accepted |
| [0198](0198-dbus-on-linux.md) | D-Bus on Linux through `zbus` 5's blocking API (no `tokio`), a Linux-only dependency of `runtime/process`, the same stack AccessKit brings; `window.preferences()` reads the desktop portal's theme, accent, contrast and reduced motion first, GTK's settings after; amends 0155 | Accepted (the coordinator chose, 2026-12-09; for review) |
| [0199](0199-notifications-by-hand.md) | Notifications: `app.notify(title, text)`, needing `Window`; Windows' toasts through WinRT called by hand in `runtime/process`, the program's name registered under `HKEY_CURRENT_USER`; Linux over D-Bus later | Proposed |
| [0200](0200-dragging-data-out.md) | Dragging files and text out of a window on Windows (spec 14.22.7): the `drag` crate, or OLE's `DoDragDrop` by hand through `windows` 0.62; recommended: by hand, as the crate drags no text and can't tell a copy from a move | Accepted |
| [0201](0201-if-and-for-in-list-literals.md) | `if` and `for` inside list literals: an item `if` gives its branch's item or none, a `for` one item a round from its body's last line, nesting allowed; items have the list's type; `break` and `continue` can't leave the list's `for`; lowered to plain appends | Accepted (a maintainer chose markup stage 1, 2026-12-08; points for a maintainer's review) |
| [0202](0202-keychain-capability.md) | The system's secret store behind a new `Keychain` capability: `app.secret_get`, `secret_set` and `secret_remove`; Windows' Credential Manager through its API in `runtime/process`; Linux's Secret Service after D-Bus; faked in every test | Accepted (a maintainer chose the Keychain capability and fake-only Windows tests, 2026-12-08) |
| [0203](0203-ole-drag-out-on-windows.md) | OLE drag out on Windows: `DoDragDrop` with our own `IDataObject` and `IDropSource` through `windows` 0.62, its `unsafe` in `runtime/window/src/drag_windows.rs` only, each block with a `SAFETY:` comment | Accepted |
| [0204](0204-accessibility-through-accesskit.md) | Accessibility through AccessKit (spec 14.22.8): a window's tree as plain `AccessNode` records, given whole or as changed nodes, kept and checked in `runtime/window` and turned into AccessKit's `TreeUpdate` (`accesskit` 0.25); screen readers' actions as `Event.AccessAction`; the systems through `accesskit_winit` 0.34 next, Windows first | Accepted (a maintainer chose AccessKit, 2026-12-08; the API for review) |
| [0205](0205-tray-icon-by-hand.md) | A tray icon: `app.tray(icon, tooltip)` giving a `Tray`, its clicks into a channel through `tray.events(send)`, needing `Window`; Windows' `Shell_NotifyIconW` called by hand in `runtime/process`, with no crate; Linux's StatusNotifierItem over D-Bus later | Accepted |
| [0206](0206-openexr-through-exr.md) | Pictures of floats in `std.image`: `image.decode_float` gives a `FloatImage` of linear `[Float32]` from Radiance files, read by safe Rust of our own, and OpenEXR files, through `exr` 1.74.3 (BSD-3-Clause; with `lebe`, `bit_field`, `zune-inflate`, `multiversion`, `multiversion-macros`, `target-features`); every layer's size checked from the headers against `most` | Proposed (built; for a maintainer's review) |
| [0207](0207-menus-by-hand.md) | The system's menus on Windows (spec 14.22.9), called by hand through `windows` 0.62: `CreateMenu`, `AppendMenuW` and `SetMenu` for the bar, `TrackPopupMenu` for a menu at a place, a window subclass turning `WM_COMMAND` and shortcut keys (by scan code) into `MenuChosen`; its `unsafe` in `runtime/window/src/menus_windows.rs` only, each block with a `SAFETY:` comment | Accepted (a maintainer chose calls by hand over `muda`, 2026-12-09) |
| [0208](0208-prebuilt-and-cpp-c-files.md) | A package carries a static library per system (`[c] libraries`), linked instead of compiling, and `cpp = true` links the C++ runtime; C++ files, include folders and flags per file; C variables under `run --native` on Windows (spec 10.7); extends 0182 | Accepted (points for review) |
| [0209](0209-udp-in-batches.md) | UDP in batches (spec 14.10): `sock.send_all([Datagram])` and `sock.receive_some()`; sending on Linux through `rustix`'s `sendmmsg`, 64 datagrams a call; receiving in one call (`recvmmsg`, GRO) through `quinn-udp` proposed, Windows' USO and URO on the completion port later | Proposed |
| [0210](0210-opus-through-libopus.md) | Opus through libopus 1.6.1 built from its C source with CMake (`opusic-sys`, BSD-3-Clause, under the safe `opus` wrapper): `audio.opus_encoder`/`encode`, `audio.opus_decoder`/`decode` with loss concealment, Ogg Opus in `audio.decode` and `stream` (spec 14.27); amends 0193 | Accepted (points for review) |
| [0211](0211-native-hot-reload.md) | Native hot reload: `kavach run --hot --native`; each version of the program in a JIT module of its own, never freed; calls of program functions through a table per version, pointed at new code by Rust atomics, with no new `unsafe`; a closure keeps its code; a change that moves the numbers of kinds of values or kept constants runs the program again; restarts through a child process; no inlining between functions when hot | Proposed (built; for a maintainer's review) |
| [0212](0212-hot-reload-when-fields-change.md) | Hot reload when a record's fields change: fields matched by name; an added field needs a default, worked out once; the running task's values changed at once, others give the default when read; code still running that uses a removed field runs the program again; native code runs it again | Proposed (built; for a maintainer's review) |
| [0213](0213-symbols-beside-the-program.md) | A symbol file beside every program and library `kavach build` writes, no flag (spec 10.5): line tables from the LLVM backend (CodeView in `game.pdb` on Windows through `/DEBUG`, DWARF 4 in `game.debug` on Linux through `objcopy`), the executable keeping only a link to it; Cranelift builds get names only, for now | Proposed |
| [0214](0214-video-through-the-systems-frameworks.md) | Video through each system's own frameworks (spec 14.38): `std.video` turns canvases into H.264 (AV1 where the hardware has it) packets, a `Sound` into AAC packets, and packets into textures; Media Foundation on Windows first, no codec shipped, so codec licences stay the platform's; MP4 and WebM in a Kavach package | Proposed |
| [0215](0215-float-canvases-and-several-pictures.md) | Canvases of floats and several pictures at once: `gpu.canvas(…, format: PixelFormat.Float16)` or `Float11`, read back with `canvas.floats()`; `canvas.frame(also: [b, c])`, at most 4 pictures; a fragment fn giving a record of 2 to 4 colours (spec 14.24.1, 15.3) | Proposed (built; for a maintainer's review) |
| [0216](0216-shaders-checked-at-build.md) | Shaders checked at build: `kavach build` validates every pipeline's module and `map` kernel with `naga` (a direct dependency, the version `wgpu` uses), a refused one a build error at its Kavach line; `KAVACH_PAR_LOG=1 kavach build` lists the pipelines and the forms a frame can compile | Proposed (built 2026-12-09; for a maintainer's review) |
| [0218](0218-column-layouts.md) | Column layouts: a record that implements `Columns` (spec 2.26) is kept field by field in every list of it; only records of plain fields, written on the type, not with `Drop`; the layout in native code follows T-G-28 | Proposed |
| [0219](0219-safe-mod-scripts.md) | Safe mod scripts (spec 8.10): `plugin.load<T>` checks Kavach source and runs it in the interpreter, in a sandboxed process for each plugin, `kavach-plugin-host`, shipped beside the game (seccomp-bpf, Landlock and rlimits on Linux; an AppContainer, a job object, `win32k` off on Windows; a sandbox profile on macOS later), calls crossing its pipes as JSON; only the program's own capabilities can be granted; pure `std` only; steps counted per call, the system's limits as a backstop; plugins read nothing from disk; a crashed or killed host fails the call with `Denied`; WASM, native libraries and a script language of its own rejected | Accepted (built on Linux and Windows) |
| [0220](0220-groups-in-unsafe-kernels.md) | Groups in unsafe kernels, extending 0172: `unsafe gpu kernel fn f(i: Int32, g: Group, …)` run by `gpu.run(f, n, …, group: 256)`; `gpu.group_memory<T>(n)` and `gpu.barrier()`; a barrier only where every number of the group reaches it; on the CPU a group's numbers run in order from barrier to barrier (spec 15.9) | Accepted (built) |
| [0221](0221-calling-kavach-from-other-languages.md) | Calling Kavach from other languages: `kavach build --lib --bind python,csharp,java,go,node` writes bindings (Node.js through `koffi`); a panic in an export with `!` returns `<PACKAGE>_PANICKED`; records, lists and dicts cross as JSON text; exports run with their `uses`; Kavach calls others through the C ABI, `std.process` and the network, and `extern python`/`extern js` become packages | Accepted (a maintainer's choices, 2026-12-10) |
| [0222](0222-embedded-no-heap.md) | Microcontrollers: `[build] board` names a board package (`[board]` target, CPU, linker script, emulator command; C start code) and turns on the `no_heap` profile: only plain values, kept by value, checked on the lowered KIR before optional passes; LLVM only, `rust-lld`, a `no_std` `runtime/bare`; first Cortex-M3 on QEMU `lm3s6965evb` | Accepted |
| [0226](0226-select-over-channels.md) | `select` over several channels (spec 9.10): arms `p = r.take()`, `s.put(v)`, `after d` and `else`, tried in the order written; a `Taken.Item(…)` arm is left out once its channel is closed, and `else` runs when all are; `after 0.ms` never waits | Accepted (built) |
| [0228](0228-records-by-value-and-rust-bindings.md) | A library's records of numbers and `Bool`s cross its C interface by value, as C structs laid out as `extern c` lays them out, and as each binding language's own struct; `--bind rust` writes a module with the standard library only | Proposed |
| [0240](0240-grouping-on-the-gpu.md) | Grouping and filtering rows on the GPU: a sum per key in one pass over a hash table in GPU memory (first place kept, exact 64-bit counts, the CPU again when a part leaves the type), `filter` of records gives the kept rows' places, tables through their rows | Proposed |
| [0241](0241-counts-and-first-rows-on-the-gpu.md) | Counts per key, first rows and `Float32` keys on the GPU: the same hash table with other jobs, first rows as places, `-0.0` kept by the place of the first, tuple keys and `var` later | Proposed |
| [0232](0232-streams-the-runtime-makes.md) | Streams the runtime makes: `fs.lines`/`fs.chunks` give `Stream<String>`/`Stream<Bytes>` (`Lines`, `Chunks` go); `r.body_chunks()` over a std-only hook `net.pieces_id(next)`; `json.items<T>` cut by one shared splitter, each item decoded as `json.decode`; `min`/`max` on a stream keep one item; broken arrays panic until failed reads reach `try` | Proposed |
| [0238](0238-scripting-frames-and-pads.md) | Scripting a test's window: `fake(frames: [[Event]])` gives several events a frame, beside `events:`; `input.pads()` follows the scripted pad events; one fake window for both engines in `kavach_runtime_core`, the script worked out in the interpreter and handed to native tests in a file; `time.freeze` in native tests | Proposed |
| [0246](0246-http-serving-helpers.md) | std.http's serving helpers: functions a handler calls, not a server that decides | Proposed |

## Open decisions

- **Trademark.** A policy for the name "Kavach" and its logo, so forks can't present themselves as the official project.
- **Governance.** When and how to move to an independent foundation.
- **Registry.** Name, hosting and package signing.

## Template

Copy this into a new file named `NNNN-short-title.md` with the next number:

```markdown
# NNNN. Title

- **Status:** Proposed | Accepted | Replaced by NNNN
- **Date:** YYYY-MM-DD

## Context
What problem are we solving? What constraints matter?

## Decision
What we decided, in a few sentences.

## Consequences
What gets better, what gets worse, what we must now do.

## Alternatives considered
Each option we rejected, and why.
```
