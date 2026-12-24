# Usage tests: file formats

How to write a usage test. The folder overview and the index are in [README.md](README.md). How the tool reads, runs and exports these files is in [docs/architecture/usage-tests.md](../../docs/architecture/usage-tests.md). Why we have them is in [decision 0189](../../docs/decisions/0189-usage-test-corpus.md).

## Where a test goes

```
tests/usage/<group>/<item>/<category>-<variant>.kav     a hand-written case
tests/usage/<group>/<dimension>.cases.toml              a table: one row per case
tests/usage/<group>/<dimension>.matrix.toml             a matrix: axes, the cases are made from them
tests/usage/<group>/<dimension>-<variant>.kav           a hand-written case of a type's dimension
tests/usage/<group>/<item>/<category>[-<variant>].cases.toml   a table for one item
tests/usage/<group>/<item>/<category>[-<variant>].matrix.toml  a matrix for one item
```

| Group | Holds | Examples |
|---|---|---|
| `syntax` | Keywords and statements, one folder each | `syntax/let/`, `syntax/fn/`, `syntax/spawn/` |
| `operators` | Operators, one folder each | `operators/plus/`, `operators/compare/` |
| One folder per type family | The type's dimension tables at the top, and a folder per method | `int/limits.cases.toml`, `string/split/` |
| `std-<module>` | One stdlib module, a folder per function | `std-text/`, `std-fs/read/` |
| `kavach-toml` | Every setting of `kavach.toml` and every environment variable, a folder per section | `kavach-toml/run/` |
| `kavach-cli` | Every `kavach` command and option (10.5), a folder per command, with `Command:` | `kavach-cli/fmt/` |
| `habits` | What people used to other languages write, refused with the `not-kavach` code (13.6), each with its `Fix:`. A folder per language. | `habits/python/` |

- **The folder names only the subject.** Every other thing a case touches (the types inside, `const`, a loop) goes in its `Uses:` header, never in more folders. The tree stays four levels deep, however many things a case combines.
- **A case that mixes types goes under its outermost one**: `{String: [Int8]}` is in `dict/`.
- **The path is the case's ID**, without the extension: `int/abs/edges-min-value`. Never rename it.
- **Folder names** are the item's name in `kebab-case`: the method `to_list` is the folder `to-list`, the module `std.fs` the group `std-fs`. The `Item:` header keeps the name as code writes it: `list.to_list`, `std.fs.read`.
- **File names** are lowercase `kebab-case`. The first word is the category or dimension, and the rest says how the item is used, not what it gives: `chain-then-join`, not `test3` or `returns-abc`.

## Categories: for things you call or write

Every item that is called or written as syntax gets cases in these categories, in this order. An item's README marks a category that can't apply as `n/a`, with the reason.

| Category | It asks | For `split` |
|---|---|---|
| `basic` | The simplest correct use. Every item has one. | `"a,b".split(",")` |
| `forms` | Every way to write or declare the same thing | named argument, method form and function form |
| `layout` | Spaces, line breaks, comments, trailing commas | arguments on several lines. Mostly made by the tool from other cases. Write one by hand only when a line break changes the meaning. |
| `inputs` | What is passed: literal, variable, expression, call result, default | `s.split(sep)`, `s.split(pick())` |
| `types` | Each type it takes or gives, generics | a user's type, an optional |
| `nest` | Used inside another call or expression | `s.split(",").len()` |
| `chain` | Its result feeds the next call | `s.split(",").map(trim).join(";")` |
| `places` | Where it may appear: module constant, function, loop, lambda, `match` arm, task, agent, contract, `test` | inside a `spawn` |
| `mix` | Together with another feature, named in `Uses:` | in a `for` loop with `match` |
| `edges` | Edge values: empty, one, zero, largest, smallest, Unicode, huge | `"".split(",")` |
| `misuse` | Wrong code, refused when compiling or as an error value | an `Int` separator |
| `fails` | Correct code that fails while running, as the spec says: a panic, an error value | an index past the end |
| `recipes` | A small real task, written as a developer would | read one CSV line |
| `stages` | The same use when its values are known while compiling, and when they are only known while running; and what `check`, `build` and `test` do with it (below) | `const small: Int8 = 300` is a compile error (2.1: a literal must fit its type); `Int8(n)` with `n = 300` worked out while running is a panic |

