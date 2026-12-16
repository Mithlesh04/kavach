# syntax

Keywords, statements and the other parts of the language that aren't a type or a module: one folder per item, written as [format.md](../format.md) says.

Cases count hand-written cases plus table rows; matrices count once each, as the tool decides their combinations.

| Item | Folder | Cases | About |
|---|---|---|---|
| `agent` | [agent/](agent/README.md) | 111 | `agent Name { model …  settings …  can …  limit …  approve …  on event(…) { … } }` declares a long-running unit that reacts to events… |
| `approve` | [approve/](approve/README.md) | 38 | `approve Cap.method when <condition> by "<role>" [within <duration>]` in an agent makes a call wait for a person when its condition is true. |
| `arena` | [arena/](arena/README.md) | 67 + 1 matrix | `arena { … }` is a block whose values can't outlive it. |
| `argument-order` | [argument-order/](argument-order/README.md) | 69 + 1 matrix | Everything is worked out once, left to right, as it is written: a call's arguments, named ones too, then the defaults left out, in the… |
| `ask` | [ask/](ask/README.md) | 161 | `ask<T>(prompt, model: m)` sends a prompt to an AI model and gives a checked value of `T`, or fails with an `AiError`. |
| `assert` | [assert/](assert/README.md) | 67 | `assert condition` panics when the condition is false. |
| `block` | [block/](block/README.md) | 60 | A block `{ … }` is an expression: its value is its last expression. |
| `break` | [break/](break/README.md) | 38 | `break` leaves the innermost loop; `break name` leaves the loop with that label. |
| `can` | [can/](can/README.md) | 14 | `can` lists what an agent's handlers may touch: built-in capabilities and declared ones, whole (`Payments`) or per method… |
| `capability` | [capability/](capability/README.md) | 131 + 1 matrix | `capability Name { fn method(…) -> T ! E }` names an outside system the code depends on. |
| `catch` | [catch/](catch/README.md) | 97 + 4 matrices | `call catch value` or `call catch e => handler` handles the call's own error here: it gives a value, or leaves with `return`, `break` or… |
| `comments` | [comments/](comments/README.md) | 29 | Comments: `// a line`, `/* a block */` (block comments nest and may sit between any two tokens), and `/// a doc comment` for the… |
| `const` | [const/](const/README.md) | 72 + 1 matrix | `const` names a value that never changes: `const limit = 10`. |
| `context` | [context/](context/README.md) | 37 | `try call context "text"` puts a short explanation in front of the message of an error that `try` passes on. |
| `continue` | [continue/](continue/README.md) | 33 | `continue` skips to the next round of the innermost loop; `continue name` goes on with the labeled loop. |
| `debug` | [debug/](debug/README.md) | 24 + 1 matrix | ``debug(a, b, …, sep: " ", end: `\n`)`` takes values as `print` does and shows them with their file and line on standard error. |
| `deprecated` | [deprecated/](deprecated/README.md) | 30 | `deprecated "message" fix replacement(args)`, on its own line before a function (after its doc comment, before `pub`), marks the… |
| `destructuring` | [destructuring/](destructuring/README.md) | 164 + 4 matrices | `const` and `let` take a value apart: tuples and lists by position, records and dicts by name or key, with defaults, `...rest` and `_`. |
| `drop` | [drop/](drop/README.md) | 20 | A type that implements `Drop` has `fn drop(self)`, its cleanup. |
| `embed` | [embed/](embed/README.md) | 26 | `embed(path) -> Bytes` takes a file into the program when it is compiled. |
| `embed_dir` | [embed-dir/](embed-dir/README.md) | 18 | `embed_dir(path) -> {String: Bytes}` takes every file of a folder and its folders into the program when it is compiled. |
| `embed_text` | [embed-text/](embed-text/README.md) | 22 | `embed_text(path) -> String` takes a UTF-8 file into the program as text when it is compiled, its line ends kept. |
| `ensure` | [ensure/](ensure/README.md) | 56 + 2 matrices | `ensure condition` says what a function promises; `result` is its return value, and parameters are their values from before the call (an… |
| `env` | [env/](env/README.md) | 37 | `env(name)` reads an environment variable. |
| `error-type` | [error-type/](error-type/README.md) | 64 + 1 matrix | `! E` after a function's return type says which errors it can give. |
| `example` | [example/](example/README.md) | 54 + 1 matrix | `example call == value`, or any Bool expression using the call, or `example call fails error`, shows one concrete call after a… |
| `extend` | [extend/](extend/README.md) | 68 + 1 matrix | `extend Type { fn … }` adds methods to a type declared elsewhere: a union, a type from another module, or a built-in type such as… |
| `extern c` | [extern-c/](extern-c/README.md) | 38 | `extern c "library" { fn name(…) -> T }` declares functions of a C library by their C names, with C's types written as Kavach types. |
| `fail` | [fail/](fail/README.md) | 72 + 1 matrix | `fail value` leaves the function at once and gives `value` to the caller as its error. |
| `fn` | [fn/](fn/README.md) | 31 + 8 matrices | `fn name(parameters) -> Result { body }` declares a function. |
| `for` | [for/](for/README.md) | 135 + 3 matrices | `for name in values { … }` runs once per item of a list, range, dict or other sequence. |
| `function-values` | [function-values/](function-values/README.md) | 56 + 1 matrix | Functions are values: a named function or a lambda can be kept in a variable, a field, a list or a dict, passed and returned. |
| `generics` | [generics/](generics/README.md) | 67 + 2 matrices | `fn first<T>(items: [T]) -> T?` is a generic function: `T` stands for any type, worked out from the arguments and from where the result… |
| `hooks` | [hooks/](hooks/README.md) | 61 + 1 matrix | `hook fn use_label(name: String) -> String` marks a hook: a function that keeps something for the place it is called from. |
| `if` | [if/](if/README.md) | 71 + 2 matrices | `if cond { … } else { … }` runs one block by a `Bool` condition, with no truthiness. |
| `if let` | [if-let/](if-let/README.md) | 54 + 1 matrix | `if let name = optional { … } else { … }` runs the block with the value when the optional holds one. |
| `infinity` | [infinity/](infinity/README.md) | 41 | `infinity` is a keyword for the `Float` larger than every number, the same value as `math.inf` (14.5); where a `Float32` is expected it… |
| `inout` | [inout/](inout/README.md) | 33 + 1 matrix | `fn bump(inout n: Int)` lets a function change the caller's variable. |
| `invariant` | [invariant/](invariant/README.md) | 50 + 2 matrices | `invariant condition`, in a type's body, is always true for every value of the type. |
| `lambda` | [lambda/](lambda/README.md) | 53 + 2 matrices | `x => x * 2`, `(a, b) => a + b`, `() => 42` or a block body: a function written where it is used. |
| `let` | [let/](let/README.md) | 62 + 1 matrix | `let` names a variable: a value that can change. |
| `limit` | [limit/](limit/README.md) | 32 | `limit Cap.method { rule… }` in an agent sets hard boundaries on a capability's calls: a rule on each call's arguments… |
| `literal` | [literal/](literal/README.md) | 59 | A tagged literal. |
| `main` | [main/](main/README.md) | 27 | A program starts at `fn main()`, which takes no parameters. |
| `match` | [match/](match/README.md) | 181 + 3 matrices | `match value { pattern => result … }` tries patterns top to bottom and must cover every case: literals, ranges, variants, records,… |
| `module` | [module/](module/README.md) | 24 | One file is one module: `src/orders.kav` is `orders`, and `src/billing/invoice.kav` is `billing.invoice`. |
| `module-constant` | [module-constant/](module-constant/README.md) | 51 + 1 matrix | A `const` at the top level of a file is a module constant: every function in the file reads it. |
| `named-arguments` | [named-arguments/](named-arguments/README.md) | 44 + 3 matrices | Any parameter can be passed by name, after the positional arguments. |
| `names` | [names/](names/README.md) | 91 + 1 matrix | Names are letters of any script, digits and `_`, not starting with a digit: `snake_case` for values and functions, `PascalCase` for types. |
| `never-runs` | [never-runs/](never-runs/README.md) | 36 + 1 matrix | Code that can never run gets a warning, with what to change: a `match` arm after one that matches everything or with an earlier arm's… |
| `on` | [on/](on/README.md) | 36 + 4 matrices | `on` before a `for` says where its rounds run: `on cores` (all the program's cores), `on cores(n)` (at most `n`), `on threads(n)`… |
| `package` | [package/](package/README.md) | 29 + 1 matrix | A project uses another Kavach package, a library (`src/lib.kav`), by naming it in `[dependencies]`. |
| `panic` | [panic/](panic/README.md) | 48 + 3 matrices | `panic(message)` stops the current task: a bug, not an expected failure. |
| `print` | [print/](print/README.md) | 60 | ``print(a, b, …, sep: " ", end: `\n`)`` writes its values on one line to standard output, a space between them, each shown as 1.11 says. |
| `provide` | [provide/](provide/README.md) | 43 + 1 matrix | `provide Name = value { … }` gives a value to all the code its block runs, however deep in its calls. |
| `pub` | [pub/](pub/README.md) | 24 + 1 matrix | `pub` before a function, type, field, method or module constant lets the package's other modules use it; without it, the name is private… |
| `pub(out)` | [pub-out/](pub-out/README.md) | 22 + 1 matrix | `pub(out)` before `fn`, `type`, `const`, `interface`, `capability`, `agent`, `literal` or `use` offers a library's name to other packages. |
| `pub(read)` | [pub-read/](pub-read/README.md) | 21 + 1 matrix | `pub(read)` before a record's field: other modules read it, but only the module that declares the type changes it, so that module keeps… |
| `pub use` | [pub-use/](pub-use/README.md) | 16 + 1 matrix | A re-export. |
| `recursion` | [recursion/](recursion/README.md) | 32 + 1 matrix | Functions and methods may call themselves, directly or through each other. |
| `require` | [require/](require/README.md) | 112 + 1 matrix | `require condition`, after a function's signature, says what the caller must make true. |
| `return` | [return/](return/README.md) | 34 + 2 matrices | `return value` leaves the function at once with `value`; in a function with no `->`, a bare `return` leaves it with nothing. |
| `reveal` | [reveal/](reveal/README.md) | 42 | `reveal(value)` makes a secret value public, on purpose and visibly: it is the one way out of the compiler's tracking of secrets, and… |
| `secret` | [secret/](secret/README.md) | 42 + 1 matrix | `secret` marks a field, a variant's field, a parameter or a result (`-> secret T`) that holds a secret. |
| `select` | [select/](select/README.md) | 90 + 2 matrices | `select { arms }` waits on several channels at once and runs the arm of the first wait that can go on. |
| `site_id` | [site-id/](site-id/README.md) | 28 | `site_id() -> Int` gives the id of the place the running hook was called from. |
| `spawn` | [spawn/](spawn/README.md) | 54 + 5 matrices | `spawn` starts a task and gives a `Task<T>`; `.wait()` gives its result as `T ! Error`. |
| `spawn process` | [spawn-process/](spawn-process/README.md) | 53 | `spawn process f(args)` runs a call of a function in an operating-system process of its own. |
| `template` | [template/](template/README.md) | 52 | Text in backticks is a **template**: any expression inside `{…}` is filled in, shown as `print` shows it, and the escapes `\n`, `\r`,… |
| `test` | [test/](test/README.md) | 62 + 1 matrix | `test "name" { … }`, at the start of a top-level line, is a hand-written test: a story across several calls. |
| `timeout` | [timeout/](timeout/README.md) | 76 + 4 matrices | `.timeout(d)` gives any call, and the waits `task.wait()`, `receive.take()` and `send.put(v)`, a time limit `d`, a `Duration`. |
| `try` | [try/](try/README.md) | 66 + 1 matrix | `try call` gives the call's value, or passes its error on to the caller. |
| `tuple-assignment` | [tuple-assignment/](tuple-assignment/README.md) | 31 + 1 matrix | One `=` sets several places, written as a tuple on each side: `(a, b) = (b, a)`. |
| `unsafe` | [unsafe/](unsafe/README.md) | 39 | `unsafe { … }` turns off safety checks for a block, to work with raw memory: `Ptr<T>`, `alloc`, `free`, `read`, `write`, C's pointer… |
| `use` | [use/](use/README.md) | 34 | `use` brings a module, names from a module, a standard library module or a dependency into a file: `use orders`… |
| `uses` | [uses/](uses/README.md) | 54 | `uses` lists the capabilities a function, method or function type may use: `fn save(o: Order) ! DbError uses Fs`. |
| `while` | [while/](while/README.md) | 48 + 1 matrix | `while cond { … }` repeats while a `Bool` condition holds; `while true { … }` is an endless loop. |
| `within` | [within/](within/README.md) | 72 + 3 matrices | `spawn f(x) within d` gives the task `d`, a `Duration`, to finish. |
| `workspace` | [workspace/](workspace/README.md) | 14 | A workspace is several packages in one repository. |
