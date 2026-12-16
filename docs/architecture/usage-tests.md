# Usage tests: how the tool works

**Status: partly built.** The commands that only read the cases are built: `check`, `index`, `gaps`, `find`, `show`, `map` and `count` ([tools/usage-corpus/](../../tools/usage-corpus/README.md)). `run` is built for one feature at a time, layout variants included (below), and for [corpora outside this repository](#a-corpus-outside-this-repository), which `export` writes as a dataset; the cache, the blocked order, `failing` and this repository's `export` are planned. The cases in [tests/usage/](../../tests/usage/README.md) are written now and run as a whole before the 1.0 release ([decision 0189](../decisions/0189-usage-test-corpus.md)).

This page is for whoever builds the tool, `kavach-usage-corpus`. It is a tool for the Kavach repository only, not a command of `kavach`: developers who write programs in Kavach never need it, and their own tests are chapter 11's. Build it once with `cargo build -p kavach-usage-corpus`; it is `target/debug/kavach-usage-corpus`, run from anywhere inside the repository. How to write a case is in [tests/usage/format.md](../../tests/usage/format.md).

## What it is for

The usage tests check every way of using every item of the language and the standard library: keywords, operators, types, methods, functions. They serve two readers:

1. **The release.** Before a version ships, every case runs on both engines, and every case must pass.
2. **AI models.** Each case is a small, correct, checked program with a one-line description. The export is a public dataset that teaches models to write Kavach.

## The steps

```
 read           expand              run                 check              report
.kav     ─┐
.cases   ─┼─►  one program  ─►  interpreter  ─►  expect lines,  ─►  indexes, gaps,
.matrix  ─┘    per case         native code       checks, both        failures by cause,
               (+ layout         × run axes        engines agree       dataset export
                 variants)
```

## Reading and expanding

- **A `.kav` file** is one case. Its header is read as in [format.md](../../tests/usage/format.md#a-hand-written-case-kav).
- **`Main: app/start.kav`** (tables and matrices: `main = "app/start.kav"`) puts the case's code at that path of its project instead of `src/main.kav`, for a case whose `File: kavach.toml` sets `[layout]`. Every stage runs that file, and its lines count without the headers. `check` refuses a path that leaves the project.
- **A table** gives one case per row: the template with the row's values put in. `rows_from = "values"` reads the rows from `tests/usage/values.toml`.
- **A matrix** gives the combinations its `strength` asks for. The covering array is built by a fixed, seeded algorithm (in-parameter-order), so the same file always gives the same combinations on every machine. Bad values are placed one per combination, each with good values for every other axis.
- **A `range` axis**, `seed = { range = [0, 1000] }`, is the whole numbers 0 to 999, and the template takes the number as `{seed}`. It is made in full whatever the strength: the strength covers the other axes, and each combination of them, a bad value's too, is made once per number, named in its ID (`shape=box,seed=417`). So a matrix's size is the combinations its strength gives times the numbers. A combination is made when it is needed, never all of them at once.
- **Layout variants** are made from every positive case, not stored. The tool rewrites the code mechanically and checks that each variant prints the same as the original:

  | Variant | Change |
  |---|---|
  | `spaces` | Every space between tokens doubled, and a space added where one may go |
  | `lines` | Each argument list, list literal and dict literal broken over lines, with trailing commas |
  | `comments` | A comment after every line and a comment line before every statement |
  | `tight` | Spaces removed wherever the grammar allows |

  Once the spec settles whether source files may use CRLF line ends and tabs (an open question), `crlf` and `tabs` variants join them.

  A variant's ID is the case's ID and the variant: `int/abs/basic-positive-number~lines`. A case marked `layout` is not rewritten again.

- **Checks while reading.** The repo check runs these without building Kavach: every required header is there; `Category:` matches the file name; a `misuse` case has `Fix:`; the first column of a table is unique; two cases with the same code after `kavach fmt` are refused, across `tests/usage/` and `tests/conformance/`.

## Running

- **Every stage** runs every case ([format.md](../../tests/usage/format.md#stages-every-case-at-every-stage)): `kavach check`, the interpreter (`kavach run`), native code (`kavach build`, debug and `--release`), and `kavach test` where the case has tests or contracts. They must agree: the same errors at `check` as at `run`, the same output from both engines.
- **Run axes** run a matrix's combinations again under each value: `cores` sets `KAVACH_CORES`, `repeat` runs the same program again.
- **Each run is isolated** with its own time limit and memory limit. A case with `Needs:` runs only in a throwaway container with fakes, never against the host.
- **Results are cached** by the hash of the compiler's binary and the hash of the case's expanded program. When neither changed, the case isn't run again.
- **Order.** An item's `basic` cases run first. When one fails, the item's other cases are reported as blocked, not run.
- **Known bugs.** A case with `Known-bug:` must fail. When it passes, the run fails and says to remove the line, so the marker can't go stale. `Known-bug: native: <reason>` (or `interp:`) expects only that engine's stages to fail (`build` and `release`; `run`), and the other engine is checked as usual. A table or matrix says it with `known_bug_on` (a row's ID to engine, or one text), next to `known_bug` for the reason.

### `run`, as built

`kavach-usage-corpus run --spec 9.10,14.11 --find std.http <id or folder> --container-ok --jobs N --timeout S --kavach PATH --out DIR` runs the cases one feature names, never the whole corpus at once: a run with no `--spec`, `--find` or ID is refused. A maintainer chose this on 2026-12-10: the corpus runs per feature, on the build server, in throwaway containers.

- **Picking.** `--spec 14.11` picks every case whose `Spec:` names 14.11 or a section inside it (14.11.3). `--find` matches `Item:` and `Uses:` as `find` does. An ID or folder picks the cases under it. Tables give one case per row, matrices one per combination.
- **Stages.** A case runs in the stages `Stages:` names, or all: `check` (`kavach check --format json`: the errors' and warnings' codes and lines must be the marked ones; a case that compiles must have no unmarked warning), `run`, `build` and `release` (the same output, exit code, panic text and standard error; `release` is skipped while `kavach build --help` has no `--release`, and must refuse a case with a warning unless `[build.release]` allows warnings, spec 12.7), `fmt` (`--check`; not for `layout` cases, nor where a marked error is one the parser finds, so `fmt` can't read the file), `fix` (when the case has `Fix:` and a fix marked `safe` is offered: the file then holds the `Fix:` lines), and `test` (`expect test`, or must pass when the case has tests, examples or contracts). A case that must not compile is only checked, formatted and fixed. A case with `Command:` runs its commands instead, and the `expect` lines and `Expect-file:` check the last.
- **Filters.** `Only:` skips a case on other systems and the stages of the other engine. `Needs:` skips a case unless `--container-ok` says this is a throwaway container. A matrix's `[run]` axes run each program once per core count (`KAVACH_CORES`; `all` leaves it unset) and `repeat` times.
- **Results.** Each case is `PASS`, `FAIL`, `KNOWN` (a `Known-bug:` case that fails, as it should), `STALE` (a `Known-bug:` case that passes) or `SKIPPED`, with the reason. Standard output lists the failures and stale marks and the counts; `--out` (default `target/usage`) gets `report.txt`, every case, and `run.json`. The exit code is 1 when a case failed or a mark is stale.
- **Layout variants.** `--layouts` also runs each positive case's variants when its own run passes (not `layout` cases, nor cases whose `expect stderr` names lines, nor cases whose `kavach.toml` sets `[limits]`, as a variant has more lines), each as a stage `layout~<variant>`: `spaces`, `lines`, `lines-bare` (no trailing commas), `open-close` (the items on one line of their own, the closing bracket on its own line), `params` (definitions only, each parameter with its default on its own line, the return type after the `)`), `nested` (`lines` inside each item too), `comments` and `tight`. Each must print what the case prints, and `kavach fmt` must accept it, changing at most its indentation and blank lines. The request was that `kavach fmt` turn each variant back into the case, as the table above says, but spec [12.7](../spec/12-maintainability.md#127-one-way-to-write-it) has fmt set only the layout of lines, never what is on them, so it can't join lines or change the spaces inside one; a maintainer kept 12.7 and this check (2026-12-10). The rewrite is lexical: only the space between tokens changes, so brackets holding only type names stay. A maintainer asked for the four new variants on 2026-12-10, per feature, never across the corpus.
- **Isolation.** Each case gets a new folder, and none of Kavach's environment variables from the runner's own, but `KAVACH_GPU` (a container's software GPU), and not that either when the case's `kavach.toml` sets `[run] gpu`; each program a time limit (`--timeout`, 60 s; builds four times that) and, on Linux and macOS, a process group that is ended with it.

## A corpus outside this repository

`--root <folder>` before any command reads another repository's corpus in this format: a library's, or an engine's. The tool only reads there. `check`, `find`, `show`, `count`, `run` and `export` take it; `index`, `gaps` and `map` read Kavach's own spec or write into the corpus, so they don't.

The folder has a `corpus.toml`, a `project.toml`, or both:

```toml
# corpus.toml: every table is optional
schema = 1
name = "shop"

[dependencies]           # every case's project gets these
prices = { path = "packages/prices", can = ["Net"] }

[modules]                # helper files copied into every case's src/
from = ["tests/helpers"]
skip = ["README.md"]

[values]                 # values files read besides the corpus's values.toml
also = ["../shared/values.toml"]

[c]                      # folders with the C libraries of `Needs: c`
libs = ["third_party/lib"]

[output]
root = "/data/shop-corpus"
shard_lines = 100000     # the most lines in one file (this is the default)
min_free_gb = 50         # what a run leaves free on that disk (the default)

[split]
eval_below = 26          # `eval` when the first byte of the ID's hash is below it
```

- **Paths** start from the repository: the folder that holds the corpus's `tests` folder. An absolute path stays, and `--map FROM=TO` (as often as needed) changes the start of one on a machine where it is elsewhere: `--map D:/Projects=/srv/projects`. `--output <folder>` is used instead of `[output] root`. A key the tool doesn't know is an error.
- **`project.toml`** is the `kavach.toml` of every case that gives none of its own. A case's own `File: kavach.toml` replaces it. `[dependencies]` of `corpus.toml` are added to either, unless it names them itself, as tables at its end, so its lines keep their numbers.
- **Every case is a project** then, the case as `src/main.kav`, without its headers.
- **`{repo}`** is the repository's path, in `project.toml` and in every `File:` (a table's `files` too).
- **`Fixture: <name>`** (tables and matrices: `fixtures = ["<name>"]`) copies `fixtures/<name>.kav` into the case's `src/`. A fixture is plain Kavach and never a case. This repository's corpus may use them too. A case seldom uses all of a fixture or a module, so warnings in them are not the case's, and the case's release build allows warnings (`[build.release]`, spec 12.7), unless it marks a warning of its own or sets this itself.
- **Values** with a `name` are named by it, and their other keys are their fields: `{mass.kg}`.
- **No cases** are read from `fixtures/`, from `[modules]` folders, or from a folder with a `kavach.toml` of its own (a support package).
- **`check`** takes any `Spec:` and `Since:`, and the categories the corpus's `format.md` adds: the names that start a row of a table headed `Category`.

### Running one

`run --root <folder>` has these options besides `run`'s:

| Option | Does |
|---|---|
| `--seeds N` | Only the first N numbers of each `range` axis (this repository's corpus takes it too, and `--stages check,run`) |
| `--sample N` | At most N cases, spread over the files; with nothing named, over the whole corpus |
| `--reference` | This is the machine `budget_ms` is written for: `within-budget` is checked. Use `--jobs 1` with it |
| `--output <folder>`, `--map FROM=TO` | Above |

- **The output folder** is the tool's own: a file `.kavach-usage-corpus` marks it and is locked while a run uses it. A folder with other files in it is refused and never cleaned, and so is one inside a repository or on drive C:.
- **Memory** doesn't grow with the corpus. A case is made when a worker takes it, and forgotten when its lines are written.
- **A stopped run goes on.** `progress/` has a file per case file, with a line per case that ended. The same command skips those. They run again when the case file, the corpus's settings, values or fixtures, the code of a package it depends on, or `kavach` changed.
- **The disk.** A run doesn't start when what it would write (`count`) would leave less than `min_free_gb` free, and stops when the space gets that low.
- **Isolation.** Each case has its own folder under `work/`, removed after it, with the temporary files of its programs. A program is stopped at its time limit, or when it printed 256 MB.

| Output | One line per |
|---|---|
| `results/<xx>/0000.jsonl` | case that ran: `id`, `file`, `status`, `stages`, `reason`, `ms`. `<xx>` is the first byte of the SHA-256 of the ID, so 256 folders; the next file starts after `shard_lines`. A case that ran again has two lines: the last counts |
| `traces/<xx>/0000.jsonl` | passing case that printed `trace` lines: `id`, `split`, `trace` |
| `hashes/<xx>/0000.jsonl` | case that checks `same-on-every-machine`: `id`, `hash`, `machine` |
| `dataset/<xx>/0000.jsonl` | case, written by `export` |
| `report.txt`, `run.json` | case of the last run that didn't pass; its counts, machine, cores and time |

### Traces and hashes

In these corpora two kinds of printed lines are not part of `expect output`, unless the case expects that very line:

- **`trace <tick> <id> <values…>`** is kept for the dataset. `Trace: 10` (`trace = "10"`) keeps the ticks that 10 divides, `Trace: off` none; without it, all are kept.
- **A hash line**, `<name> Bytes(<16 hex digits>)`, is what two checks compare.

| `check` | Passes when |
|---|---|
| `same-twice` | The program, which runs its scene twice, prints each name's hash lines the same in the first half as in the second (one that compared the two itself prints one), and a second run of the program prints them again |
| `same-on-every-machine` | Every engine on this machine printed the same hash lines. Then copy each machine's output folder, or its `hashes/`, to one place: `kavach-usage-corpus machines <folder> <folder>…` names each case whose hashes differ |
| `within-budget` | The program ended within `budget_ms`, measured on its own: the quickest run of the release build, else of the debug build, else of the interpreter or `kavach test`, whose time holds the compiler's. Skipped without `--reference` |

`Ticks:` (`ticks`) is how many ticks a case runs, for `count`.

**`Needs: c`** says a case calls C, so it runs only in native code: in `check`, `build` and `release`, and `test` when it expects one, as `kavach test` builds a test that reaches C. Without `[c] libs` it is skipped, unless `--stages` asks only for stages that don't link. Like every `Needs:`, it runs only with `--container-ok`.

### `count`

`kavach-usage-corpus [--root <folder>] count [<id or folder>…]` gives each file's, each group's and all cases' number, the time they take on one core, and the disk space a run fills, before anything runs; then the time with `--jobs N` and the size `export` would write. The time of a group that ran before, with `--root`, is the average its cases took, so a run with `--sample 200` first gives a good number. Without one it is a guess, from each stage's cost for a small case and, for each run of the program, its `budget_ms` or its `ticks`: a case that uses a big package takes many times that.

## Reports

### Failures, grouped by cause

```
$ kavach-usage-corpus failing
318 cases, 3 causes
[1] 312  panic "index out of range"  native only
         first: list/shapes#bind=const,elem=Int8,fill=many
[2]   5  output: int/convert#UInt64-Float32  spec 2.1
         want 1.8446744e19
         got  1.8446745e19
[3]   1  known-bug passes: string/split/edges-empty-text, remove Known-bug: #123
```

A cause is the kind of difference (output, panic, compile error, hang) with its message, and the engine. Every case with the same cause is one group, shown with its first case and the first line that differs. Nothing else is printed.

### Indexes

`kavach-usage-corpus index` writes the README tables at three levels, and the views:

| File | Holds |
|---|---|
| `tests/usage/README.md` | One row per group: items, cases, positive, negative, failure, coverage, known bugs |
| `<group>/README.md` | One row per dimension table and per item: cases by kind, what is missing |
| `<group>/<item>/README.md` | One row per case: category, kind, `About` |
| `tests/usage/views/by-spec.md` | Spec section to cases |
| `tests/usage/views/by-version.md` | Per version: cases added and changed |
| `tests/usage/views/gaps.md` | Items missing a required category, an item with no negative case, limits the spec doesn't give |
| `tests/usage/views/known-bugs.md` | Each known-bug case with its link |

A table or matrix is one row in an index, with its counts, never one row per case, so no index passes 500 lines. The repo check fails when an index is out of date. The hand-written paragraph at the top of an item's README is kept; the tables below it are replaced.

Run results are not written into the indexes: they would change thousands of lines on every run. `kavach-usage-corpus report` writes them to `target/usage/`. At each release, a short summary is committed: `tests/usage/releases/<version>.md`, with the pass counts by engine and system, and the failures.

## The item catalog and coverage

- **The catalog** is the list of every item, made from the compiler: the checker's built-in methods and stdlib signatures, the keywords and the operators of the grammar. Each item has an ID, a kind, a signature, a spec section, the version it came in, and whether it is stable or experimental (spec [12.8](../spec/12-maintainability.md#128-stable-and-experimental-features), [decision 0190](../decisions/0190-stable-and-experimental-features.md)).
- **Required coverage** depends on the kind:

  | Kind | Required |
  |---|---|
  | method, function | `basic`, `inputs`, `nest`, `chain`, `edges`, `misuse`, `stages` |
  | keyword, statement | `basic`, `forms`, `places`, `mix`, `misuse`, `stages` |
  | operator | `basic`, `types`, `nest`, `edges`, `misuse`, `stages` |
  | type family | the dimensions `limits`, `literals`, `declare`, `convert`, `ops`; collections also `shapes` |

  An experimental item needs every category too (a maintainer's choice, 2026-12-10).
- **`needs-spec`.** A limit or a result the spec doesn't give (the largest number of parameters, a type's range as constants) is listed in `gaps.md` as `needs-spec`, with the chapter's open question. It is never guessed.
- **Code coverage.** Once a release run has passed, the compiler is run over the corpus with coverage on. Compiler code no case reaches becomes the next list of cases to write.

## Versions

- **`Since:`** is stamped when a case is added: the version in the workspace's `Cargo.toml`. Cases written before 1.0 are stamped `1.0.0`. The check refuses a new case without it and a changed `Since:`.
- **`Changed:`** is added when a case's code or result changes. The check compares each case with the last release tag: a changed result without a `Changed:` line for the version being made is refused.
- **After 1.0, a changed result is a breaking change.** In a minor or patch version the check refuses it. Only a new edition may change what an existing case prints, unless the old result was wrong (spec [10.8](../spec/10-modules-and-packages/08-editions.md)). The list of changed cases goes into the release notes: it is exactly the user code the release breaks.
- **Old versions** are kept on release branches, `release/1.x`, not in folders. Each branch has its own `tests/usage/` and runs it. A fix lands on `main` and is copied to each supported branch with its cases.
- **What works from which version.** A case's `works_from` is the highest `Since` of its item and every item in `Uses:`, from the catalog.

## The dataset export

`kavach-usage-corpus export` writes one JSON line per case, including every table row, matrix combination and layout variant:

| Field | Holds |
|---|---|
| `schema` | The format version |
| `id` | The case's ID |
| `item`, `category`, `uses` | What it covers |
| `about` | The plain sentence: the prompt |
| `code` | The whole program |
| `valid` | `false` for `misuse` cases: wrong code, never to be learned as right |
| `fix` | The corrected code of a `misuse` case, with the error's code: a mistake, its error and its fix |
| `expect`, `actual` | The expected result, and what each engine gave |
| `kind` | positive, negative, failure or warning |
| `since`, `changed`, `works_from`, `deprecated` | Version facts |
| `source` | human, ai or ai-reviewed |
| `derived` | `true` for layout variants: not the standard style |
| `split` | `train` or `eval`: about one case in ten is `eval`, chosen by a hash of the ID, so a case stays in the same split in every version |
| `kavach` | The version and commit that ran it |

- **Built so far:** `export --root <folder>`, with every field a case itself gives: `schema`, `id`, `split`, `item`, `category`, `uses`, `about`, `spec`, `since`, `changed`, `deprecated`, `source`, `needs`, `known_bug`, `code`, `files`, `kind`, `valid`, `fix` (each file's text) with the mistake's `codes`, and `expect`. What a run gave is in `results/` and `traces/`, by the same ID and in the same shard. `works_from`, `derived` and `kavach` are planned, and so is `--after`.
- `--after 1.2.0` writes only the cases new or changed since that version, and the IDs of those removed. The next version's dataset doesn't repeat the last one.
- The export is published with each release (decision 0189). Its license is the code's: Apache-2.0 OR MIT.
- A dataset card in [tests/usage/README.md](../../tests/usage/README.md) says what the fields mean and how cases are checked.

## Commands for people and AI

Every question has a command, so nobody has to read folders to find an answer (spec 13). Output is one line per fact, with no decoration. Built: `check`, `index`, `gaps`, `find`, `show`, `map`, `count`, `run`, `machines`, and `export` with `--root`; the rest is planned.

| Command | Answers |
|---|---|
| `kavach-usage-corpus gaps [spec \| group/item]` | What is missing: categories, dimensions, negative cases, `needs-spec`. Then, or alone with `spec`: each spec section no case cites (unless the corpus README's table "Spec sections with no cases" gives a reason), each standard-library function no case calls, and each type parameter (`Int<bits: …>`, `List<max: …>`, `Channel<T>(capacity: …)`) no case gives its type. Each round that adds to the spec runs it |
| `kavach-usage-corpus failing` | Failures grouped by cause (above) |
| `kavach-usage-corpus run [--spec N.N,…] [--find <item>] [<id or folder>…] [--container-ok]` | Runs those cases only ([as built](#run-as-built)); planned: `--failed` runs only the last failures |
| `kavach-usage-corpus show <id>` | One case, or one table row or matrix combination expanded; a table alone lists its row IDs. A matrix alone shows as written |
| `kavach-usage-corpus find <item>` / `find "<Header>: <value>"` | Every case whose `Item:` or `Uses:` names the item or something inside it (`std.fs` finds `std.fs.read`); or whose header holds the value (`Needs: net`; `Known-bug:` alone means the header is there). A table whose rows all match is one line with its row count |
| `kavach-usage-corpus affected <spec section \| item>` | The cases a change there affects |
| `kavach-usage-corpus new <group/item> <category>` | A new case file with its headers filled in |
| `kavach-usage-corpus check` | The format checks, one `path: problem` line each; exit code 1 when any. (Planned: `--fix` stamps `Since:` and fills missing headers) |
| `kavach-usage-corpus index [--check]` | Writes the generated indexes: `syntax/README.md` and the Groups table of `tests/usage/README.md`. `--check` only reports them out of date. (Planned: the views, which need the item catalog) |
| `kavach-usage-corpus map` | JSON for the docs site: each spec section, in spec order, with the cases that cite it, as `{path, file, line, item, category, about, kind}`. `path` is the case ID, `file` the repo-relative file, `line` where the case or row starts |
| `kavach-usage-corpus count [<id or folder>…]` | How many cases, how long and how much disk ([as built](#count)) |
| `kavach-usage-corpus machines <folder> <folder>…` | Which cases gave other hashes on another machine ([as built](#traces-and-hashes)) |
| `kavach-usage-corpus rewrite <rule>` | Applies one rewrite to every case, for a language change that touches many |
| `kavach-usage-corpus export [--after V]` | The dataset |

## Scale

- About 2,000 items in 14 categories, with tables and matrices, is tens of thousands of cases. Most are made from a few hundred files, not stored one per file.
- A commit runs only the cases of the items it touches. The whole corpus runs once per round, with the other suites, and before every release.
- If `git status` or the repo check slows down on Windows with many files, people who don't work on the corpus can leave `tests/usage/` out with a sparse checkout.