## Dimensions: for things you store

Every type family gets tables in these dimensions, at the top of its folder.

| Dimension | Covers | For the `Int` family |
|---|---|---|
| `limits` | Smallest, largest, one past each, zero; `-0.0`, `inf`, `nan` for floats; empty and full for collections | `Int8` holds -128 to 127 |
| `literals` | Every way to write a value | `255`, `0xff`, `0o377`, `0b1111_1111`, `1_000` |
| `declare` | `let` and `const`, with and without the type, every spelling of the type, conversion | `const a: Int8 = 5`, `Int<bits: 8>`, `Int8(x)` |
| `convert` | To and from every other type | every number type to every other |
| `ops` | Operators on the type, overflow included | `x + 1` past the largest |
| `shapes` | Collections only: item types, nesting, limits, how full | `{String: [Int8]<max: 2>}` |

## Stages: every case, at every stage

A program meets Kavach at several stages. Every case goes through every one of them, so one case checks them all, and they must agree:

| Stage | Command | What must hold |
|---|---|---|
| check | `kavach check` | A case that must not compile gets its errors here, with the same codes and lines. A case that compiles gets no error and no unmarked warning. |
| run | `kavach run` (the interpreter) | The expected output, exit code, panic and standard error |
| build | `kavach build`, then the program it makes | The same as `run`, from native code |
| release | `kavach build --release`, then the program | The same as `run`. Not built yet (10.5): until it is, this stage is skipped. |
| fmt | `kavach fmt --check` | Every case is already formatted, except `layout` cases and layout variants: `kavach fmt` turns each of those into the case it was made from. |
| fix | `kavach fix` | A case whose error or warning carries a fix marked `safe` (13.6, 12.7): `kavach fix` turns the code into its `Fix:` code exactly. |
| test | `kavach test` | For a case with `example`, contracts, `test` blocks or `expect test`: the generated and written tests give the expected result. A case with none has nothing to test. |

- Every case runs on Windows, Linux and macOS, unless `Only:` names some. The release run covers all three.
- One case may hold `expect` lines for different stages: `expect output` for `run` and `build`, and `expect test fail` for `test`, when generated values break what one plain run doesn't.
- `Stages:` names the stages a case runs in, when the spec says something holds only at some: `Stages: build, release` for what only native programs do. Without it, a case runs in all.
- A case with only `test` blocks has no program to run, so `run`, `build` and `release` are skipped for it.
- A `stages` case shows the place where the stage changes the result. Typical pairs:
  - A value known while compiling (a literal, a constant: decision 0043) versus the same value worked out while running. A literal that doesn't fit is a compile error (2.1); a value worked out that doesn't fit is a panic (5.6).
  - A call the compiler can see will always fail (7.7) is a compile error, and the same call with a value from outside is a panic or an error.
  - What `build` does that `run` doesn't: embedded files read at build time (10.16), C sources (10.7), settings in `[build]`.
  - What `kavach test` finds that `run` doesn't: a contract broken by a generated value (chapter 11).

## What a case checks: its kind

The kind is worked out from the `expect` lines; it is never written.

| Kind | Meaning | Comes from |
|---|---|---|
| positive | Correct code that runs and gives the right output | `expect output`, exit 0, `expect test pass` |
| negative | Wrong code the compiler refuses | `expect compile error` |
| failure | Correct code that fails while running, as the spec says | `expect panic`, `expect exit: N` with N not 0, an error value printed, `expect test fail` |
| warning | Compiles with a warning, then runs | `expect warning` |

