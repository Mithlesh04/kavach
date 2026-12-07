# habits/go

What people used to Go write in Kavach. Each `misuse` case is refused with the code spec [13.6](../../../../docs/spec/13-ai-tooling.md#136-errors-that-carry-their-fix) gives it, and its `Fix:` is the Kavach way. Each `recipes` case is a common Go snippet, written in Kavach.

Errors as values, tasks that are cheap to start, no inheritance and interfaces kept small are Go's ideas in Kavach too. A type goes after a `:`, and a function's result after `->`.

| Case | Category | Check | About |
|---|---|---|---|
| [misuse-habits.cases.toml](misuse-habits.cases.toml) | misuse | negative, 6 rows | `nil`, `fmt.Println`, `append`, `var`, `float64`, `strconv.Itoa` |
| [recipes-range-with-index](recipes-range-with-index.kav) | recipes | positive | `for i, name := range names` becomes `for (i, name) in names.enumerate()` |
| [recipes-errors-as-values](recipes-errors-as-values.kav) | recipes | positive | `if err != nil { continue }` becomes `catch e => { … continue }` |
| [recipes-goroutines-are-tasks](recipes-goroutines-are-tasks.kav) | recipes | positive | `go f(x)` becomes `spawn f(x)`, read with `.wait()` |
| [usage: list/len/misuse-len-function](../../list/len/misuse-len-function.kav) | misuse | usage | `len(xs)`: already a usage case, linked, not copied |
| [usage: string/len/misuse-len-as-a-function](../../string/len/misuse-len-as-a-function.kav) | misuse | usage | `len(text)` |
| [usage: dict/len/misuse-len-function](../../dict/len/misuse-len-function.kav) | misuse | usage | `len(stock)` |
