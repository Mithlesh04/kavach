# `kavach run`, version against version

How fast `kavach run` runs a program, in one release against the one before. It measures the interpreter, not built programs: `kavach build` makes native code, which the other suites measure.

```
CPUS=0-3 RUNS=5 sh benchmarks/run/compare.sh path/to/old/kavach path/to/new/kavach
```

[compare.sh](compare.sh) runs smaller copies of the other suites' programs, as the full sizes are for native code. The versions take turns, so a busy moment hits both.

## 1.0.4 against 1.1.0

Measured 2026-12-30 with the released 1.0.4 (commit 22675fd52b) and the 1.1.0 package (commit d6d063a231), on a Linux server: AMD EPYC 7452, 32 cores, 64 threads, Ubuntu 22.04 in a container. Both on the same 4 cores, best of 5. Each time is the whole program's, with starting `kavach` and checking the program in it.

| Program | 1.0.4 s | 1.1.0 s | Faster | What it does |
|---|---|---|---|---|
| `alloc` | 0.86 | 0.23 | 3.7× | Short-lived values made and let go |
| `branches` | 2.92 | 0.76 | 3.8× | A loop that branches |
| `builderchain` | 5.79 | 1.46 | 4.0× | A record built through five chained method calls |
| `callbacks` | 1.97 | 0.70 | 2.8× | A function value called in a loop |
| `closures` | 1.89 | 0.91 | 2.1× | Closures that hold values |
| `copies` | 2.73 | 0.82 | 3.4× | Copies of a record |
| `datachain` | 0.72 | 0.39 | 1.9× | `map`, `filter`, `map` and `sum` over a list |
| `fib` | 0.68 | 0.24 | 2.9× | Recursive calls |
| `floats` | 2.39 | 0.74 | 3.2× | Float arithmetic |
| `frame` | 3.94 | 1.45 | 2.7× | One frame of a UI, from [ui/](../ui/README.md) |
| `lists` | 1.43 | 0.52 | 2.8× | A list made and summed |
| `maps` | 0.44 | 0.23 | 1.9× | A map filled and read |
| `matrix` | 0.61 | 0.20 | 3.1× | A matrix product written as loops |
| `mixed` | 4.21 | 1.26 | 3.4× | Records, lists, methods and closures together ([mixed.kav](mixed.kav)) |
| `nestedchain` | 0.28 | 0.16 | 1.8× | Chains inside a chain |
| `records` | 3.04 | 0.89 | 3.4× | A million records made in a list, then read |
| `sort` | 0.55 | 0.27 | 2.0× | A list sorted |
| `stacks` | 0.65 | 0.28 | 2.3× | Deep call stacks |
| `text` | 0.30 | 0.17 | 1.8× | Text joined, split and counted |
| UI app | 44.76 | 8.49 | 5.3× | An app built on a UI framework, drawing its window three times on the CPU |

What made the difference: [interp-closures.md](../../docs/architecture/interp-closures.md).

The UI app isn't in `compare.sh`: it uses a UI framework that has its own repository.

## Building the UI app

`kavach build` of the same app, best of 3, on all 64 threads of the server. A program of 100,000 lines of generated code or more is built in parts at the same time ([decision 0319](../../docs/decisions/0319-a-large-program-built-in-parts.md)), so fewer cores gain less, and smaller programs gain nothing.

| Program | 1.0.4 s | 1.1.0 s | Faster |
|---|---|---|---|
| UI app | 36.99 | 7.69 | 4.8× |
