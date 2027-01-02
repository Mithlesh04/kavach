# 10.11 Settings reference

Every setting a program can have, in one place. A key or section that isn't listed here is an error in `kavach.toml`, so a misspelled setting (`taks = "threads"`) can't be ignored silently; the error names the keys the section has.

Every command that reads `kavach.toml` (`run`, `build`, `test`, `check` and the others) checks it first, and its error ends with the file, line and column of the problem: `--> kavach.toml:7:1`.

### kavach.toml

| Section | Key | Values | Default | Spec |
|---|---|---|---|---|
| `[package]` | `name` | text | `""` | 10.4 |
| `[package]` | `version` | text | `""` | 10.4 |
| `[package]` | `edition` | text, such as `"2026"` | `""` | 10.8 |
| `[package]` | `description` | text | `""` | 10.17: the program's description, which Windows and a Linux menu show |
| `[package]` | `unsafe` | `true`, `false` | `false` | 6.4 |
| `[layout]` | `source` | a folder's path; `"."` for the folder `kavach.toml` is in | `"src"` | 10.3: where the program's modules are |
| `[layout]` | `main` | a `.kav` file's path in the source folder | `"main.kav"` | 10.3: the entry file |
| `[layout]` | `lib` | a `.kav` file's path in the source folder | `"lib.kav"` | 10.3: a library's root |
| `[layout]` | `tests` | a folder's path | `"tests"` | 10.3: stories, and `found/` (11.4) |
| `[capabilities]` | `default` | a list of capability names | `["Console"]` | 8.1: what every function in the package may use without writing `uses`; `[]` makes every effect explicit |
| `[build]` | `version_flag` | `true`, `false` | `false` | 10.5: the program answers `--version` itself |
| `[build]` | `icon` | a PNG file's path, relative to `kavach.toml` | none | 10.5: the Windows executable's icon; 10.17: a bundle's icon |
| `[build]` | `console` | `true`, `false` | `true` | 10.5: `false` makes a Windows program with no console window |
| `[build]` | `display_name` | text, not empty, with no `/`, `\` or control character | the package's `name` | 10.17: the name people see |
| `[build]` | `company` | text | `""` | 10.17: who makes the program |
| `[build]` | `copyright` | text | `""` | 10.17: the copyright line |
| `[build]` | `categories` | a list of freedesktop menu categories, such as `["Game"]` | `[]` | 10.17: where a Linux menu lists the program |
| `[build]` | `identifier` | a reversed domain, such as `"com.example.notes"` | `"local.<name>"` | 10.17: the macOS bundle identifier |
| `[build]` | `url_schemes` | a list of URL schemes, such as `["notes"]` | `[]` | 10.17: the links the app opens |
| `[build]` | `file_types` | a list of `{ name = "…", extensions = ["…"] }` | `[]` | 10.17: the kinds of file the app opens |
| `[build]` | `board` | a dependency's name | none | 10.19: builds the program for that board package, with the `no_heap` profile |
| `[build]` | `tasks` | a whole number, 1 or more | `4` | 10.19: the task stacks a board program has, from 1 to 16 |
| `[build]` | `task_stack` | a whole number of bytes | `2048` | 10.19: each task stack's size on a board, at least 512 |
| `[build.release]` | `contracts` | `"all"`, `"public"`, `"none"` | `"public"` | 7.4: the contracts `kavach build --release` checks; other commands check every contract |
| `[build.release]` | `warnings` | `"error"`, `"allow"` | `"error"` | 12.7: whether a warning stops `kavach build --release` |
| `[board]` | `target`, `cpu`, `linker_script`, `run` | text; `run` a list of text | none; `run` `[]` | 10.19: only in a board package |
| `[limits]` | `file_lines` | a whole number | `500` | 12.1 |
| `[limits]` | `fn_lines` | a whole number | `80` | 12.1 |
| `[limits]` | `level` | `"error"`, `"warn"`, `"off"` | `"error"` | 12.1 |
| `[limits]` | `include` | a list of file patterns | `["**/*.kav"]` | 12.1: the files counted |
| `[limits]` | `exclude` | a list of file patterns | `[]` | 12.1: the files left out |
| `[limits.files]` | a file's path | a whole number: that file's own limit | none | 12.1 |
| `[run]` | `cores` | a whole number, 1 or more | all the machine gives the program | 4.9: the most cores the program uses; `KAVACH_CORES` wins |
| `[run]` | `threads` | a whole number, 1 or more | `256` | 4.9: the most `on threads` rounds running at once in the whole program |
| `[run]` | `gpu` | `"cpu"` (or `"off"`), `"auto"`, a vendor's name (`"amd"`), a device's number (`"1"`), `"software"` or `"low-power"`, in any case | `"auto"` | 15.2, 15.6: `"cpu"` keeps every `map` with a `gpu fn` on the CPU; a name, number or kind chooses the device (14.24.3); `KAVACH_GPU` wins |
| `[run]` | `watch_nan` | `true`, `false` | `false` | 5.9: a float operation of the program's code that gives `NaN` panics, naming it; `--watch-nan` turns it on for one run or build |
| `[test]` | `cases` | a whole number | `200` | 11.9 |
| `[test]` | `deep_cases` | a whole number | `10000` | 11.9 |
| `[test]` | `time_budget` | a time per call, a whole number then `ms`, `s` or `m`: `"500ms"`, `"1s"`, `"2m"` | `"1s"` | 11.9 |
| `[ai]` | `provider` | `"anthropic"`; another provider is chosen in the code, in a `Model` | `"anthropic"` | 8.4 |
| `[agents]` | `folder` | a folder's path | `"agents"` | 8.5: each agent's state, journal and audit log go in `<folder>/<Name>/`; the rest of an agent's settings are in its code (`settings`) |
| `[log]` | `level` | `"debug"`, `"info"`, `"warn"`, `"error"` | `"info"` | 14.12 |
| `[log]` | `console` | `true`, `false` | `true` | 14.12 |
| `[log]` | `file` | a file's path | none | 14.12 |
| `[log]` | `max_bytes` | a whole number | `10000000` | 14.12 |
| `[log]` | `keep` | a whole number, 1 or more | `5` | 14.12 |
| `[log.levels]` | a module or event type | a level, as in `[log]` | none | 14.12 |
| `[log.otlp]` | `endpoint` | a URL; required in this section | none | 14.12 |
| `[log.otlp]` | `service` | text | the package's `name` | 14.12 |

| `[dependencies]` | a dependency's name | `{ path = "…" }`, or `{ git = "…" }` with at most one of `tag`, `branch` and `rev`, and `dir = "…"` for a folder of the repository; either may add `can = ["Net", …]` (the capabilities it may use) and `unsafe = true` (which grants every capability) | none | 10.12 |
| `[workspace]` | `members` | the folders of a workspace's packages, `*` matching any folder name: `["packages/*"]` | none | 10.14 |
| `[c]` | `sources` | a list of `.c`, `.cpp` and `.cc` files, relative to `kavach.toml` | `[]` | 10.7: C and C++ files compiled and linked into the program; needs `unsafe = true` |
| `[c]` | `defines` | a list of `NAME` or `NAME=value` | `[]` | 10.7: C's `-D` for each of the package's C files |
| `[c]` | `flags` | a table from a file of `sources`, as written there, to a list of compiler flags | `{}` | 10.7: more flags for that file, after the build's own |
| `[c]` | `includes` | a list of folders, relative to `kavach.toml` | `[]` | 10.7: where a `#include` of each of the package's C files also looks |
| `[c]` | `libraries` | a table from a system, `<processor>-<system>` (`"x86_64-windows"`), to a static library's path, relative to `kavach.toml`: `.lib` on Windows, `.a` elsewhere | `{}` | 10.7: the library linked on that system; needs `unsafe = true` |
| `[c]` | `cpp` | `true`, `false` | `false` | 10.7: links the C++ runtime, for a library written in C++ |
| `[env]` | `file`, `vars` | the `.env` file to read; single variables that override it | `.env`, none | 10.13 |

