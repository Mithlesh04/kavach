# tools/lsp (`kavach-lsp`)

The Kavach language server, behind `kavach lsp` (spec [10.5](../../docs/spec/10-modules-and-packages/05-command-line.md)). It speaks the [Language Server Protocol](https://microsoft.github.io/language-server-protocol/) over stdin and stdout, so any editor that has an LSP client can use it.

It uses the same compiler driver as `kavach check`, so the messages are the same everywhere. It needs no outside crate besides `serde_json`: the protocol's framing is a header and a JSON body.

**What works:** errors and warnings as you type. When a file is opened or changed, the server checks it and sends its diagnostics, once no other message is waiting: edits that come faster than a check are checked once, for the latest text (messages are read on a thread of their own). The check runs on a thread of its own too, so hover, completion and colors are answered while a file is checked; a check whose text changed before it finished is not published, and the file is checked again. In a project, it checks the whole program (`src/main.kav` first, spec 10.1–10.3), using the editor's text of every open file, so an unsaved change in one file shows its effect in the others. After that, a change inside the bodies of a file is checked **file by file** (spec 13.12): the file against the other files' declarations, and the bodies it reaches or that name what it declares; a change to a declaration, a file opened or saved, checks the whole program again. Tagged literals are checked by their tags' checkers, as `kavach check` does (spec 10.15). Each diagnostic carries its code (spec 13.6). An error in `kavach.toml` shows on the first line of the file. **Hover** on a declared name shows its declaration as written (a function's signature with its `!` error and `uses`, a type's declaration), its `///` docs, one line of facts (its module, how many places use it, a link to where it is declared, or to the docs site for the standard library), then its contracts and examples; on a variable, `name: type`, its uses, where its value is freed (after its last use; a `Drop` value at the end of its block, spec 6.1; not there when its function returns it, stores it outside its block or gives it to `spawn`) and whether it is frozen (spec 2.20); elsewhere, the type of the expression under the cursor. **Go to definition** jumps to where a name is declared, in any file of the project; on a module (in a `use` line, or `orders` in `orders.count()`) it opens the module's file, and on a folder in a `use` line it lists the modules in it. A standard library module or name opens its source: the repository's `stdlib/` file when the server was built from a checkout holding it unchanged, else a read-only copy of the compiler's text in the temp folder. The paths of `embed`, `embed_text` and `embed_dir` are **links** to what they name (spec 10.16). **References** list every use, a **code lens** shows "N uses" above each declaration, the **call hierarchy** shows a function's callers and callees, and **rename** changes a name in every file, as `kavach fix` finds its uses, refusing a keyword, a name in the wrong style (spec 1.5) or one already declared there. All come from the same compile as the diagnostics, kept until a document changes. A method called on a value or a type (`order.label()`, `Order.new()`) is a use of the method the checker found it reaches, for hover, definition, references, rename and the call hierarchy. **Completion** offers the names in scope, after a `.` a value's fields and methods or a module's `pub` names, and on a `use` line the modules and their names; a name matches when it has the letters typed, in order, locals first, each with its signature and docs (after a `.`, a method's too, and a built-in method's signature); another module's `pub` name adds its `use` line when picked. **Semantic tokens** mark where a name comes from: a module brought in with `use` and the names used through it, and built-in methods apart from the program's own; inside a tagged literal, the keywords, strings, numbers and comments of the `language` its tag declares (spec 10.15: `sql`, `json`, `css`). A **quick fix** marks a plain `fn` that a `gpu fn` calls as a `gpu fn`, when it fits; others take out code that never runs (spec 4.7): a `match` arm that can't match, an `else if` that can't be true; a call to a deprecated function becomes its `fix` (spec 12.6); what is gone from Kavach is written the way its error says (spec 12.7: `xs.slice(1, 3)` made `xs[1:3]`, `"""…"""` made a template in backticks, `Int.parse(s)` made `Int(s)`, `var` made `let`, `term.ask` made `term.prompt`, `math.mean(xs)` made `xs.mean(x => x)`); and the compiler's suggestions are made (spec 12.7: `=` made `==` in a condition, `..=` made `..`, `x % 2 == 1` made `x % 2 != 0`, a changed `const` made `let`, a `pub` function's `uses` added; a misspelled name changed to the closest, offered but not applied by `kavach fix`, as it may be wrong; a capability added to a `uses` clause; a name in the wrong style renamed with every use in its file, spec 1.5, unless it is `pub` or its new name is taken; offered only: a `Drop` value given to `_` named `_guard`, spec 6.1, `.unwrap()` made `?? panic("…")`, spec 2.7, and the type written for a list or dict literal of several types, spec 2.6). `kavach fix` applies the same fixes to whole files and folders, leaving out any that would add an error.

The checking thread has as big a stack as `kavach check` gives the compiler, so a program as deep as the CLI takes is checked here too. A check that panics shows one "internal error" diagnostic on the file's first line, and the server goes on answering. A document not saved yet (an `untitled:` URI) is checked alone, as a single file with the default settings; hover, completion and colors wait until it is saved.

The VS Code extension, [editors/vscode](../../editors/vscode/README.md), is its client. What is still missing (symbols, formatting, files changed on disk) is listed in [tooling-review.md](../../docs/architecture/tooling-review.md#2-the-language-server-kavach-lsp).

| File | Job |
|---|---|
| `src/lib.rs` | `serve`: the message loop, open documents, requests and notifications |
| `src/answers.rs` | The requests that read a document's compile (hover, definition, references, links, lenses, call hierarchy, rename) and completion |
| `src/rpc.rs` | Reading and writing messages: `Content-Length` header, JSON body; where they come from (`Source`), and whether another is waiting |
| `src/checking.rs` | The checking thread: checks sent to it, what they found sent back among the editor's messages |
| `src/diagnostics.rs` | Checking a document (alone or with its project) and turning messages into diagnostics |
| `src/quick.rs` | Checking file by file: a file's declarations (its outline), which other bodies it needs, the rest left out but for their line breaks; when a change may be checked so |
| `src/quick/tests.rs` | Quick checks against whole ones, on made-up projects and on every project of the conformance tests and examples |
| `src/navigate.rs` | Go to definition (names, modules, folders, the standard library's files), references, "N uses", links on embedded paths |
| `src/hover.rs` | Hover: a declaration with its docs and facts, a variable's type, uses, freeing and freezing, or an expression's type |
| `src/freed.rs` | Where a variable's value is freed: after its last use, at the end of its block for a `Drop` value, not there when it is returned, stored outside or given to `spawn` |
| `src/decl.rs` | Declarations as written, their docs, contracts and module, and links to them |
| `src/complete.rs` | Completion: the names in scope, or after a `.` the fields and methods of the value; matching and ranking |
| `src/imports.rs` | Completion of modules on a `use` line, a module's `pub` names, and other modules' names with their `use` line |
| `src/calls.rs` | The call hierarchy: a function's callers and callees |
| `src/result_range.rs` | The offer, with no message, to write the range every value of a `-> Int` function has in its result (spec 2.1, 13.12) |
| `src/run_lenses.rs` | "▶ Run" above `fn main`, each `example` line and each `test` block: the `kavach run`, `kavach test --fn` or `kavach test --test` command the editor runs (spec 10.9) |
| `src/rename.rs` | The editor's rename, with the new name checked |
| `src/refactor.rs`, `src/refactor/` | `kavach rename`, `edit`, `move` and `delete` (spec 13.5): `declared.rs` finds a declaration by its name, `edits.rs` says what is written where, `related.rs` finds the uses the resolver has no entry for; each change is compiled before it is saved; `moves.rs` moves files and folders, `relocate.rs` a declaration (`brought.rs`: what it uses; `follow.rs` and `arrive.rs`: what uses it; `adders.rs`: a `use` needed for added methods), `deletes.rs` deletes, `locals.rs` finds a variable by its function's name, `params.rs` adds and removes a parameter (`arguments.rs`: a list in parentheses), and `shifted.rs` checks that every name still means the same (13.13); `written.rs` checks whole new files with the program, and `saved.rs` saves several files all or none, also when the command is killed (spec 13.13) |
| `src/pattern_names.rs` | Fields named in patterns, for a rename |
| `src/deprecated.rs` | A call to a deprecated function rewritten with its `fix`: parameters replaced by the arguments |
| `src/names.rs` | Names in the wrong style (spec 1.5) renamed with every use, for `kavach fix` and the quick fix; `pub` names and names already taken left to a person |
| `src/suggest.rs` | The compiler's suggestions made: the change a message asks for |
| `src/widen.rs` | An overflow of a type smaller than `Int` widened first, as its help line writes it (spec 1.8) |
| `src/mixed_fix.rs` | A list or dict literal of several types given the type its help line writes (spec 2.6), offered only |
| `src/gone.rs` | What is gone from Kavach written the way its error says: a method that did a slice's job made the slice, `"""…"""` in backticks, `Int.parse`, `var`, `term.ask`, module functions that became list methods |
| `src/literal_fix.rs` | A tag checker's `fix` for its literal (spec 10.15), as a safe edit, with its tests |
| `src/fixes.rs` | Quick fixes: code that never runs taken out (spec 4.7), found in the compile's syntax tree, and a plain `fn` marked `gpu`; `kavach fix` |
| `src/unused_uses.rs` | A `use` that `kavach fix` left unused removed too (spec 12.7) |
| `src/tokens.rs` | Semantic tokens: modules and names brought in with `use` (`imported`), built-in methods (`defaultLibrary`) against the program's own |
| `src/embedded.rs` | Semantic tokens inside a tagged literal, by its tag's `language`: SQL, JSON and CSS read just far enough to find keywords, strings, numbers, comments and properties |
| `src/position.rs` | Byte offsets to LSP positions (line, UTF-16 column) and back |
| `src/uri.rs` | `file://` URIs to paths and back |
| `src/tests.rs` | Whole conversations with the server, and tables for positions and URIs |
| `src/token_tests.rs` | Semantic tokens of names reached through a module |
| `src/embedded_tests.rs` | Colours inside tagged literals: a tag coloured by its declared language, templates around their `{…}`, UTF-16 columns, JSON and CSS |
| `src/editor_tests.rs` | Conversations about a project: opening modules and embedded files, hover, completion, references, and the call hierarchy |
| `src/rename_tests.rs` | Conversations about the editor's rename |
| `tests/grammar.rs` | Every keyword of the lexer is colored by the editor's grammar, `editors/vscode/syntaxes/kavach.tmLanguage.json` |

## Try it

```
cargo build -p kavach-cli
```

Then point your editor's LSP client at `target/debug/kavach lsp` for `.kav` files.
