# syntax

Keywords, statements and the other parts of the language that aren't a type or a module: one folder per item, written as [format.md](../format.md) says.

Cases count hand-written cases plus table rows; matrices count once each, as the tool decides their combinations.

| Item | Folder | Cases | About |
|---|---|---|---|
| `agent` | [agent/](agent/README.md) | 12 | `agent Name { model …  settings …  can …  limit …  approve …  on event(…) { … } }` declares a long-running unit that reacts to events… |
| `approve` | [approve/](approve/README.md) | 8 | `approve Cap.method when <condition> by "<role>" [within <duration>]` in an agent makes a call wait for a person when its condition is true. |
| `arena` | [arena/](arena/README.md) | 5 + 1 matrix | `arena { … }` is a block whose values can't outlive it. |
| `argument-order` | [argument-order/](argument-order/README.md) | 17 | Everything is worked out once, left to right, as it is written: a call's arguments, named ones too, then the defaults left out, in the… |
| `ask` | [ask/](ask/README.md) | 3 | `ask<T>(prompt, model: m)` sends a prompt to an AI model and gives a checked value of `T`, or fails with an `AiError`. |
| `assert` | [assert/](assert/README.md) | 12 | `assert condition` panics when the condition is false. |
| `block` | [block/](block/README.md) | 9 | A block `{ … }` is an expression: its value is its last expression. |
| `break` | [break/](break/README.md) | 7 | `break` leaves the innermost loop; `break name` leaves the loop with that label. |
| `can` | [can/](can/README.md) | 9 | `can` lists what an agent's handlers may touch: built-in capabilities and declared ones, whole (`Payments`) or per method… |
| `capability` | [capability/](capability/README.md) | 7 | `capability Name { fn method(…) -> T ! E }` names an outside system the code depends on. |
| `catch` | [catch/](catch/README.md) | 11 | `call catch value` or `call catch e => handler` handles the call's own error here: it gives a value, or leaves with `return`, `break` or… |
| `comments` | [comments/](comments/README.md) | 12 | Comments: `// a line`, `/* a block */` (block comments nest and may sit between any two tokens), and `/// a doc comment` for the… |
| `const` | [const/](const/README.md) | 19 + 1 matrix | `const` names a value that never changes: `const limit = 10`. |
| `context` | [context/](context/README.md) | 7 | `try call context "text"` puts a short explanation in front of the message of an error that `try` passes on. |
| `continue` | [continue/](continue/README.md) | 8 | `continue` skips to the next round of the innermost loop; `continue name` goes on with the labeled loop. |
| `debug` | [debug/](debug/README.md) | 9 | ``debug(a, b, …, sep: " ", end: `\n`)`` takes values as `print` does and shows them with their file and line on standard error. |
| `deprecated` | [deprecated/](deprecated/README.md) | 8 | `deprecated "message" fix replacement(args)`, on its own line before a function (after its doc comment, before `pub`), marks the… |
| `destructuring` | [destructuring/](destructuring/README.md) | 13 | `const` and `let` take a value apart: tuples and lists by position, records and dicts by name or key, with defaults, `...rest` and `_`. |
| `embed` | [embed/](embed/README.md) | 13 | `embed(path) -> Bytes` takes a file into the program when it is compiled. |
| `embed_dir` | [embed-dir/](embed-dir/README.md) | 12 | `embed_dir(path) -> {String: Bytes}` takes every file of a folder and its folders into the program when it is compiled. |
| `embed_text` | [embed-text/](embed-text/README.md) | 12 | `embed_text(path) -> String` takes a UTF-8 file into the program as text when it is compiled, its line ends kept. |
| `ensure` | [ensure/](ensure/README.md) | 13 | `ensure condition` says what a function promises; `result` is its return value, and parameters are their values from before the call (an… |
| `env` | [env/](env/README.md) | 29 | `env(name)` reads an environment variable. |
| `error-type` | [error-type/](error-type/README.md) | 9 | `! E` after a function's return type says which errors it can give. |
| `example` | [example/](example/README.md) | 11 | `example call == value`, or any Bool expression using the call, or `example call fails error`, shows one concrete call after a… |
| `extern c` | [extern-c/](extern-c/README.md) | 9 | `extern c "library" { fn name(…) -> T }` declares functions of a C library by their C names, with C's types written as Kavach types. |
| `fail` | [fail/](fail/README.md) | 16 | `fail value` leaves the function at once and gives `value` to the caller as its error. |
| `fn` | [fn/](fn/README.md) | 21 + 3 matrices | `fn name(parameters) -> Result { body }` declares a function. |
| `for` | [for/](for/README.md) | 20 | `for name in values { … }` runs once per item of a list, range, dict or other sequence. |
| `function-values` | [function-values/](function-values/README.md) | 23 | Functions are values: a named function or a lambda can be kept in a variable, a field, a list or a dict, passed and returned. |
| `generics` | [generics/](generics/README.md) | 19 | `fn first<T>(items: [T]) -> T?` is a generic function: `T` stands for any type, worked out from the arguments and from where the result… |
| `hooks` | [hooks/](hooks/README.md) | 12 | `hook fn use_label(name: String) -> String` marks a hook: a function that keeps something for the place it is called from. |
| `if` | [if/](if/README.md) | 10 | `if cond { … } else { … }` runs one block by a `Bool` condition, with no truthiness. |
| `if let` | [if-let/](if-let/README.md) | 6 | `if let name = optional { … } else { … }` runs the block with the value when the optional holds one. |
| `inout` | [inout/](inout/README.md) | 13 | `fn bump(inout n: Int)` lets a function change the caller's variable. |
| `invariant` | [invariant/](invariant/README.md) | 9 | `invariant condition`, in a type's body, is always true for every value of the type. |
| `lambda` | [lambda/](lambda/README.md) | 25 | `x => x * 2`, `(a, b) => a + b`, `() => 42` or a block body: a function written where it is used. |
| `let` | [let/](let/README.md) | 17 + 1 matrix | `let` names a variable: a value that can change. |
| `limit` | [limit/](limit/README.md) | 19 | `limit Cap.method { rule… }` in an agent sets hard boundaries on a capability's calls: a rule on each call's arguments… |
| `literal` | [literal/](literal/README.md) | 15 | A tagged literal. |
| `main` | [main/](main/README.md) | 7 | A program starts at `fn main()`, which takes no parameters. |
| `match` | [match/](match/README.md) | 21 | `match value { pattern => result … }` tries patterns top to bottom and must cover every case: literals, ranges, variants, records,… |
| `module` | [module/](module/README.md) | 9 | One file is one module: `src/orders.kav` is `orders`, and `src/billing/invoice.kav` is `billing.invoice`. |
| `module-constant` | [module-constant/](module-constant/README.md) | 16 | A `const` at the top level of a file is a module constant: every function in the file reads it. |
| `named-arguments` | [named-arguments/](named-arguments/README.md) | 18 | Any parameter can be passed by name, after the positional arguments. |
| `names` | [names/](names/README.md) | 15 | Names are letters of any script, digits and `_`, not starting with a digit: `snake_case` for values and functions, `PascalCase` for types. |
| `never-runs` | [never-runs/](never-runs/README.md) | 8 | Code that can never run gets a warning, with what to change: a `match` arm after one that matches everything or with an earlier arm's… |
| `on` | [on/](on/README.md) | 12 + 2 matrices | `on` before a `for` says where its rounds run: `on cores` (all the program's cores), `on cores(n)` (at most `n`), `on threads(n)`… |
| `package` | [package/](package/README.md) | 10 | A project uses another Kavach package, a library (`src/lib.kav`), by naming it in `[dependencies]`. |
| `panic` | [panic/](panic/README.md) | 10 | `panic(message)` stops the current task: a bug, not an expected failure. |
| `print` | [print/](print/README.md) | 30 | ``print(a, b, …, sep: " ", end: `\n`)`` writes its values on one line to standard output, a space between them, each shown as 1.11 says. |
| `provide` | [provide/](provide/README.md) | 12 | `provide Name = value { … }` gives a value to all the code its block runs, however deep in its calls. |
| `pub` | [pub/](pub/README.md) | 12 | `pub` before a function, type, field, method or module constant lets the package's other modules use it; without it, the name is private… |
| `pub(out)` | [pub-out/](pub-out/README.md) | 10 | `pub(out)` before `fn`, `type`, `const`, `interface`, `capability`, `agent`, `literal` or `use` offers a library's name to other packages. |
| `pub(read)` | [pub-read/](pub-read/README.md) | 7 | `pub(read)` before a record's field: other modules read it, but only the module that declares the type changes it, so that module keeps… |
| `pub use` | [pub-use/](pub-use/README.md) | 8 | A re-export. |
| `recursion` | [recursion/](recursion/README.md) | 14 | Functions and methods may call themselves, directly or through each other. |
| `require` | [require/](require/README.md) | 17 | `require condition`, after a function's signature, says what the caller must make true. |
| `return` | [return/](return/README.md) | 8 | `return value` leaves the function at once with `value`; in a function with no `->`, a bare `return` leaves it with nothing. |
| `secret` | [secret/](secret/README.md) | 8 | `secret` marks a field, a variant's field, a parameter or a result (`-> secret T`) that holds a secret. |
| `spawn` | [spawn/](spawn/README.md) | 9 + 3 matrices | `spawn` starts a task and gives a `Task<T>`; `.wait()` gives its result as `T ! Error`. |
| `spawn process` | [spawn-process/](spawn-process/README.md) | 25 | `spawn process f(args)` runs a call of a function in an operating-system process of its own. |
| `test` | [test/](test/README.md) | 9 | `test "name" { … }`, at the start of a top-level line, is a hand-written test: a story across several calls. |
| `timeout` | [timeout/](timeout/README.md) | 11 + 1 matrix | `.timeout(d)` gives any call, and the waits `task.wait()`, `receive.take()` and `send.put(v)`, a time limit `d`, a `Duration`. |
| `try` | [try/](try/README.md) | 12 | `try call` gives the call's value, or passes its error on to the caller. |
| `tuple-assignment` | [tuple-assignment/](tuple-assignment/README.md) | 9 | One `=` sets several places, written as a tuple on each side: `(a, b) = (b, a)`. |
| `unsafe` | [unsafe/](unsafe/README.md) | 11 | `unsafe { … }` turns off safety checks for a block, to work with raw memory: `Ptr<T>`, `alloc`, `free`, `read`, `write`, C's pointer… |
| `use` | [use/](use/README.md) | 17 | `use` brings a module, names from a module, a standard library module or a dependency into a file: `use orders`… |
| `uses` | [uses/](uses/README.md) | 16 | `uses` lists the capabilities a function, method or function type may use: `fn save(o: Order) ! DbError uses Fs`. |
| `while` | [while/](while/README.md) | 8 | `while cond { … }` repeats while a `Bool` condition holds; `while true { … }` is an endless loop. |
| `within` | [within/](within/README.md) | 6 + 2 matrices | `spawn f(x) within d` gives the task `d`, a `Duration`, to finish. |
| `workspace` | [workspace/](workspace/README.md) | 7 | A workspace is several packages in one repository. |
