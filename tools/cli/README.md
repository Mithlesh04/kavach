# tools/cli (`kavach`)

The `kavach` command. Spec [10.5](../../docs/spec/10-modules-and-packages/05-command-line.md) lists its commands, and `kavach --help` prints them all; `kavach <command> --help` prints one. In short:

| Commands | What they do |
|---|---|
| `new`, `run`, `build`, `test`, `check` | Make a project; run, build, test or check a file or the project (spec 10.3, 10.9, 11) |
| `fmt`, `fix` | Set the layout of files (12.7); apply the fixes that have one right answer (12.7) |
| `add`, `update` | Add a dependency, fetch git dependencies again (10.12) |
| `audit`, `approvals`, `approve`, `deny` | List unsafe code, revealed secrets and capability use (10.5); answer agents' approval requests (8.3) |
| `proto`, `svd`, `version` | Write a `.proto` file (14.14), register blocks from an SVD file (6.5); say what built an executable (10.5) |
| `outline`, `read`, `count`, `query`, `context`, `mcp` | Tools for AI assistants (spec 13), through [tools/ai](../ai/README.md) |
| `lsp` | The language server for editors (13.12), through [tools/lsp](../lsp/README.md) |

Inside a project (a folder with `kavach.toml`, or below it), `run`, `build`, `test`, `check`, `audit` and `proto` need no file: they use `src/main.kav`, or the main file the project's `[layout]` names (spec 10.3), and `build` writes `.kavach/bin/<name>`. So do `query` and `context`, which answer from the project's index in `.kavach/index` (spec 13.9), and `fmt`, which formats the project's source and tests folders.

Install it from the repository root with `cargo install --path tools/cli`, or run it without installing: `cargo run -p kavach-cli -- run file.kav`. The `kv` alias comes only with the release archives.

How a command gets from its words to its answer, its exit codes, and how to add one: [docs/architecture/commands.md](../../docs/architecture/commands.md).

| File | Job |
|---|---|
| `src/main.rs` | Commands |
| `src/help.rs` | The command list, each command's own lines for `kavach <command> --help`, and the message for a command or arguments it doesn't take (spec 10.5) |
| `src/watch.rs` | `kavach run --watch`: the program run again on each change of its files; and `kavach run --hot`, which has the interpreter swap in changed functions, running again only when more than bodies changed or a file it read or embeds changed |
| `src/hot_native.rs` | `kavach run --hot --native` (spec 10.5, decision 0211): the program in native code in a child process, which watches its files and has the JIT swap in each change; a change it can't swap in ends the child, saying why, and a new one starts |
| `src/watched.rs` | What `--watch` and `--hot` look at: the files a program is built from, and those inside the project it read while it ran; what changed, shown from the project's root |
| `src/native.rs` | `kavach build` and `kavach run --native`: native code with LLVM or Cranelift; `--tracy`, `--watch-nan` and `--release` (decision 0258) |
| `src/pack.rs` | `kavach build --compress` and `--compress=max`: the executable packed behind the starter of `runtime/unpack` (decision 0081) |
| `src/library.rs` | `kavach build --lib`: a shared library and its C header (spec 10.10) |
| `src/env.rs` | `.env` files and `--env-file`, `--env NAME=value`, `--no-env-file` for `run`, `test` and `build` (spec 10.13) |
| `src/code_tools.rs`, `src/edit.rs` | The commands that find, read and change code by place, and their short forms (spec 13.5, 13.13); `edit.rs` also puts back a change that was cut off while it was saved |
| `src/short.rs` | `--short` and `kavach output`: a short answer, and the whole output kept (spec 13.14) |
| `src/context.rs` | `kavach query` and `kavach context`, from the program's index |
| `src/arguments.rs` | What follows the file on `kavach run`: the program's arguments, refused when nothing in it reads them (spec 10.5) |
| `src/ai_rules.rs`, `src/ai_rules.md` | `kavach ai-rules`, and the rules for AI tools `kavach new` writes (spec 13.16) |
| `src/project.rs` | `kavach new`, finding the project's entry file, and each member of a workspace |
| `src/deps.rs` | `kavach add` and `kavach update` (spec 10.12); dependencies are fetched before a compile by `kavach_pipeline::check_file` |
| `src/fix.rs` | `kavach fix`: the fixes with one right answer, applied to the files and folders given, or to every file of the project and its workspace members, with how many each file got |
| `src/eval.rs` | `kavach eval`: one expression worked out in the interpreter and its value printed (spec 10.9), in a project with its modules (13.14) |
| `src/fmt.rs` | `kavach fmt`: the layout of the files and folders given, or of the project; never a name (spec 1.5) |
| `src/audit.rs` | `kavach audit`: unsafe code, revealed secrets, `audited fn` calls, capability use and each package's default capabilities; `--fail-on-unsafe` |
| `src/approvals.rs` | `kavach approvals`, `approve` and `deny`: the requests a project's agents wait on, and a person's answer (spec 8.3) |
| `src/proto.rs` | `kavach proto`: the `proto3` file for a program's types (spec 14.14) |
| `src/record.rs` | `kavach run --record` and `--replay`: the flags taken and the run journal opened (spec 10.18) |
| `src/test_command.rs` | `kavach test` and its options: `--seed`, `--deep`, `--real-ai` (11.8), `--keep`, `--fn`, one function's tests, and `--test`, one `test` block (spec 10.9) |
| `src/keep.rs` | `kavach test --keep`: passing found cases become `example` clauses (spec 11.4) |
| `src/native_tests.rs` | `kavach test` for the examples and `test` blocks that reach C: built as one native program, each run in a process of its own, its results read back (spec 11.2) |
| `src/test_source.rs` | That native program's source: the program's files without `main`, and each test as functions in its own module |

