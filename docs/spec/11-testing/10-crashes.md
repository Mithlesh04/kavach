# 11.10 Crashes: found, explained, fixed

Kavach has no exceptions (decision [0007](../../decisions/0007-errors-as-values.md)). A crash is a **panic** (5.6), and a panic is always a bug. When a generated scenario panics, `kavach test` does not stop at "it crashed". It shows the smallest input that causes it and **suggests concrete fixes**, each with when to choose it:

```
✗ average: panicked (division by zero)
    stats.kav:14   total / items.len()
  smallest failing input: items = []

  How to fix (pick one):
    1. Return an error. Change the signature to `-> Int ! StatsError` and add:
         if items.is_empty() { fail StatsError.EmptyList }
       Choose this if an empty list can come from users, files, the network or AI.
    2. Forbid it. Add: require not items.is_empty()
       Choose this if an empty list here is always a bug in the calling code.
    3. Use a default. Add: if items.is_empty() { return 0 }
       Choose this if 0 is a correct answer for an empty list.

  Apply one: kavach fix stats.kav:14 --option 1   (or the editor's quick fix)
```

*Not built yet:* the `Apply one:` line, and `kavach fix file:line --option N`, which applies one suggestion.

Fixes are **never applied automatically**. The developer picks one, because only they know what the input means.

### The rule behind the suggestions

| If the bad value can come from… | Then… | Because |
|---|---|---|
| Outside: users, files, network, AI answers | **return an error** (`! E`, `fail`) | It will happen in production; callers must handle it, and the compiler makes them |
| Only from a bug in our own code | **add a `require`** | The caller has the bug; the contract points to it |
| Nowhere, if a safe default exists | **use the default** | No error to handle at all |

### Suggestions for each kind of crash

| Crash | Suggested fixes |
|---|---|
| Index out of range: `list[i]` | `list.get(i)` with `??` or `if let`; or `require i < list.len()` |
| `.unwrap()` on `none` | `if let`, `match`, or `?? default`; or return an error |
| Integer overflow | A `require` that bounds the inputs; a wider type, when there is one (`Int` for `Int32` and the smaller types); the checked method of the operator that overflowed (`a.checked_mul(b)` for `a * b`), which returns `none` on overflow. The message and the input shown are the smallest failing input's |
| Division by zero | `require divisor != 0`; or return an error; or a default |
| A called function's `require` failed | Copy that `require` onto this function, or check the value before the call |
| Time budget exceeded | Show the loop or recursion that did not end, and the input that caused it |
| Explicit `panic("…")` | Turn it into an error variant if the situation can happen in production |

### Finding crash points before running

`kavach audit --panics` lists every place in the program that **can** panic: indexing, `.unwrap()`, division, explicit `panic`, and calls to functions with a `require`. For each one it shows whether generated tests or a contract shows it is safe:

```
stats.kav:14    total / items.len()   ✗ crashes for items = []
orders.kav:31   orders[0]             ✓ safe: require not orders.is_empty()
report.kav:9    config.unwrap()       ? never reached by generated tests
3 places can panic   1 ✗   1 ✓   1 ?
```

- **What is listed.** The program's own code, not the standard library's, a `test` block's or a contract's. A place that surely can't panic is left out: `n / 2`, a division of floats, a slice (2.19), and a dict's `d[key]`, which gives `none` (2.2). So is a place whose only risk is an overflow, which any arithmetic has.
- **`✗`: a call panicked there.** It shows the smallest input found, `items = []`, or the call when the crash is in a function that call reaches: `for first([])`. A crash the calls find anywhere else, an overflow or a broken `ensure`, is listed too, with its message.
- **`✓`: calls reached it and none panicked.** When a `require` of its function speaks of the value, that is shown. Otherwise the line says how much was tried: `no crash in 200 generated calls`, or `no crash in the agents' scenarios` (11.6). It is evidence, not a proof.
- **`?`: no call reached it.** Code only `main` runs is here, and code behind a condition no generated value met. An `example` or a smaller function brings it in reach.
- **The calls** are those of `kavach test`: found cases first (11.4), then `[test] cases` generated ones for each function (11.2). Unlike there, a function is called on after a crash, so one crash hides no other. The seed is fixed, so the same program gives the same answer.

The exit code is 1 when a line has `✗`, else 0, so a team can require zero `✗` lines before a release. `--format json` prints one line of JSON for each place, in the list `crashes`, `safe` or `never reached`.

### In production

If a crash still reaches production, it stays contained: a panic stops only the task it happened in (5.6). An agent handler that panics is logged in the audit log, and the agent keeps serving other requests. The panic message includes the inputs, so the case can be added as a found case (11.4) and the bug fixed for good.
