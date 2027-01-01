# 10.9 Running code quickly

Kavach compiles to native machine code, but trying code should feel as quick as a scripting language.

| You want to run | Do this |
|---|---|
| One file | `kavach run hello.kav`: compiles it in memory with the fast backend and runs it. No project needed (1.3). |
| One file, again on every save | `kavach run --watch hello.kav` |
| One file, as a program to ship | `kavach build hello.kav`: writes the executable `hello` (`hello.exe` on Windows) in the current folder. `-o path` names it; on Windows `.exe` is added to a name that doesn't end in it. |
| One function | `kavach run orders.kav --fn total_paid`: runs a function that takes no arguments |
| A few lines, interactively | `kavach repl`: type code, see each result at once. Earlier lines stay defined. |
| One expression | `kavach eval "[1, 2, 3].sum(n => n)"` prints `6` |
| A function's examples | `kavach test orders.kav --fn total_paid` runs its `example` lines and generated tests (chapter 11) |

`--fn` in detail:

- **`kavach run file --fn name`** runs the program's function `name` instead of `main`, after the module's constants, as `main` runs. Then it prints what the function gave, as `print` would, unless it gave `()` (for a maintainer's review). The result of a `-> secret T` function prints as `<secret>` (8.7). A function that fails ends the run as a `main` that fails does (5.8). `kavach run --native file --fn name` runs it as native code, with the same output.
- **`kavach test file --fn name`** runs that function's `example` lines, its found cases and its generated tests, and nothing else: no `test` block and no other function. A method is named with its type: `--fn Order.total`.
- **Which `name`:** the one in the file given, when it is a module of a project; with the project's main file, or no file, the first one in the whole program for `run`, and each one for `test` (11.9).
- **`kavach test file --test "name"`** runs only the `test` block of that name: no example, generated test or other block.
- **A name the program doesn't declare**, a function for `--fn` or a `test` block for `--test`, is an error that names it, and so is, for `run`, a function that takes arguments: `error: kavach run --fn: total_paid takes arguments; it runs a function that takes none`. Each ends with exit code 1, as a program that doesn't check does (10.5).

```kavach
fn total_paid() -> Int
    example total_paid() == 30
{
    [10, 20].sum(n => n)
}
```

```
$ kavach run orders.kav --fn total_paid
30
$ kavach test orders.kav --fn total_paid
✓ total_paid: example total_paid() == 30
1 passed, 0 failed
...
```

`kavach eval` in detail:

- **`kavach eval "<expression>"`** checks and runs the program `fn main() { print(<expression>) }` in the interpreter, outside a project alone, with the default settings; in one, with its modules (13.14). It needs no `use`. It prints the value as `print` would, and ends with the program's exit code. An expression with an error is shown as `kavach check` shows one, at `eval.kav`, with exit code 1 (for a maintainer's review).

```
$ kavach eval "[1, 2, 3].sum(n => n)"
6
```

In the editor (Phase 2, with the language server):

- A **▶ Run** button appears above `fn main`, every `test` and every `example` line. Above `fn main` it runs `kavach run file`; above an `example` line, `kavach test file --fn name` for that line's function; above a `test` block, `kavach test file --test "name"`.
- **Run selection** runs the selected lines in a REPL and shows the result next to the code.
- Output of `print` appears in the editor's output panel, not a separate terminal.

*Not built yet:* **Run selection**, which waits for `kavach repl`.

The REPL and `--watch` use the same compiler as `kavach build`, so code behaves exactly the same when it ships.
