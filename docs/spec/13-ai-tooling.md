# 13. Tooling for AI: Fewer Tokens

AI assistants now write much of the world's code, and they pay for every token they read and write. Most of those tokens are spent on **finding and reading code**, not on writing the change. Kavach's goal: an AI assistant working on a Kavach codebase uses **at least 90% fewer tokens** than on the same codebase in another language, for the same task, with the same or better correctness.

This chapter defines the tools that make that possible. They work because Kavach code describes itself: a signature already says what a function takes, returns, can fail with, can touch, and promises (3.5). An assistant rarely needs the body.

## 13.1 Where tokens go today

| Step | What an assistant does today | Kavach tool | Saves |
|---|---|---|---|
| Find code | Text search, then read whole files to understand the hits | `kavach query` (13.2) | The reading |
| Understand code | Read the file and everything it imports | `kavach outline`, `kavach context` (13.3, 13.4) | Bodies it doesn't need |
| Change code | Rewrite or diff a file, repeating surrounding lines | `kavach edit` (13.5) | Repeated context |
| Fix errors | Read long messages, guess a fix, try again | Errors with fixes (13.6) | Retries |
| Test | Write test files for each scenario | Generated tests (chapter 11) | Test code |
| Learn the language | Read docs and examples | `llms.txt` (13.8) | Most of the docs |

## 13.2 Ask the compiler, don't read files: `kavach query`

The compiler knows exactly what every name refers to. Questions get exact answers, one line per hit, with no surrounding noise:

```
kavach query callers orders.total_paid      # who calls it
kavach query uses Payments                  # every function that can touch Payments
kavach query fails BankError                # every function that can fail with it
kavach query type Order                     # fields, variants, methods, invariants
kavach query type String                    # a built-in type's members
kavach query type total:12                  # a variable's type at line 12, narrowed where `is` narrows it
kavach query find refund                    # names containing "refund"
```

```
src/billing.kav:14   pub fn invoice(orders: [Order]) -> Invoice ! BillingError
src/report.kav:8     fn daily_total(day: Date) -> Decimal uses Db
```

A function can fail with `BankError` when its signature says `! BankError`, or when it says `! Error` (any error, spec 5.5) and passes one on with `try`. `fails` lists both kinds.

A text search finds the word "refund" in comments, strings and unrelated names, and the assistant then reads files to sort them out. A query finds only the definitions and real references.