Paths are relative to the folder `kavach.toml` is in. `[run]`'s keys (`cores`, `threads`, `gpu`, `watch_nan`) are read when the program is compiled: `kavach build` writes them into the program, which doesn't read `kavach.toml` when it starts. The environment variables that win over them (`KAVACH_CORES`, `KAVACH_GPU`) are read when it starts. `[build.release]` is read only by `kavach build --release` (10.5). `[architecture]` is accepted and described where it is used (10.4), but not read yet.

### Environment variables

For running programs:

| Variable | Values | What it does | Spec |
|---|---|---|---|
| `KAVACH_GPU` | `off` (or `cpu`), `on`, `check`, a vendor, a number, `software` or `low-power` (15.6), in any case | Where `map` with a `gpu fn` runs | 15.2 |
| `KAVACH_GPU_WORDS` | a whole number, 1 or more | For tests: one pass of the GPU holds at most this many 32-bit words, so a small `map` runs in several passes | 15.2 |
| `KAVACH_GPU_SPLIT` | `on` or `off`, in any case | For tests and comparisons: `on` splits every `map` that may split across the GPUs, at any size; `off` never splits | 15.6 |
| `KAVACH_FAKE_GPUS` | entries `name:vendor:kind:backend` split by `;`, the vendor a PCI ID (`0x1002`) | For tests: `system.gpus()` lists these instead of the machine's GPUs; an entry that doesn't read so is left out | 14.25 |
| `KAVACH_FAKE_GPU_LOSS` | a whole number, 1 or more | For tests: the GPU the program draws with is lost, as a driver reset loses it, when the program asks for this frame, counting every screen's and canvas's frames from 1 | 14.24.6 |
| `KAVACH_FAKE_SOUND_DEVICES` | entries `output:channels:name` or `input:channels:name` split by `;` | For tests: `audio.outputs()` and `audio.inputs()` list these instead of the machine's sound devices; an entry with a real device's name opens it with the entry's channels; an entry that doesn't read so is left out | 14.27 |
| `ANTHROPIC_API_KEY` | a key | The key `ask` uses; never in `kavach.toml` | 8.4 |
| `AWS_ACCESS_KEY_ID`, `AWS_SECRET_ACCESS_KEY` | an AWS access key's ID and secret | The credentials a provider's `Auth.AwsSignature` signs with; never in `kavach.toml` | 8.4 |
| `AWS_SESSION_TOKEN` | a session token | Short-term AWS credentials' token, sent as `x-amz-security-token` and signed | 8.4 |
| `GOOGLE_APPLICATION_CREDENTIALS` | the path of a file | A Google service account's JSON key file, which a provider's `Auth.GoogleToken` gets access tokens with, unless the `Model`'s `api_key_env` names another variable; never in `kavach.toml` | 8.4 |
| `KAVACH_AI_URL` | a URL | Where `ask` sends its requests (a test server); under `kavach test`, those of a `Model` with an `api_url` too | 8.4 |
| `NO_COLOR` | any text | No colors in what the program prints | 14.12 |
| `KAVACH_CHECK_LEAKS` | any value | At the end, report on standard error heap objects that were never freed; the program's exit code stays | 6.1 |
| `KAVACH_TRACE` | a file's path | Write every span to that file as a Chrome trace, for Perfetto and `chrome://tracing` | 14.12 |
| `KAVACH_BACKEND` | `cranelift` | `kavach build` and `kavach build --lib` use Cranelift instead of LLVM | 10.5, 10.10 |
| `SOURCE_DATE_EPOCH` | a whole number of seconds since 1970 | The moment `kavach build` writes into the program, instead of the clock's | 10.5 |
| `KAVACH_LLVM_BIN` | a folder | Where LLVM's tools are | 10.5 |
| `KAVACH_RUNTIME_LIB` | a file's path | Where the runtime library is, for linking | 10.5 |
| `KAVACH_BARE_RUNTIME` | a file's path | Where a board's runtime library is, built for its processor | 10.19 |
| `KAVACH_BOARD_CC` | a program | The C compiler for a board's C files, instead of `clang` | 10.19 |
| `KAVACH_BOARD_LD` | a program | The linker of a board build, instead of `rust-lld` | 10.19 |
| `KAVACH_UNPACKED` | a folder | Where a program built with `--compress` unpacks itself | 10.5 |
| `KAVACH_CORES` | a whole number, 1 or more | The most cores the program uses: `on cores` loops, `spawn cores` tasks, a big `sort` or matrix product, and `system.cores()`; never more than the machine gives it. 0, or a value that isn't a whole number, stops the program when it starts, with exit code 2 | 4.9 |
| `KAVACH_SERIAL` | any value | The same as `KAVACH_CORES=1`, and wins over `KAVACH_CORES` | 4.9 |
| `KAVACH_ENV_FILE` | a file's path | The `.env` file a built program reads, instead of the one beside it | 10.13 |
| `KAVACH_PROCESS_CALL` | a number | Set by `spawn process` for the program it starts: run only that call; not for setting by hand | 9.8 |
| `KAVACH_TEST_FAKES` | capability names split by `,` | Set by `kavach test` for each native test it runs (11.2): the fakes of 11.5 that test is given, as `Env` or `Clock`; not for setting by hand | 11.2 |
| `KAVACH_TEST_ENV` | the text of a `.env` file | Set by `kavach test` for each native test it runs whose environment is empty (11.8): the variables `--env` gives; not for setting by hand | 11.2 |
| `KAVACH_TEST_SEED` | a number | Set by `kavach test` for each native test it runs (11.2): the seed its random numbers are drawn from, as in the interpreter (11.5); not for setting by hand | 11.2 |
| `KAVACH_TEST_SCRIPT` | a file's path | Set by `kavach test` for each native test it runs (11.2): the file holding the window events, frames and tray clicks the test scripted (11.8); not for setting by hand | 11.2 |
| `KAVACH_TEST_APPROVALS` | answers `yes` or `no` split by `,`, in `[` and `]` | Set by `kavach test` for each native test it runs that scripts them (11.2): the test block's `approvals:` (11.8); not for setting by hand | 11.2 |
| `KAVACH_TEST_REAL_AI` | any value | Set by `kavach test --real-ai` for each native test it runs that says `with Ai = real` (11.8): its `ask`s reach the real model; not for setting by hand | 11.2 |
| `KAVACH_SHORT` | a command's name | Set by `--short` for the command it runs, so its errors are one line each; not for setting by hand | 13.14 |
| `KAVACH_WATCH_HELD` | a file's path | Set by `kavach run --watch` for the program it runs: the file the watch keeps locked, so the program ends when the watch does; not for setting by hand | 10.5 |
| `KAVACH_WATCH_READS` | a file's path | Set by `kavach run --watch` for the program it runs: where the program notes the files it reads, so a change to one runs it again; not for setting by hand | 10.5 |
| `KAVACH_HOT_AGAIN` | a file's path | Set by `kavach run --hot --native` for the program it runs: it runs hot, and writes there why it must run again; not for setting by hand | 10.5 |
| `KAVACH_PLUGIN_HOST` | a file's path | Where a program that loads plugins finds `kavach-plugin-host`, instead of beside itself (where `kavach build` puts it; `kavach run` looks beside `kavach`) | 8.10 |

