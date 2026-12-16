# 11.9 Running tests

| Command | Does |
|---|---|
| `kavach test` | Replay found cases, run examples, generate tests, run `test` blocks |
| `kavach test --deep` | Many more generated cases; for CI at night or before a release |
| `kavach test --seed 4211` | Repeat an exact run |
| `kavach test file --fn total` | Only that function's examples, found cases and generated tests (10.9) |
| `kavach test file --test "name"` | Only the `test` block of that name (10.9) |
| `kavach test --real-ai` | Also the `test` blocks with `with Ai = real`, which ask a real model and cost money (11.8); without it they are skipped |
| `kavach test --changed` | Only what is affected by uncommitted changes (12.3) |

**Which tests run.** In a project, every command above without a file runs the whole project's, and a file narrows it to that file's. The project is checked whole either way, so a module's tests may call the modules it uses:

| Command | Runs |
|---|---|
| `kavach test`, in the project or a folder of it | Every module of `src/` with its `name.test.kav`, and every file of `tests/` (11.8) |
| `kavach test src/main.kav`, or a library's `src/lib.kav` | The same: the file a program starts at stands for the whole |
| `kavach test src/orders.kav` or `src/orders.test.kav` | The module `orders`: its examples, generated tests and found cases, and the `test` blocks of both files |
| `kavach test tests/refund.kav` | That file alone |
| `kavach test fee.kav`, a file in no project | That file alone |
| `kavach test` at a workspace's root | Each member in turn, as in its own folder (10.14) |

`--fn` and `--test` pick from what the rest of the command runs.

```
$ kavach test src/orders.kav --fn total_paid
✓ total_paid: example total_paid([]) == 0
```

A test or an `example` that runs past sixty times `time_budget` (a minute by default) is stopped, and `kavach test` names it and fails, so one waiting for something that never comes can't hang the run. A generated case stopped there, as on a slow machine before its budget of work runs out, is too slow for the budget, as above, and the run goes on.

Under `kavach test` (generated cases, examples and `test` blocks, in both engines), `std.tensor`'s making functions ask for at most 1 GB, not the machine's memory (5.10): a bigger shape fails with a `MemoryError` at once, and a generated case is then too big for one go, as above.

After its results, `kavach test` names what no person has checked: each function with no `ensure` or `example` ("weakly tested": only checked for panics; a `require` limits its inputs but checks no result), and each module with nothing written to check it, no `example`, `ensure`, `invariant` or `test` block in it or in its `name.test.kav` (11.8). Generated tests still try such code, but only for panics; the list says where a person should look first.

```
weakly tested (no contract or example; only checked for panics):
  src/orders.kav:14   note
nothing checked by hand (no example, ensure, invariant or test) in:
  src/billing/invoice.kav
```

Every run prints its seed, on a line of its own before the generated tests' results: `seed 4211`. The same seed and the same code always give the same result. So the time budget is counted in work done (loop rounds and calls, a lambda's too, scaled from `time_budget`), not in seconds, which would vary between machines.

A generated case past its time budget is listed, not failed (11.2), and counted in the summary:

```
! count_to: too slow for the budget (11.9): count_to(-1)
1 function   0 ✓   0 ✗   1 too slow   0 weakly tested
```

```toml
[test]
cases = 200              # generated cases per function (default 200)
deep_cases = 10_000      # with --deep
time_budget = "1s"       # per function call
```
