# compiler/interp/src/testing

Generated tests for `kavach test` (spec [chapter 11](../../../../docs/spec/11-testing/README.md)): every function is called with generated arguments that meet its `require`; a panic, a broken `ensure` or a broken invariant is a failure. A case past its time budget, or one that asks for more than Kavach makes in one go, is listed as too slow or too big instead, and not shrunk (11.9).

| File | Job |
|---|---|
| `mod.rs` | The run: found cases first, generated cases, the report |
| `options.rs` | What `kavach test` is told: which tests run, and how many cases |
| `targets.rs` | Which functions are called and how their arguments are made; the others listed as not generated, with why (11.2) |
| `fill.rs` | Generic code: the built-in types put in for its type parameters, the first two that meet each one's bounds (11.2) |
| `values.rs` | Generators: edge cases first, then seeded random values (11.3) |
| `decimals.rs` | Generated decimals, a `Decimal<digits: d, places: p>` among them (2.1, 11.3) |
| `rng.rs` | The seeded random number generator: the same seed gives the same values (11.9) |
| `shrink.rs` | Smaller values, to find the smallest failing input (11.4) |
| `found.rs` | The `tests/found/*.kavf` format: writing and reading calls (11.4) |
| `fixes.rs` | The words of the fixes for each kind of crash (11.10) |
| `fix_edits.rs` | The ways to fix one crash, each with what `kavach fix file:line --option N` writes for it, where Kavach can write it (11.10) |
| `fix_code.rs` | The code it writes, and where: a contract line, an early `return`, a default |
| `fix_spot.rs` | The expression and the statement a crash is in, and the names an expression reads |
| `panics.rs` | `kavach audit --panics`: what the calls show of each place that can panic (11.10) |
| `panic_sites.rs` | Those places |
| `keep.rs` | `kavach test --keep`: found cases that now pass, as `example` clauses (11.4) |
| `explore.rs` | Agents explored (11.6): scenarios of generated events, the clock moved and approvals answered, and the checks each scenario must pass |
| `explore_report.rs` | An agent's exploration report: a line for each limit rule and `approve`, and the findings |
| `native.rs` | Examples and `test` blocks that reach C (11.2): set aside, run by the native runner `kavach` gives, and their results put back in their places in the report |
| `printed.rs` | What a test and the tasks it starts print, kept apart from the report |
| `unreturned.rs` | The report's `never reached` part: the variants of an error type the program never makes (11.7) |
| `tests.rs` | The report on whole programs: the smallest failing input, its message and its fixes (11.7, 11.10) |
| `tests/agents.rs` | The report on explored agents: tasks, secrets, rules reached, limited numbers (11.6) |

Only the program's own functions are tested, not the standard library modules every program has. Generic functions and methods of generic types are called once for each filling of their type parameters with built-in types. Functions that can't be called with generated values are listed as not generated, with the reason (spec 11.2): generic ones whose bounds no built-in type meets, those taking values with no generator, those using a capability with no fake, and C functions and what reaches them.