**Tests** of the commands themselves. They write their projects and programs under Cargo's `CARGO_TARGET_TMPDIR` (in the build folder), never in the system temp folder:

| File | Checks |
|---|---|
| `tests/moves.rs`, `tests/move_delete.rs` | `kavach move` and `delete` (spec 13.13): made-up projects moved about at random, `KAVACH_MOVES` times, doing the same after each; and by hand, what follows a move and what is refused |
| `tests/run_part.rs`, `tests/mcp.rs` | `eval` in a project, `test <place>`, `--short`, `output` (spec 13.14), and the MCP tool (13.8) |
| `tests/conformance.rs` | The conformance runner: every test in `tests/conformance/`, plus examples 01–04 |
| `tests/integration.rs` | Every program in `tests/integration/` passes `kavach test` |
| `tests/stdlib.rs` | The standard library modules written in Kavach pass `kavach test` |
| `tests/native.rs` | Native code must match the interpreter on every program it supports |
| `tests/number_advice.rs` | Following a message about two number types word for word gives the right number, a division's fraction included, and with a `Decimal` in the expression no message says to write a `Float` (decision 0268) |
| `tests/number_pairs.rs` | Every pair of number types, written and in variables, with every operator and at every place a value is given, against the tables of spec 2.1, in three engines (decision 0268) |
| `tests/limited_numbers.rs` | Every operator, method and `std.math` function that gives a number, on types with limits of their own (`UInt<bits: 12>`, ranges, `Decimal<digits: …, places: …>`), at their limits, in three engines (spec 2.1) |
| `tests/limited_ways.rs` | The ways a number of such a type is passed on before an operator (a lambda, a field, an interface, generic code, a task, a table: `limited_ways/values.rs`, `generic.rs`) or read from outside (`reads.rs`), in three engines (spec 2.1); and the programs built code refuses, as one function would serve values with different limits (`one_for_all.rs`) |
| `tests/backends.rs` | A program built with Cranelift and one built with LLVM print and stop the same, free the same after a panic and leak nothing; the known differences are listed there, each with its reason |
| `tests/passes_off.rs` | The differential test: conformance programs, examples and benchmarks built with `KAVACH_PASSES=none` behave as with every pass (spec 10.11); by default chapters 4 and 6, the loop benchmarks and one in eight of the rest, all of them with `KAVACH_PASSES_OFF_ALL=1`, or one part of them with `2/3` |
| `tests/memcheck.rs` | Ignored by default: conformance programs built against a runtime library made for a memory checker and run under it; none may get a report, crash or differ from the interpreter (`scripts/memcheck.sh`, [memcheck.md](../../docs/architecture/memcheck.md)) |
| `tests/times.rs` | `KAVACH_TIMES=1` prints each compiler stage's time, in order, for `build` and `run --native` (spec 10.11) |
| `tests/big_match.rs` | A `match` with many arms builds in time that grows with its arms, and a `main` of very many waits for tasks builds with Cranelift |
| `tests/size.rs` | A program pays only for what it uses: "hello world" links none of the runtime's features (decision 0024). The ignored test checks a packaged Kavach, and `scripts/package-kavach` runs it |
| `tests/usage.rs` | An unknown command names the closest one, a known one shows its own usage, and `--tracy` after the file is the program's (spec 10.5) |
| `tests/change_shown.rs` | `--dry-run` of a change by name shows its new lines |
| `tests/ai_rules.rs` | The rules for AI tools: never over a developer's file, and every command they name works |
| `tests/project.rs` | `kavach new`, commands without a file inside a project, and arguments no program reads |
| `tests/first_project.rs` | What a newcomer meets: commands in a library, at a workspace's root and below it, and what each message names |
| `tests/one_module.rs` | A module's file given to a command: the command works on it as part of its project (spec 10.5) |
| `tests/which_tests.rs` | Which tests `kavach test` runs: a project's, its stories in `tests/` too, a module's, a story's, a workspace's (spec 11.8, 11.9) |
| `tests/layout.rs` | Every command that looks for files, in the usual layout and in three others, with spaces in folders' names (spec 10.3) |
| `tests/layout_rules.rs` | The `[layout]`s refused, what `source = "."` leaves out, and the layouts of dependencies, members and boards (spec 10.3) |
| `tests/length_limits.rs` | How long a file may be: a lone file, the settings its message names, `include` and `exclude` (spec 12.1) |
| `tests/samples.rs` | A program of its own in `tests/`: its errors don't stop `callers` and `rename`, which list it apart (spec 13.13) |
| `tests/workspaces.rs` | A workspace: one lock and `kavach_modules/` at the root, members using each other by path, `check` and `build` per member; a git dependency's `dir`, refused when it leaves the repository (spec 10.14); a package inside a library's folder that uses it is looked at by `callers` and `rename` (13.5) |
| `tests/packages.rs` | A git dependency: `kavach add`, the commit `kavach.lock` keeps until `kavach update`, and a package using `unsafe` refused until allowed (spec 10.12) |
| `tests/packages_of_packages.rs` | A fetched package whose own dependencies come from git: the project's entry decides a version, and no `unsafe` code or local folder comes in unseen (spec 10.12) |
| `tests/unsafe_dependencies.rs` | A dependency allowed `unsafe` may do anything: `kavach add --unsafe` and `kavach audit` say so, `--fail-on-unsafe` fails on it, and its C isn't checked against `can` while its Kavach code is (spec 10.12) |
| `tests/env_files.rs` | `.env` files and `--env` values, and which wins (spec 10.13) |
| `tests/fmt.rs` | `kavach fmt` on files, folders and a project; `--check`; unknown options and paths refused; names left to `kavach fix` (spec 1.5, 10.5, 12.7) |
| `tests/fix.rs` | `kavach fix` with no file at a workspace's root: every member's files fixed, an old `.slice(a, b)` and an old `sql"""…"""` among them, and the workspace then compiles (spec 10.5, 12.7) |
| `tests/audit.rs` | `kavach audit` lists unsafe code, revealed secrets, `audited fn` calls, the program's capability use and each package's default capabilities; `--fail-on-unsafe` |
| `tests/secret_panics.rs` | Every panic that shows a value, made from a secret, shows `<secret>` (spec 8.7), interpreted, natively and built |
| `tests/secrets.rs` | No secret reaches plain output (spec 8.7, decision 0292): every way to wrap a record with a secret field at every place a type can change is refused, and such records shown every way there is, interpreted, natively and built, show `<secret>`, as a `Header` with a credential does |
| `tests/context.rs` | `query` and `context` without a file inside a project |
| `tests/one_fn.rs` | `--fn`: `kavach run` of one function instead of `main`, and `kavach test` of one function's examples and generated tests (spec 10.9) |
| `tests/keep.rs` | Found cases: where they are saved, and `kavach test --keep` |
| `tests/proto.rs` | `kavach proto` writes the `proto3` file for a program's types (spec 14.14) |
| `tests/version.rs` | `kavach --version`, `kavach version <program>`, and `--version` answered by a program only with `[build] version_flag` (spec 10.5) |
| `tests/rebuild.rs` | `kavach build` while the program it builds still runs: on Windows the old program is set aside, not overwritten (LNK1104) |
| `tests/packed.rs` | `kavach build --compress` and `--compress=max` write a smaller file that behaves the same (decision 0081) |
| `tests/windows_resources.rs` | `kavach build` gives a Windows executable a manifest and the icon `[build] icon` names; an icon that isn't a PNG is refused (spec 10.5) |
| `tests/hardening.rs` | A program and a library `kavach build` writes, with both backends, have ASLR, DEP and on Linux full RELRO: `readelf` on Linux, the PE header's bits on Windows (spec 10.17) |
| `tests/symbols.rs` | A program and a library `kavach build` writes, with both backends, have a symbol file beside them; on Linux `addr2line` reads `fib`'s lines through the program, on Windows the program names its PDB and the PDB names `fib` and its file (spec 10.5) |
| `tests/release.rs` | `kavach build` checks every contract; `kavach build --release` checks those `[build.release] contracts` asks for, stops on a warning unless `warnings = "allow"`, and has its symbol file (spec 7.4, 12.7, decision 0258) |
| `tests/library.rs` | `kavach build --lib`: a library package becomes a shared library with a C header, called from another language (spec 10.10) |
| `tests/threads.rs` | A library built with `kavach build --lib` called from several threads at once (decisions 0026 and 0035) |
| `tests/c_interop.rs` | C functions (spec 10.7) and raw memory (6.4) in native code |
| `tests/c_tests.rs` | `kavach test` on code that calls C: its examples and `test` blocks pass or fail in native code, in their places in the report; a fake native code lacks, or no linker, lists them as not run (spec 11.2) |
| `tests/c_tests_env.rs` | `kavach test` on code that calls C and reads the environment: the fake one, the empty one of a `test` block, the variables a test sets, and the real one it asks for with `with Env = real` (spec 11.2, 11.8) |
| `tests/c_tests_net.rs` | `kavach test` on code that calls C and uses the network: a native test given `with Net = fake` gets the interpreter's answers and errors, and reaches nothing real (spec 11.2) |
| `tests/c_sources.rs` | A package's C files (`[c]`, spec 10.7): a dependency's C file, compiled with its define, linked by `kavach build` with each backend and by `kavach test`, its object kept for the next build; `run --native` loading it from a shared library kept for the next run; a two-file C++ library with an include folder, compiled again when a header there changes; a package with C files needs `unsafe = true` |
| `tests/c_threads.rs` | Callbacks on C's own threads (spec 10.7): C calling a callback on the calling thread or a task's runs it; from a thread C started (a pthread, `CreateThread`) the program panics naming the callback, built by each backend and in `run --native` |
| `tests/capability_bodies.rs` | Capabilities with bodies (spec 8.2): both engines run them behind the guard, once over a restart, and a dry run, a test and a native test never do |
| `tests/c_prebuilt.rs` | A package's static library per system (`[c] libraries`, spec 10.7): a C++ library behind a C function, compiled first, linked by `kavach build`, `build --lib`, `kavach test` and `run --native` with the C++ runtime; no library for this system is an error naming it |
| `tests/c_libraries.rs` | A library built with `kavach build --lib` loaded by another program while running (`extern c library`), in memory and built with each backend; on Linux, records by value to a C library compiled with `cc` (spec 10.7) |
| `tests/registers.rs` | Volatile reads and writes through `Ptr` give the right values in native code and stay in LLVM's optimized code; a module from `kavach svd` sets and reads fields on memory of its own (spec 6.5) |
| `tests/hot.rs` | `kavach run --hot`: a function changed while the program runs is swapped in keeping its values, and a new type runs it again, naming the type (spec 10.5) |
| `tests/watch.rs` | `fs.watch` tells of a file written into a watched folder, interpreted and natively (spec 14.3) |
| `tests/watch_files.rs` | `kavach run --watch` runs again when a file the program read changes, not one it wrote, interpreted and natively; `--hot` runs again when an embedded file changes; each saying which file (spec 10.5) |
| `tests/record_replay.rs` | `kavach run --replay` prints what the recorded run printed though the variables and files changed, and stops where the program asks something else (spec 10.18) |
| `tests/fs_map.rs` | `fs.map` in native code maps the file instead of reading it (spec 14.3) |
| `tests/dialogs.rs` | On Windows, a program's other tasks go on while a `std.app` dialog is open; PowerShell closes the dialog through UI Automation, interpreted and natively; run by hand on a desktop (spec 14.30) |
| `tests/accessibility.rs` | On Windows, PowerShell reads a window's accessibility tree through UI Automation, finds the button the program named and invokes it, and the program gets `AccessAction`, interpreted and natively; run by hand on a desktop (spec 14.22.8) |
| `tests/app.rs` | `std.app`: a program's folders, and a crash report naming the functions that were running (spec 14.30) |
| `tests/app_folder.rs` | `app.folder()`: the package's root under `kavach run` and `run --native`, from any folder, and a built program's executable's folder (spec 14.30) |
| `tests/log.rs` | `std.log` with a `[log]` section: the level, a file instead of the console, and files set aside when full (spec 14.12) |
| `tests/frames.rs` | Frame timing and spans written as a Chrome trace (spec 14.4, 14.12) |
| `tests/sound.rs` | A playing voice seeks and says where it is, and 300 voices play on the sound clock, one started on a frame of it and ramped, interpreted and natively, on Linux's ALSA null device at volume 0, and a voice fed a block at a time (spec 14.27) |
| `tests/linux_screen.rs` | The Linux path end to end: a window under Xvfb, 60 frames drawn on lavapipe while a sound plays on ALSA's null device, gamepads watched, interpreted, natively and as a built program that links only the C library (spec 10.17) |
| `tests/video.rs` | A clip as spec 14.38 shows it: 300 pictures drawn into a 1080 × 1920 canvas become 300 H.264 packets in order, key every 2 seconds, whose first 2 seconds decode back into textures in order, and a second of sound AAC packets of 1,024 frames, interpreted and natively, through Media Foundation; Windows only (spec 14.38) |
| `tests/prompts.rs` | `std.term`'s prompts answered through a pipe, interpreted and natively (spec 14.13) |
| `tests/stopping.rs` | A program holding its stop finishes its work after `SIGTERM`, and a server answers the request under way (decision 0088; Unix) |
| `tests/error_mixes.rs` | An error of each type made an error of each type it fits, through every way it can go, then matched and printed; and an error with a `context` used as its own type (spec 5.2, 5.5, 5.7), interpreted and natively |
| `tests/denied.rs` | Conformance tests that write `Denied(reason: String)` do the same without it, in both engines, as a dry run and under `kavach test`; methods with no error are refused, audited, observed and replayed (spec 8.2) |
| `tests/denied_bodies.rs` | A capability whose methods have bodies and no error: refused, audited and faked as any other, in both engines (spec 8.2) |
| `tests/llvm_frees.rs` | What is read from a value before it is freed or changed stays what it was in code LLVM builds: random programs of `Bytes`, text, lists, dicts and sets, against the interpreter. `KAVACH_LLVM_FREES=5000` runs that many; not run without LLVM's tools |
| `tests/task_kinds.rs` | `spawn`, `spawn thread` and `spawn cores` print the same, alone and together (spec 9.8, decision 0069) |
| `tests/cores_everywhere.rs` | `spawn cores` tasks compute on several cores with `run --native` and both backends, and the conformance tests with `spawn cores` built with Cranelift print what the interpreter prints (spec 9.8) |
| `tests/tls.rs` | TLS servers and mutual TLS, with certificates made for the test by `openssl` |
| `tests/unix_sockets.rs` | Unix sockets in both engines: a listener at a path in the test's own folder, a connection both ways, the peer's user on Linux, a path already taken, and the socket file gone with its listener (spec 14.10) |
| `tests/http_client.rs` | A `Client` remembers where a server speaks HTTP/3 (`alt-svc`) and sends its next requests there, on 127.0.0.1 with certificates made by `openssl` (spec 14.11) |
| `tests/http_over_tls.rs` | A cookie jar, progress, a response's pieces made over time and compressed, and pieces that fail, over HTTP/2 and HTTP/3 (spec 14.11) |
| `tests/http3_limits.rs` | HTTP/3's limits against a real server over QUIC: `ServeLimits` on requests, `FetchLimits` on answers (spec 14.11) |
| `tests/http3_serving.rs` | Serving HTTP/3 against a real server over QUIC: large bodies read piece by piece, handlers cancelled when their client leaves, several requests on one connection, `h3.request`'s limits (spec 14.11) |
| `tests/fonts.rs` | A font file read, text shaped into placed glyphs and drawn into a distance atlas, interpreted and natively (spec 14.31) |
| `tests/textures.rs` | Textures on the CPU: `sample` gives what the GPU gives (spec 15.3) |
| `tests/gpu.rs` | `map` on the GPU in native code, forced with `KAVACH_GPU=on` and compared with the CPU by `KAVACH_GPU=check` (spec 15.2) |
| `tests/gpu_conformance.rs` | The GPU chapter's conformance programs in native code with `KAVACH_GPU=on` and `check` give the interpreter's results, with no GPU work left to the CPU (spec 15.2) |
| `tests/gpu_streams.rs` | Sums a loop doesn't wait for: the CPU's answers and panics (spec 15.2, decision 0067) |
| `tests/gpu_notes.rs` | `kavach check`'s notes on loops that wait for the GPU each round: where and why, only in the program's own files (spec 15.2) |
| `tests/gpu_passes.rs` | A `map` too big for one pass of the GPU, made small by `KAVACH_GPU_WORDS`, gives the CPU's results (spec 15.2) |
| `tests/gpu_slices.rs` | Slices of lists in GPU memory, made there, give the CPU's items (spec 15.4) |
| `tests/gpu_tensors.rs` | Tensors on the GPU (spec 15.10): each operation says it ran there with `KAVACH_GPU=on` and `check`, and gives the interpreter's numbers; a program with no other GPU work keeps them on the CPU |
| `tests/gpu_features.rs` | What the program's GPU has (spec 15.8): a kernel adds by subgroups, and changes `Int`s by 64-bit atomics, on a GPU with them, and each is a panic naming the feature with no GPU |
| `tests/gpu_kept.rs` | Lists kept in GPU memory (spec 15.7): items set and lists drawn give the CPU's results, and an unchanged list is drawn without sending it again |
| `tests/gpu_tasks.rs` | GPU uploads from worker tasks (spec 14.24, 15.7): a task loads 50 textures for the frames to draw, and a mesh another task drew is drawn with nothing sent, in both engines |
| `tests/gpu_groups.rs` | Unsafe kernels run in groups (spec 15.9): on the GPU, compared with the CPU, and on the CPU as coroutines, they give the interpreter's results, and a number's panic is the CPU's |
| `tests/gpu_tables.rs` | Grouping and tables on the GPU (spec 15.5): sums and counts per key, `count_by`, `unique`, `unique_by` and `filter` of records, on lists and tables, with `KAVACH_GPU=on`, give the interpreter's results, and a sum per key past `Int32` is the CPU's |
| `tests/gpu_choice.rs` | Choosing a GPU (spec 15.6), with fake AMD and NVIDIA GPUs and Windows' WARP as a real second device |
| `tests/gpu_split.rs` | One `map` split across GPUs (spec 15.6, decision 0144) |
| `tests/fake_gpus.rs` | `system.gpus()` with `KAVACH_FAKE_GPUS`: GPUs of every vendor on any machine, best kind first (spec 14.25) |
| `tests/agents.rs` | Agents in a project: their `settings`, modes, the audit log, and the state kept by default (spec 8.5, 8.6) |
| `tests/agent_twice.rs` | An agent started twice is one agent (decision 0313): limits over both handles, at the same time and after an approval; events run once, stopped at any point |
| `tests/agents_native.rs` | Agents in native code decide, log and keep totals exactly like the interpreter (spec 8.3–8.7) |
| `tests/durable.rs` | Durable agents: a handler stopped half way runs again when the agent starts (spec 8.5, decision 0025) |
| `tests/durable_overlap.rs` | Events of one durable agent under way at once, each journaled under its own event (spec 8.5) |
| `tests/durable_restarts.rs` | Durable agents across bad restarts: an event that keeps stopping the program is set aside (decision 0073) |
| `tests/durable_names.rs` | Durable agents and JSON names: giving a type JSON names doesn't break a run that waits to go on (spec 2.12) |
| `tests/durable_nested.rs` | Durable agents whose capabilities use other capabilities: only the handler's own calls are journaled (spec 8.5) |
| `tests/durable_tasks.rs` | Durable agents whose handlers make calls in tasks: the event goes on after a crash, other arguments stop it, and a journal of 1.0.0 is set aside (spec 8.5) |
| `tests/durable_stops.rs` | Random durable handlers stopped before and after every payment, in either engine: the result and the payments are those of a run without a stop (spec 8.5, decision 0312); `KAVACH_STOP_SEEDS=100..200` runs others |
| `tests/durable_sends.rs` | A durable agent that sends an event to another, stopped before, during and after the send: the same send finds its event, and one that can't be found stops the sender's event (spec 8.5, decision 0314) |
| `tests/json_unknown.rs` | What each reader of JSON does with a field's own name, an unknown field and a second name, for each `JsonUnknown` and kind of field (spec 2.12) |
| `tests/durable_time.rs` | Durable agents and time: a run after a crash sees the time the first run saw (decision 0062) |
| `tests/limits_parallel.rs` | A limit's total holds when 30 handlers pay at once: exactly 10 refunds of 100 under `sum(amount) <= 1000 per day` |
| `tests/token_budget.rs` | Ten `ask`s at once under `tokens <= 200 per day`: each `asks_under_way` setting lets through what it promises (spec 8.3) |
| `tests/ai.rs` | `ask<T>` end to end against a fake model server on this machine (spec 8.4) |
| `tests/ai_costs.rs` | What `ask`s take and cost (spec 8.3, 8.4, 8.6, decision 0140) |
| `tests/ai_count.rs` | Counting a prompt's tokens before it is sent, `ai.count` (spec 8.3, 8.4, decision 0140) |
| `tests/ai_crowd.rs` | Forty `ask`s at once against a fake provider that takes four at a time: all get through their provider's gate (spec 8.4) |
| `tests/ai_providers.rs` | Each kind of trouble as its own `AiError`, `retry-after` honoured, and a program's own provider, against a fake server (spec 8.4, decision 0140) |
| `tests/ai_real_tests.rs` | A `test` block with `with Ai = real` is skipped, sending nothing, unless `kavach test` has `--real-ai`; with it, it asks the fake server, in the interpreter and in native code (spec 11.8) |
| `tests/ai_google.rs` | Google access tokens from a service account's key, against a fake server (spec 8.4) |
| `tests/ai_signing.rs` | Requests signed with AWS Signature Version 4, against a fake server (spec 8.4) |
| `tests/ai_shapes.rs` | Dicts and tuples in `ask<T>`, sent in their wire shape and turned back, against a fake server (spec 8.4) |
| `tests/ai_fake/` | A fake AI provider on this machine, shared by the AI tests |
| [`tests/approvals/`](tests/approvals/README.md) | Approvals that wait for a person, across restarts, and answered in code (spec 8.3) |
| [`tests/common/`](tests/common/README.md) | Code the test targets share: a watch that names a program still running after a minute |
| `tests/online.rs` | Tests that need the internet (`https://`) or change the machine's clipboard; they run only with `--ignored` |