`kavach query tokens --format json <files or folders>` tells tools outside an editor (a docs site's code samples) where each name comes from, as the editor colors it. It prints one JSON line per file. Each token is `[line, column, length, type, [modifiers]]`: the line counts from 0, and the column and length count UTF-16 code units, as the editor protocol does. The types and modifiers are the language server's: a module brought in with `use` is a `namespace`, and what is used through it is `imported`; a built-in method is a `method` that is `defaultLibrary`. Inside a tagged literal whose tag names a `language` the server knows (10.15), the text's parts are `keyword`, `string`, `number`, `comment` and `property` tokens. A file that doesn't compile gives its first error instead. A file inside a project brings the project's modules with it, as `kavach check` does.

```
kavach query tokens --format json src
```

```
{"file":"src/main.kav","tokens":[[3,10,6,"namespace",["imported"]],[3,17,5,"function",["imported"]]]}
{"file":"src/orders.kav","tokens":[[1,7,3,"method",["defaultLibrary"]]]}
```

## 13.3 Signatures are the summary: `kavach outline`

`kavach outline <file or module>` prints a module without function bodies: types, signatures, contracts, examples and doc comments.

```kavach
/// Sum of all paid orders.
pub fn total_paid(orders: [Order]) -> Decimal
    example total_paid([]) == 0
{ … }
```

Because Kavach signatures carry errors, capabilities and contracts, the outline is enough to call the code correctly. It is typically **5–15% of the file's tokens**.

## 13.4 Exactly the context needed: `kavach context`

```
kavach context orders.refund --budget 2000
```

Returns the full code of `orders.refund`, plus the outline (13.3) of everything it uses: the types it reads, the functions it calls, the capabilities it touches. It ranks what matters most and stops at the token budget. One call replaces the five to twenty file reads an assistant would otherwise make.

## 13.5 Edit by name, not by text: `kavach edit`

*Not built yet* (Phase 3, 13.11): `kavach edit` and `kavach rename`. Today they give "unknown command".

The assistant writes only the new code. It never repeats unchanged lines to place an edit:

```
kavach edit replace orders.total_paid < new_fn.kav    # replace one declaration
kavach edit add-field Order "discount: Decimal = 0"   # add a field
kavach rename Order.amount total                       # rename everywhere, safely
```

- An edit is checked before it is saved. If it breaks the build, nothing is written and the errors come back (13.6).
- `rename` and other refactors update every use across the workspace, using the resolver, not text replacement.

## 13.6 Errors that carry their fix

Every message has a short, machine-readable form:

```
kavach check --format json
{"file":"src/a.kav","line":3,"col":11,"severity":"error","code":"unknown-name","message":"`totl` is not defined; did you mean `total`?","fix":{"replace":"totl","with":"total","safe":false}}
```

- One line per message, with no source excerpt. *Not built yet:* `--context`, which adds the excerpt.
- `code` says what kind of mistake it is, so a tool can act on the kind without reading the wording. The codes are stable; the wording may change.

| Code | The message says |
|---|---|
| `syntax` | The parser couldn't read the code |
| `not-kavach` | A habit from another language (`let mut`, `len(xs)`, overloading), with Kavach's way |
| `unknown-name` | A name that isn't defined, isn't defined yet, or isn't a module; a module that doesn't exist |
| `no-field`, `no-method` | A type has no such field or method |
| `type-mismatch` | A value of the wrong type, or a type missing what is asked of it |
| `arguments` | Arguments or fields missing, extra, or not what the function takes |
| `capability` | A capability used but not listed in `uses`, `can` or `kavach.toml` (8.1) |
| `can-fail` | An error not handled with `try`, `catch` or `match`, or handled where nothing fails |
| `cannot-change` | A change to a `const` or to what isn't a variable |
| `not-covered` | A `match` that misses a case |
| `private`, `secret` | A private name used outside its module, or a secret value leaving (8.7) |
| `always-fails` | A call or index that would always fail, found at compile time (7.7) |
| `operators`, `variant`, `duplicate`, `no-value`, `wrong-place` | An operator's rules (2.16), a variant written without its type, a name declared twice, a value from a function that gives none, something used where it doesn't go |
| `unsafe`, `gpu`, `contract`, `agent-setting`, `literal` | The rules of `unsafe` (6.4), `gpu fn` (15), contracts (7), agents' settings (8.4) and literal checkers (10.15) |
| `unused`, `style`, `too-long` | A name never used (a warning), a name in the wrong style (an error, 1.5), a file or function over its limit (12.1: a file is an error, a function a warning, by default) |
| `embedded-file` | A file or folder named by `embed`, `embed_text` or `embed_dir`, or its path, that is wrong: missing or unreadable, a file where a folder goes or the other way round, outside the package, not written as text with `/` from the package's root, or not UTF-8 (10.16) |
| `check` | Any other |
| `settings`, `deprecated`, `never-runs` | A mistake in `kavach.toml` (10.11), a call of a deprecated function (12.6, a warning), and code that never runs (4.7, a warning) |

Some mistakes could fit two codes. Each gets the one this table names:

| Mistake | Code |
|---|---|
| `fail` in a function with no `!` | `can-fail` |
| An `inout` function (3.9) used as a value | `wrong-place` |
| An argument of the wrong type | `type-mismatch` |
| An operator the type doesn't have (`"a" - 1`), and `2.0 * m` on a matrix | `operators` |
| A `capacity` written as a number, where the type's limit should say it (`List.capacity(5)`, 2.2), and a limit past its type's largest | `literal` |
| A slice step of 0 written as a number (`xs[::0]`) | `always-fails` |

*Not built yet:* the codes `settings`, `deprecated` and `never-runs` (today `check`), and `can-fail` and `wrong-place` in the first two rows (today `type-mismatch` and `arguments`). Where the compiler gives another code for a row today, the row is the rule.
- When the compiler knows the fix (a typo, a missing `-> Int`, `const` that should be `let`, a missing `try`), the message includes it as an edit: the text to replace, what goes there, and whether it is `safe`. `kavach fix` applies every safe fix at once; a typo's closest name may not be the one meant, so that fix isn't safe.
- The same messages are shown to people in the friendly form (with the caret under the problem).
- A file with syntax errors gets only those. The later checks would report on code the parser couldn't read: a string left open turns the lines after it into text, so a name or a function length found there would mislead whoever fixes the first error, person or AI.

## 13.7 Less to write

The language itself keeps code short without making it cryptic: inferred local types (2.10), no semicolons (1.1), named arguments with defaults (3.2), `.field` lambdas (3.3), `with` for updates (2.4), one-line contracts (7), and tests generated from them (11). The token benchmark (13.10) measures how many tokens the same program takes in Kavach and in other languages.

## 13.8 One guide and one server for every AI tool

- **`llms.txt`:** a compact guide to the whole language, generated from this spec, under 4,000 tokens. An assistant reads it once instead of the full spec.
- **`kavach mcp`:** a Model Context Protocol server exposing `query`, `outline`, `context`, `edit`, `check`, `test` and `run` as tools, so any AI assistant can use them directly. It runs locally; code never leaves the machine. A `run` or `test` that is still going after 30 seconds, or the call's own `time_limit`, is stopped at its next loop round or call, with exit code 124, and the answer says so: a model's code that never ends must not hold the server.

## 13.9 Always ready: the index

In a project (10.3), `kavach query` and `kavach context` keep an index of the program in `.kavach/index`, at the project's root. Later calls answer from it without checking the program again.

```
cd my-app
kavach query find refund          # checks the project once and writes .kavach/index
kavach query callers refund       # answers from the index
kavach context orders.refund      # so does this
```

- **No file needed.** Inside a project, `query` and `context` work on the whole project when no file is given, like `run` and `check` (10.5). Paths in answers are relative to the current folder.
- **What it holds:** each file of the program with a hash of its text; every declaration with its module, file, line, signature, outline (13.3) and code, the capabilities it uses and the error type it can fail with; and every reference from the program's code, with the declaration it names and the function it is in. Everything `query` and `context` answer comes from it.
- **Always correct:** before answering, a tool compares the hashes of the project's files (and of `kavach.toml`) with the index. If a file was added, removed or changed, it checks the program again and rewrites the index. A program with errors gets no index: the tool shows the errors instead.
- **Only a cache:** deleting `.kavach/index` changes no answer, only how fast it comes. Its format belongs to the compiler and may change with any version.
- **Names with a module:** `orders.refund` is `refund` in the module `orders` (10.1); `Order.total` is the method `total` of `Order`; `orders.Order.total` is both. A plain name that several modules declare is an error for `context`, which lists the full names to choose from.
- A single file outside a project has no index: it is checked on every call.

## 13.10 Measuring it

*Not built yet.* The benchmark arrives in Phase 3 (13.11).

The claim must be measured, not assumed. `benchmarks/tokens/` will hold realistic tasks done by an AI agent twice: once with plain file tools (read, search, write) and once with the Kavach tools.

| Task | Example |
|---|---|
| Find and change | Find every caller of a function and add a parameter |
| Extend | Add a field to a record and use it in two places |
| Fix | Fix a compile error in a large module |
| Feature | Add a small feature, with tests |

For each task the benchmark records input and output tokens, and whether the result is correct. The target is a **90% reduction on finding and editing tasks**. Results are published, including the tasks where the target is not reached.

## 13.11 When each part arrives

| Phase | Tools |
|---|---|
| 1 | `kavach outline`, `kavach query`, `--format json` messages (**done for single files**, [tools/ai](../../tools/ai/README.md)) |
| 2 | `kavach context`, `kavach mcp`, `llms.txt`, the index (**done**), fixes in messages, refreshing the index as files change |
| 3 | `kavach edit` and `rename`, the published token benchmark |

## 13.12 Mistakes shown while you type: the language server

`kavach lsp` (10.5) shows every error and warning `kavach check` gives, as the code is typed, before it is saved. The words and places are the same. Each diagnostic carries its code (13.6), so an editor or an AI tool acts on the kind of mistake.

So mistakes that would otherwise show up only in a test or in production show up in the editor:

| Mistake | Spec | The editor shows | Quick fix |
|---|---|---|---|
| A call whose known arguments break a `require`; a known result that breaks an `ensure` | 7.7 | an error at the call or the result | none: the code or the contract is wrong |
| `.unwrap()` on a value known to be `none` | 1.8 | an error | none: handle `none` |
| `.unwrap()` outside `test` and `example` | 2.7 | a warning | `x ?? panic("…")`, to say why it can't be `none` |
| `none`, or an optional, where a value is needed | 2.7 | a type error | none |
| Arithmetic whose known values overflow, or divide by zero; an index past a known list's end | 1.8 | an error | none |
| A `Drop` value given to `_` | 6.1 | a warning: it drops at once | name it `_guard` |
| A capability used but not listed | 8.1 | an error | add it to `uses`, or write the `uses` of a `pub` function |
| A tagged literal its tag's checker rejects | 10.15 | an error or a warning, from the checker | none |

```kavach
type Guard: Drop {
    name: String

    fn drop(self) {
        print(`released {self.name}`)
    }
}

fn work() {
    const _ = Guard(name: "data")   // warning: `_` names nothing, so this value drops here …
    print("working")                // quick fix: `const _guard = Guard(name: "data")`
}
```

- **Quick fixes.** Where the message names one change, the editor offers it. A fix with one right answer, such as adding `Fs` to `uses`, is also what `kavach fix` applies. A fix that changes what the code does, or leaves something to write, is offered only: naming a `_` value `_guard` changes when it drops, and `?? panic("…")` waits for its reason.
- **Checked file by file.** Opening a file checks the whole program. After that, an edit that changes only what is inside the bodies of functions, methods and tests checks that file alone: the other files are read for their declarations, and for the bodies the file can reach through its calls or that name what it declares. So in a big project, a change inside a function doesn't check every other function again. The other files keep the messages they had.
- An edit that changes a declaration (a signature, a type, a `use`, a constant, or the lines between items), a file opened, or a file saved checks the whole program again, and every file's messages are shown anew. Until then, a file that only another file's body change affects (a `pub` function no longer used anywhere) shows its old messages.
- A program whose tags' checkers or models' providers run while it is checked (10.15, 8.4) is checked whole, as their code may be anywhere.
- A file never saved yet has no folder, so no project and no `kavach.toml`: it is checked alone, with the default settings.
- **A crash is not the end.** The server checks as deep a program as `kavach check` does. A check that crashes all the same is a bug in Kavach: the file shows one error on its first line, saying so, and the server goes on answering.

## Open questions

- Output format of `query`, `outline` and `context`: plain text (fewest tokens) or JSON (easiest to parse)? Possibly both, with text as the default.
- Which tokenizer to count with in the benchmark, since each AI model counts tokens differently.
- Should `context` also include the generated test cases of a function, so an assistant sees its behaviour without reading the body?
- Refreshing the index (13.9) as files change, from the language server or `kavach check --watch`, and only for the files that changed. Today one changed file means checking the whole program again on the next call.
- Checking file by file (13.12) is for a maintainer's review: a saved file, or a declaration changed, checks the whole program; a body changed checks its file against the others' declarations and the bodies it reaches. A finer rule, by function, would need the checker to keep its work between checks.