For work on the compiler (they print what a pass did, or turn one off):

| Variable | What it does |
|---|---|
| `KAVACH_CLIF` | Prints the Cranelift code of each function |
| `KAVACH_LLVM_IR` | Prints the LLVM code before LLVM optimizes it, and why LLVM isn't used |
| `KAVACH_PASSES` | Which optimization passes of native code run, and which speedups made while lowering (each has a plain lowering with the same result): `all` (the default), `none`, or a comma-separated list read left to right, `-name` turning a pass off and `+name` on: `-sroa,-fuse`, `none,+inline`. The passes a program needs always run; `none` keeps `moves` too, which `-moves` turns off. A name that is no pass is a warning naming the passes. The list is in `compiler/passes/src/pass_set.rs` |
| `KAVACH_TIMES` | `1`: each stage of compiling prints its time to standard error as it ends, `time: check 41.2 ms`: `parse`, `resolve`, `check` and `rewrites` for every command that compiles, then `lowering`, `passes` and `codegen` for `kavach build` and `kavach run --native`, and `link` for `kavach build` |
| `KAVACH_SROA_ONLY` | Splits records only in the functions named (comma-separated) |
| `KAVACH_SROA_LOG` | Prints each record split |
| `KAVACH_FUSE_LOG` | Prints each pair of loops fused into one |
| `KAVACH_FUSE_SKELETON` | Prints `main`'s loops before and after fusing |
| `KAVACH_PAR_LOG` | Prints on standard error each `on cores` loop spread over the cores, and each with many rounds left on one core (4.9), and each pipeline with the forms it can be compiled in during a frame (14.24.1), when building; when running, a note when `[run] cores` or `KAVACH_CORES` asks for more cores than the machine has, each GPU device opened or skipped, each `map` split across GPUs (15.6), and each piece of work sent to a GPU (15.5) |
| `KAVACH_UNRECURSE_LOG` | Prints why a recursion did or didn't become a loop |
| `KAVACH_FUZZ_CASES` | How many cases the fuzz tests try |
| `KAVACH_ISOLATED` | `1` in a throwaway container: the runtime's tests may then free ports and add and remove users (14.25); they also need Docker's own `/.dockerenv`, so the setting alone changes nothing on a real machine |
| `KAVACH_TEST_END_CHILD` | Set by a runtime test for the copy of itself it starts, which panics with a thread-local holding a value, to check that a panic ends without running thread-local destructors; not for setting by hand |
| `KAVACH_TEST_PLUGIN_CHILD` | Set by a runtime test on Windows for the copy of itself it starts: `start <name>` or `hold <name>`, to check that plugin hosts are made one at a time in several programs (8.10); not for setting by hand |
| `KAVACH_COMMIT` | When the compiler is built: the commit `kavach --version` and built programs name (10.5), where git can't tell it |
