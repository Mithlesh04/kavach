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

**Contextual keywords** are keywords only in one place, and ordinary names everywhere else:

| Word | Keyword only in |
|---|---|
| `result` | `ensure` and `example` clauses: the return value (7.2) |
| `fails` | `example` clauses: the expected error (7.6) |
| `fix` | `deprecated` declarations: the replacement call (12.6) |
| `context` | After a `try` expression: text added to a passed-on error (5.7) |
| `can`, `limit`, `approve`, `model`, `on` | At the start of a line inside an `agent` body (8.3) |
| `when`, `by` | Inside an `approve` rule (8.3) |
| `per` | Inside a `limit` rule: the time window (8.3) |
| `hook` | Before `fn`: the function is a hook (3.11) |
| `provide` | At the start of an expression, before a type's name and `=`: a provided value, `provide Theme = dark { … }` (3.12) |
| `inout` | Before a parameter's name: the function changes the caller's variable (3.9) |
| `is` | Between a value and a type: `x is Circle`, a type check that narrows `x` (2.15) |
| `distinct` | After `type Name =`, before a type: a distinct type, `type RequestId = distinct String` (2.21) |
| `without`, `only` | In a type, after a record or union type, before field names, member types or variant names: `User without password`, `Item only Int` (2.24). `u.without(password)`, `u.only(id)` and a `partial` value's `has(nick)` are methods |
| `partial` | In a type, before a record type: every field may be left out, `partial User` (2.24) |
| `union` | Inside an `extern` block, before a name and `{`: a C union (10.7) |
| `select` | At the start of an expression, before `{`: a wait on several channels, `select { … }` (9.10) |
| `after` | At the start of an arm of a `select`, before a `Duration`: the arm that runs when the time passes, `after 5.seconds => …` (9.10) |
| `test` | At the start of a line at a file's top level, followed by text in quotes: a test block, `test "adds two numbers" { … }` (11.8). Everywhere else it is an ordinary name: `fn test()`, `const test = …` (a maintainer, 2026-11-27) |
