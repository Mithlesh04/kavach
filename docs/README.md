# Kavach Documentation

## Reading order

| # | Document | Read it to learn |
|---|---|---|
| 1 | [vision/vision.md](vision/vision.md) | The problem, who Kavach is for, how it gets adopted |
| 2 | [vision/roadmap.md](vision/roadmap.md) | What gets built, in what order |
| 3 | [vision/platform.md](vision/platform.md) | The native platform: files, networking, GPU, UI, and when each arrives |
| 4 | [vision/todo.md](vision/todo.md) | Everything still to build, in the order it will be done |
| 5 | [vision/language-design-research.md](vision/language-design-research.md) | What new languages must get right (research, 2026), and how Kavach measures up |
| 6 | [vision/developer-needs.md](vision/developer-needs.md) | What developers want and need in a language (research, 2026), and what it means for Kavach |
| 7 | [vision/bug-classes.md](vision/bug-classes.md) | The critical bug classes of other languages (research, 2026): which Kavach rules out, which still need a rule |
| 8 | [vision/classic-mistakes.md](vision/classic-mistakes.md) | The everyday correctness traps of other languages (`0.1 + 0.2`, `NaN`, text, time): what Kavach does about each |
| 9 | [vision/startup-needs.md](vision/startup-needs.md) | What tech startups need (research, 2026), and which products and wedges Kavach should lead with |
| 10 | [spec/](spec/README.md) | How the language works (source of truth) |
| 11 | [architecture/overview.md](architecture/overview.md) | How the compiler and runtime are built |
| 12 | [architecture/repo-structure.md](architecture/repo-structure.md) | Where every file goes, and the rules for adding folders |
| 13 | [architecture/hash-maps.md](architecture/hash-maps.md) | How maps and sets are stored and hashed, and the research behind it |
| 14 | [architecture/gpu.md](architecture/gpu.md) | What makes GPU programming hard, how others ease it, and how Kavach runs `gpu fn` through `wgpu` |
| 15 | [architecture/flat-lists.md](architecture/flat-lists.md) | How lists of plain records and of text keep their contents inline, like C++'s `vector<Point>` and `std::string` |
| 16 | [architecture/windows-setup.md](architecture/windows-setup.md) | How to set up a Windows machine to run the tests and benchmarks |
| 17 | [architecture/tasks-on-all-cores.md](architecture/tasks-on-all-cores.md) | The proposal for running tasks on all cores: what stays in order, and how to build it |
| 18 | [architecture/crashes-and-restarts.md](architecture/crashes-and-restarts.md) | What happens when a program crashes or is killed, the machine restarts or sleeps, or the clock or time zone changes: every case and its status |
| 19 | [architecture/unsafe-audit.md](architecture/unsafe-audit.md) | Every `unsafe` block in the Rust code checked: likely bugs, weak safety arguments, and what is fixed |
| 20 | [architecture/compiler-review.md](architecture/compiler-review.md) | The compiler's stages reviewed: boundaries, what the interpreter and native code do twice, error recovery, caching, the passes, and the rewrites worth a decision record |
| 21 | [architecture/checker-review.md](architecture/checker-review.md) | The type checker's soundness reviewed: programs it accepts but should refuse, their three root causes, the fix order, and a fuzzer |
| 22 | [architecture/type-rules.md](architecture/type-rules.md) | The type checker's rules for "a value fits here": each pair of types, its spec section and the one function that decides it, and which checks each way a value moves gets |
| 23 | [architecture/tooling-review.md](architecture/tooling-review.md) | Kavach's tools reviewed: the command line, the language server and editor, formatter, test runner, packages, audit, AI tools, and the missing debugger and profiler |
| 24 | [architecture/optimizer-review.md](architecture/optimizer-review.md) | What native code still does that it could prove unneeded: inlining, reference counts, checks, vectorization, size and CPU targets, ranked |
| 25 | [architecture/memcheck.md](architecture/memcheck.md) | The native runtime run under AddressSanitizer, Valgrind, ThreadSanitizer and Miri: how to run them, what they found and fixed, and what is left |
| 26 | [architecture/gpu-buffers-options.md](architecture/gpu-buffers-options.md) | Options for a maintainer for the game engine's GPU asks: buffers, atomics, compute kernels and kept vertex data, with a recommendation each |
| 27 | [architecture/usage-tests.md](architecture/usage-tests.md) | How the usage tests are read, expanded, run, indexed and exported as a dataset (planned) |
| 28 | [architecture/game-engine-split.md](architecture/game-engine-split.md) | What Kavach holds for games and what the game engine holds: each game feature's layer, and what is missing |
| 29 | [decisions/](decisions/README.md) | Why big decisions were made |

## Folders

```
docs/
├── vision/          why Kavach exists and where it is going
├── spec/            the language specification, one chapter per file
├── architecture/    how the implementation is organized
└── decisions/       decision records (one file per decision)
```

A user guide (`docs/guide/`) will be added once the Phase 1 compiler runs. Until then, the [examples](../examples/README.md) are the best introduction.
