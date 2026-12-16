# Usage tests: how the tool works

**Status: partly built.** The commands that only read the cases are built: `check`, `index`, `gaps`, `find`, `show` and `map` ([tools/usage-corpus/](../../tools/usage-corpus/README.md)). `run` is built for one feature at a time, layout variants included (below); the cache, the blocked order, `failing` and `export` are planned. The cases in [tests/usage/](../../tests/usage/README.md) are written now and run as a whole before the 1.0 release ([decision 0189](../decisions/0189-usage-test-corpus.md)).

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

- `--after 1.2.0` writes only the cases new or changed since that version, and the IDs of those removed. The next version's dataset doesn't repeat the last one.
- The export is published with each release (decision 0189). Its license is the code's: Apache-2.0 OR MIT.
- A dataset card in [tests/usage/README.md](../../tests/usage/README.md) says what the fields mean and how cases are checked.

## Commands for people and AI

Every question has a command, so nobody has to read folders to find an answer (spec 13). Output is one line per fact, with no decoration. Built: `check`, `index`, `gaps`, `find`, `show`, `map`, `run`; the rest is planned.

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
| `kavach-usage-corpus rewrite <rule>` | Applies one rewrite to every case, for a language change that touches many |
| `kavach-usage-corpus export [--after V]` | The dataset |

## Scale

- About 2,000 items in 14 categories, with tables and matrices, is tens of thousands of cases. Most are made from a few hundred files, not stored one per file.
- A commit runs only the cases of the items it touches. The whole corpus runs once per round, with the other suites, and before every release.
- If `git status` or the repo check slows down on Windows with many files, people who don't work on the corpus can leave `tests/usage/` out with a sparse checkout.