Every item needs at least one positive case and one negative or failure case. An experimental item (spec [12.8](../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)) is covered like any other, in every category; its cases are rewritten when it changes (a maintainer's choice, 2026-12-10).

## A hand-written case: `.kav`

```kavach
// Item: string.split
// Category: chain
// About: The parts from split can be trimmed and joined again in one chain.
// Spec: 14.2
// Since: 1.0.0
// Source: ai
// Schema: 1
// Uses: list.map, string.trim, list.join
// expect output: a;b;c

fn main() {
    print(" a, b ,c".split(",").map(p => p.trim()).join(";"))
}
```

The `expect` lines are the conformance tests' ([tests/conformance/README.md](../conformance/README.md#test-format)), with one change: an `// error:` or `// warning:` marker at the end of a line holds the **code** from spec [13.6](../../docs/spec/13-ai-tooling.md#136-errors-that-carry-their-fix) (`cannot-change`, `type-mismatch`, `arguments`…), never the wording. Wording may change; codes are stable.

- Every `expect` line of the conformance format works here, `// args:` included.
- Spaces at the end of an output line are part of the output and are compared; a table's cell keeps them too.
- A warning no line marks fails a case that compiles: cases are clean code. A case that must not compile is checked only for its errors. `expect warning` and `expect panic` may stand in the same case.
- A `misuse` case may expect a warning instead of a refusal, where the spec makes that mistake a warning.
- A mistake in a `File:` is marked on its line in that file's own comment form: `# error: <code>` in TOML, `// error: <code>` in Kavach. A mistake 13.6 gives no code to takes `check` until it has one.

| Header | Required | Meaning |
|---|---|---|
| `Item:` | yes | The item's ID: `string.split`, `let`, `int`, `std.fs.read`, `operator.plus`; a method of a type a module gives: `std.fs.FileReader.read_at`; an operator on a type: `string.index`, `bytes.plus` |
| `Category:` | yes | One category, or one dimension for a type's case. It matches the file name's first word. |
| `About:` | yes | One plain sentence: what this case shows. It is the prompt in the AI dataset. |
| `Spec:` | yes | The spec sections the expected result comes from, separated by commas |
| `Since:` | yes | The release the case was added in, as `1.1.0`. Cases written before 1.0 say `1.0.0`. |
| `Source:` | yes | Who wrote it: `human`, `ai` or `ai-reviewed` (an AI wrote it and a person checked it against the spec) |
| `Schema:` | yes | The format version: `1` |
| `Uses:` | no | Other items the case uses, by ID, separated by commas. For syntax, the ID is its folder's name in `syntax/` |
| `Changed:` | no | `<version> - why`, one line for each version that changed the code or the expected result |
| `Fix:` | `misuse` cases | The corrected code, on the comment lines after it, indented by four spaces |
| `Known-bug:` | no | The case is right but the compiler is wrong: a link to the issue or the to-do item, `not built (spec N.N)` for a feature the spec marks as not built yet, or `short of spec N.N: <what>` for one the spec calls built and the code lacks. The case must fail; when it passes, the run says to remove this line. When only one engine is wrong, name it first: `Known-bug: native: <reason>` (or `interp`); the case must then fail on that engine and pass on the others. |
| `Needs:` | no | What the case touches besides the screen: `net`, `files`, `clock`, `gpu`, `audio`, `process`, `machine` (reads facts about the machine it runs on). It runs only against fakes or in a throwaway container, never on the host. A case whose result rests on a real time limit (`within`, `.timeout`, `after`) says `clock`; one that takes a free port and then listens on it says `net`. |
| `Only:` | no | The systems or engines where the result holds: `linux`, `windows`, `macos`, `interp`, `native`. Without it, the result holds everywhere. |
| `File: <path>` | no | Another file of the case's project, on the comment lines after it, indented by four spaces: `File: kavach.toml`, `File: src/prices.kav`. The runner makes a project folder with these files, and the case itself as `src/main.kav`. Repeat it for each file. |
| `Stdin:` | no | The text the program reads from standard input, on the comment lines after it, indented by four spaces. With `Command:`, the command reads it instead (`kavach edit replace … < new_fn.kav`). Table key: `stdin`. |
| `Command:` | no | A `kavach` command the case runs instead of the stages, with its arguments: `Command: kavach fmt --check src/main.kav`. It is split and quoted as a POSIX shell does it, with nothing expanded (no `$`, `*` or `~`). The `expect` lines check its output and exit code; `expect test pass` means exit code 0. Several `Command:` lines run in order, in the project folder; the `expect` lines check the last. For cases about the command line itself (`kavach-cli/`). Table key: `command`. |
| `Expect-file: <path>` | no | The text a file must hold after the case's commands, on the comment lines after it, indented by four spaces: what `kavach fmt`, `kavach fix` or `kavach new` wrote. Repeat it for each file. |
| `Stages:` | no | The stages the case runs in, separated by commas: `check`, `run`, `build`, `release`, `fmt`, `fix`, `test`. Default: all. Table key: `stages`. |
| `Env:` | no | Environment variables for the run, `NAME=value` separated by spaces: `Env: KAVACH_CORES=2` |
| `Deprecated:` | no | The item is deprecated since this version. The AI dataset marks the case, so models don't learn the old way. |

A `misuse` case with its fix:

```kavach
// Item: const
// Category: misuse
// About: A const can't be given a new value.
// Spec: 1.4
// Since: 1.0.0
// Source: ai
// Schema: 1
// Fix:
//     let count = 1
//     count = 2
// expect compile error

fn main() {
    const count = 1
    count = 2               // error: cannot-change
}
```

A case with its project's settings and a second module:

```kavach
// Item: kavach-toml.run.cores
// Category: basic
// About: [run] cores caps the cores the program sees, on a machine with at least two.
// Spec: 10.11, 14.25
// Since: 1.0.0
// Source: ai
// Schema: 1
// File: kavach.toml
//     [package]
//     name = "shop"
//     version = "0.1.0"
//
//     [run]
//     cores = 2
// expect output: 2

use std.system

fn main() {
    print(system.cores().logical)
}
```

- A case without `File:` is a lone file, run with no project, in a new empty folder.
- A case with any `File:` is always run as a project, from the project's folder.
- Each file ends with one line break. `File: <path>` with no lines after it is an empty file; `File: <path>/` is an empty folder.
- `Fix:` alone corrects the case's own code. `Fix: <path>` gives the corrected text of that `File:`.

## A table: `.cases.toml`

One template and many rows: each row is one case. Use a table when the cases differ only in values.

```toml
schema = 1
item = "int"
category = "limits"
about = "{type} holds {min} as its smallest value and {max} as its largest."
spec = "2.1"
since = "1.0.0"
source = "ai"
template = '''
fn main() {
    const lo: {type} = {min}
    const hi: {type} = {max}
    print(`{{lo}} {{hi}}`)
}
'''
expect_output = ["{min} {max}"]
columns = ["type", "min", "max"]
rows = [
  ["Int8",  "-128", "127"],
  ["UInt8", "0",    "255"],
]
```

- A row's value may hold `\n`: in `expect_output` it gives several lines, so rows may print different numbers of lines.
- `{name}` is replaced with the row's value in that column, everywhere: in `about`, `template` and the `expect_` keys. `{{` and `}}` are a plain `{` and `}`. In the example, Kavach's template `{lo}` is written `{{lo}}`. `{name}` is replaced in the keys of `files` too.
- Write `template`, `fix` and the text of `files` as TOML literal strings, `'''…'''`, so every `\` reaches the program as written. In a `"""…"""` string TOML reads `\n` and `\{` itself first.
- Only `{name}`, where `name` is a column or an axis field, is replaced. Every other `{` and `}`, such as a block's, stays as it is. A Kavach template's `{x}` is written `{{x}}`, so it can never be taken for a column, as in the example.
- `item` may name a column, `item = "{func}"`, so one table covers several items of the same shape (`sin`, `cos`, `tan`). Its file goes in the group's folder.
- A value is put in once and not read again: write a row's values as plain text, with `{` as it is.
- The program is the template alone. Its line numbers count from the template's first line; the headers are made by the tool.
- The `expect_` keys are the conformance header's: `expect_output` (a list of lines), `expect_exit`, `expect_panic` (the text, or `""` for any panic), `expect_compile_error = true`, `expect_warning = true`, `expect_stderr`, `expect_test = "pass"` or `"fail"`, `args`. A compile error's line is marked in the template with `// error: <code>`, as in a `.kav` file.
- A table holds one kind of case. Rows that must be refused go in their own table, `limits-past.cases.toml`, next to the one whose rows pass.
- `files = { "kavach.toml" = '''...''' }` and `env = { KAVACH_CORES = "{cores}" }` are the table forms of `File:` and `Env:`, with `{name}` put in as everywhere else. A matrix takes them too.
- `fix` is the corrected program for a table of `misuse` rows, a template like `template`. `fix = { "kavach.toml" = '''...''' }` is the table form of `Fix: <path>`.
- `uses`, `needs` and `only` are text with commas, as in the headers.
- `rows_from` without `where` takes every row, with every field as a column. A `where` value may be a list: `where = { family = ["int", "float"] }`.
- Optional keys: `uses`, `needs`, `only`, `known_bug` (a row's ID to issue link, as `{ "Int8" = "#123" }`), `known_bug_on` (a row's ID to the one engine its `known_bug` is for, as `{ "Int8" = "native" }`; without it, every engine), `changed`.
- A row's ID is the table's path and the row's first column: `int/limits#Int8`. The first column is unique in the table.
- `rows_from = "values"` with `where = { family = "int" }` takes the rows from [values.toml](values.toml) instead of writing them: one fact, written once.

## A matrix: `.matrix.toml`

Axes, and a template. The tool makes the combinations. Use a matrix when cases are the product of several choices.

```toml
schema = 1
item = "list"
category = "shapes"
about = "A list of {elem.type}, {fill.name}, bound with {bind}."
spec = "2.2, 1.11"
since = "1.0.0"
source = "ai"
strength = "pairwise"
template = '''
fn main() {
    {bind} xs: [{elem.type}] = {fill.code}
    print(xs.len())
}
'''
expect_output = ["{fill.len}"]

[axes]
bind = ["let", "const"]
elem = { from = "values", family = ["int", "float", "text", "bool"] }
fill = [
  { name = "empty", code = "[]",                              len = "0" },
  { name = "one",   code = "[{elem.sample}]",                 len = "1" },
  { name = "many",  code = "[{elem.sample}, {elem.other}]",   len = "2" },
]
```

- **An axis** is a list. A value is a word, or a table of fields: `{fill.code}` is the field `code` of this combination's `fill`. A field may use another axis's fields, as `{elem.sample}` does. `{bind}` alone is the value itself, or the field `name` of a table.
- **`from = "values"`** takes an axis's values from [values.toml](values.toml), with `type`, `family`, `sample`, `other`, `shown`, `min` and `max` as fields.
- A pair of good values that can't go together goes in a matrix of its own, without the axis that clashes. There is no key to leave pairs out.
- **`strength`** says which combinations are made:

  | Strength | Every … appears at least once | Use it for |
  |---|---|---|
  | `each` | value of every axis | the smallest check |
  | `pairwise` | pair of values from two axes | the default: declarations, collections, functions |
  | `3-wise` | three values from three axes | concurrency, where bugs need three things to meet |
  | `full` | combination | edge values only: they are few, and bugs gather there |

- **A bad value** carries its result: `{ name = "past-limit", code = "...", expect_panic = "" }`. A combination holds at most one bad value, so the failure always has one cause. The bad value's `expect_` keys replace the matrix's for that combination. A bad value the code doesn't refuse yet carries `known_bug = "not built (spec N.N)"` too, which marks every combination that holds it. A matrix whose every combination the code doesn't handle yet carries `known_bug = "not built (spec N.N)"` at its top, as a text.
- **Run axes** change how a case runs, not its code, under `[run]`: `cores = [1, 2, "all"]` sets `KAVACH_CORES` (spec 4.9), `engines = ["interp", "native"]`, `repeat = 20` runs each combination 20 times to catch races.
- **`check`**, for results no line of text can hold, takes names from this list:

  | Check | Passes when |
  |---|---|
  | `engines-agree` | The interpreter and native code print the same (always on) |
  | `same-every-core-count` | Every value of `cores` prints the same |
  | `ends-in-time` | The run ends within its time limit: nothing waits forever |
  | `same-every-repeat` | Every repeat prints the same |

- A combination's ID is the matrix's path and its values in axis order: `list/shapes#bind=const,elem=Int8,fill=many`. A value's `name`, or the value itself, goes in the ID with every character but letters, digits and `-` made `-`: `Int<bits: 12>` is `Int-bits--12-`.
- `{{` and `}}` are a plain `{` and `}` in axis fields too.

## Rules

- **The expected result comes from the spec, never from a run.** Write it from the spec section named in `Spec:`. Running the code and copying what it prints turns today's bugs into tests. Where the spec doesn't say, don't guess: add the question to the chapter's **Open questions** and leave the case out.
- **One thing per case.** A case shows one way of using its item.
- **Deterministic.** No clock, random number, task order or machine detail may change the output, unless the spec fixes it (a seeded generator, a frozen clock, the turns of 9.7).
- **Never change the host.** A case needs nothing outside its own run but what `Needs:` names.
- **International examples.** People, places, foods, money and greetings in a case come from no one country. Use the names below, so a reader anywhere, and a model trained on the cases, sees the language and not a place. The replacements keep the old word's length, or its code points and UTF-8 bytes, so results that count them don't change. Mix scripts in Unicode cases instead of using one.

  | Instead of | Write |
  |---|---|
  | Asha, Ravi, Meera, Kiran, Amit, Anil, Arjun, Vikram, Ram | Anna, Liam, Maria, Kenji, Omar, Ivan, Elena, Carlos, Tom |
  | chai, samosa | soda, muffin |
  | rupees, paise | euros, cents (as cents of a whole unit) |
  | namaste | bonjour |
  | Mumbai, Delhi, Kolkata (as text) | Berlin, Paris, Lisbon; a time zone stays a real IANA name when its offset is what the case tests |
  | चाय (3 code points, 9 bytes), नमस्ते | 日本語 (3 code points, 9 bytes), or text of the same counts in another script |
- **Short and real.** Most cases are under 20 lines. Names say what things are (`prices`, `total`), never `foo` or `x1`. The code is `kavach fmt`-clean, except in `layout` cases.
- **No copies.** A case the conformance tests already have isn't written again. Link to it from the item's README instead.
- **Version lines are stamped, not edited.** `Since:` is set when a case is added and never changed. A change to the code or the result adds a `Changed:` line.

## An item's README

Every item folder and type folder has a `README.md`: a paragraph written by hand (what the item is, its signature, a spec link), then a table with one row per case, table or matrix:

```markdown
| Case | Category | Check | About |
|---|---|---|---|
| [basic-positive-number](basic-positive-number.kav) | basic | positive | abs of 5 is 5 |
| [limits.cases.toml](limits.cases.toml) | limits | positive, 8 rows | each type's smallest and largest value |
| n/a | chain | | abs gives an Int, chains are covered by operators |
| [conformance: abs-of-min-panics](../../conformance/01-basics/README.md) | edges | conformance | already a conformance test, linked, not copied |
```

A group's README has one row per item folder and per file at the top of the group: `| Item or file | Category or dimension | Cases | About |`.

`kavach-usage-corpus index` writes the tables it keeps (see [usage-tests.md](../../docs/architecture/usage-tests.md#commands-for-people-and-ai)); the rest are written by hand, in the same form.
