# 13.14 Run a part and read what it gives

An assistant that changed one function needs its answer, not the whole program's. Three things keep that small: running only a part, a short answer, and the whole output kept for later.

**`kavach eval "<expression>"`** works out one expression (10.9). In a project it sees the project's modules, named as places are (13.13), with no `use`:

```
$ kavach eval "cart.total([1, 2])"
30
```

- **A module** is written as short as it is clear: `cart` for `shop.cart`. A module of the standard library needs no `use` either: `kavach eval "json.stringify([1, 2])"`. A module of the project wins over one of the standard library.
- **`--in <module>`** works it out as if it were written in that module: its private names and what it `use`s are there. `kavach eval --in shop.cart "add_tax(100)"`.
- **What can fail** is written with `try`, or handled: `kavach eval "try orders.read(\"a.json\")"`. An error that comes out is printed, with exit code 1.
- **It runs for real,** as `kavach run` does: a call that writes a file writes it. Only the errors of the program are shown, no warnings.

**`kavach test <place>`** runs the tests of one part, named as in 13.13:

| Place | Runs |
|---|---|
| `orders.total_paid`, `Order.label` | That function's examples, found cases and generated tests, as `--fn` does |
| `orders`, `src/orders.kav` | The module's, as 11.9 says |
| `orders.test:14` | The `test` block that line is in, as `--test` does; for a line of a function, that function's |

**`--short`** gives a short answer from `run`, `test`, `check` and `eval`, and keeps the whole output. It goes anywhere in the command line, as in `kavach test orders --short`; for `run` before the file, as what follows it is for the program.

- **Errors are one line each,** with no excerpt: `src/orders.kav:12 unknown-name: …`, at most 20, then how many more there are. Only `check` lists warnings; without an error its last line is `ok`.
- **`test`** prints what failed, then the line with the numbers. What passed is left out, and so are the ways to fix a crash, which `kavach fix <file>:<line>` shows (11.10).
- **`run` and `eval`** print up to 40 lines whole. Of more, the first 10 and the last 20, and between them how many were left out. A line longer than 400 characters is cut, and says how long it is.
- **The exit code** is the last line when it isn't 0: `exit code 1`.
- **A program that goes on** is stopped after 30 seconds, or after `--limit <seconds>`, with everything it started, and the exit code is 124. Nothing can be typed into it: its standard input is empty.

```
$ kavach run --short
starting
… 1204 lines left out: kavach output 11-1214
done
```

**`kavach output`** reads the whole output of the last `--short` command again, without running anything:

| Command | Prints |
|---|---|
| `kavach output` | The short answer again |
| `kavach output 40-80` | Those lines, from 1 |
| `kavach output --find "timeout"` | Each line with that text, after its number, at most 100 |

It is kept in `.kavach/output.txt`, in the project or, in no project, in the current folder; the next `--short` command replaces it. When that command was stopped before it ended, the answer says so.

**Short forms:** `kv x`, `t`, `c` and `v` are `run`, `test`, `check` and `eval` with `--short`, and `kv p` is `output`.
