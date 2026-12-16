# 1.6 Keywords

```
agent       and         arena       as          assert      break
capability  catch       const       continue    deprecated  else
ensure      example     extend      extern      fail        false
fn          for         if          in          infinity    interface
invariant   let         match       none        not         or
pub         require     return      secret      self        spawn
true        try         type        unsafe      use         uses
var         while       with
```

`var` is reserved so that writing it gives a clear error (1.4); it declares nothing. A keyword used as a name is one error (`syntax`, 13.6) that says so and suggests another name: `` `while` is a keyword, so it can't name a function: choose another name ``. The compiler reads on past it, so the rest of the file is still checked:

```kavach
fn while(n: Int) -> Int {    // error: `while` is a keyword, so it can't name a function
    n + 1
}
```

**Contextual keywords** are keywords only in one place, and ordinary names everywhere else: a variable, a parameter, a field, a function or an argument may be called `on`, `test` or `model` ([1.15](15-reusing-names.md)). The place is always one where a name couldn't stand, so no program reads two ways, except in the spots listed below the table.

| Word | Keyword only in |
|---|---|
| `result` | `ensure` clauses: the return value (7.2) |
| `fails` | `example` clauses: the expected error (7.6) |
| `fix` | `deprecated` declarations, after the message: the replacement call (12.6) |
| `context` | After a `try` expression: text added to a passed-on error (5.7) |
| `where` | After a method's parameters or result: a bound, `where T: Floating` (2.9) |
| `can`, `limit`, `approve`, `model`, `settings`, `on` | At the start of a line inside an `agent` body (8.3) |
| `approve` | Before `when`, inside a `can`'s block of rules (8.3) |
| `when`, `by` | Inside an `approve` rule (8.3) |
| `per` | Inside a `limit` rule, in a `limit` block or a `can`'s: the time window (8.3) |
| `sum`, `count`, `tokens`, `cost`, `held` | Inside a `limit` rule, in a `limit` block or a `can`'s: what has been used so far (8.3) |
| `within` | After `spawn` and its work, and in an `approve` rule: a time limit, `spawn search(q) within 5.seconds` (9.6, 8.3) |
| `on` with `cores`, `threads`, `cpu` or `gpu` | Before a `for` or a value: where it runs, `on cores for x in xs { … }`, `on gpu(1) xs.map(f)` (4.9) |
| `thread`, `cores`, `process` | Right after `spawn`, before a name, a block or a space and `(`: how the task runs, `spawn thread work()` (9.8) |
| `hook` | Before `fn`: the function is a hook (3.11) |
| `gpu`, and `vertex`, `fragment` or `kernel` after it | Before `fn`: the function runs on the GPU, `gpu fn`, `gpu kernel fn` (15.1, 15.3, 15.7) |
| `audited` | Before `fn`: the function may make a tag's value by hand (10.15) |
| `literal` | At the start of a declaration, before a name and `:`: a tag, `literal sql: Query check check_sql` (10.15) |
| `check`, `param`, `schema`, `language` | Inside a `literal` declaration (10.15) |
| `provide` | At the start of an expression, before a type's name and `=`: a provided value, `provide Theme = dark { … }` (3.12) |
| `inout` | Before a parameter's name: the function changes the caller's variable (3.9) |
| `is` | Between a value and a type: `x is Circle`, a type check that narrows `x` (2.15) |
| `distinct` | After `type Name =`, before a type: a distinct type, `type RequestId = distinct String` (2.21) |
| `without`, `only` | In a type, after a record or union type, before field names, member types or variant names: `User without password`, `Item only Int` (2.24). `u.without(password)`, `u.only(id)` and a `partial` value's `has(nick)` are methods |
| `partial` | In a type, before a record type: every field may be left out, `partial User` (2.24) |
| `json` | After a type's name (and its parameters and interfaces), before `camel`: the record's fields have camelCase names in JSON, `type Event json camel { … }` (2.12) |
| `camel` | After that `json` (2.12) |
| `library` | After `extern c`, before a name: a C library loaded while the program runs (10.7) |
| `union` | Inside an `extern` block, before a name and `{`: a C union (10.7) |
| `read`, `out` | In parentheses after `pub`: `pub(read)`, `pub(out)` (10.1) |
| `ok`, `err` | In a pattern, before `(`: the two results of a call that can fail, `ok(user) => …` (5) |
| `select` | At the start of an expression, before `{`: a wait on several channels, `select { … }` (9.10) |
| `after` | At the start of an arm of a `select`, before a `Duration`: the arm that runs when the time passes, `after 5.seconds => …` (9.10) |
| `test` | At the start of a line at a file's top level, followed by text in quotes: a test block, `test "adds two numbers" { … }` (11.8). Everywhere else it is an ordinary name: `fn test()`, `const test = …` (a maintainer, 2026-11-27) |
| `approvals`, and `yes` or `no` in its list | After a test's name: its answers to approval requests, `approvals: [yes, no]` (11.8) |
| `fake`, `real` | After `with` and a capability in a `test`: the built-in fake, or a real model (11.8) |

**Where a spot could be read two ways,** the keyword wins, and an error there names both readings:

| Written | Read as | To use the name, write |
|---|---|---|
| `if select { … }`, `match select { … }` and `while select { … }`, with a variable `select` | A `select` wait | `if (select) { … }` |
| `test "adds" { … }` at the top level, with a tag `test` | A test block | `const t = test"adds"` |
| `with Fs = fake`, with a constant `fake` | The built-in fake | Another name for the constant |
| `sum(amount)` in a `limit` rule, with a function `sum` | What the agent has used | Another name for the function |
| `result` in an `ensure`, with a constant `result` | The value returned | Another name for the constant |
| `spawn thread (x)`, with a function `thread` | A task on its own thread | `spawn thread(x)`, with no space |

A few words of other languages (`class`, `def`, `import`, `public`, `private`, `async`, `await`, `switch`, `throw`, `elif`) are refused, with Kavach's way, only where they are written as in that language (13.6): `import json`. Elsewhere they are ordinary names.
