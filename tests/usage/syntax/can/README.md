# can

`can` lists what an agent's handlers may touch: built-in capabilities and declared ones, whole (`Payments`) or per method (`Payments.refund`). An agent gets no defaults, and a handler that needs anything not listed, also through the functions it calls, is a compile error. Spec [8.3](../../../../docs/spec/08-capabilities-and-agents/03-agents.md), [8.1](../../../../docs/spec/08-capabilities-and-agents/01-capabilities.md) rule 7.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-console-in-a-handler](basic-console-in-a-handler.kav) | basic | positive | `can Console` lets a handler print |
| [forms.cases.toml](forms.cases.toml) | forms | positive, 4 rows | built-in and declared, whole and per method, several |
| [places-through-a-helper](places-through-a-helper.kav) | places | positive | a helper the handler calls prints |
| [mix-limit-on-a-granted-method](mix-limit-on-a-granted-method.kav) | mix | positive | a granted method with a `limit` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | no `can` line, a whole capability with both methods called, a method granted and never called, a built-in never used |
| [misuse-other-method-not-granted](misuse-other-method-not-granted.kav) | misuse | negative | one method granted, another called |
| [stages-literal-past-a-limit](stages-literal-past-a-limit.kav) | stages | failure | can is checked while compiling, but a limit only when the call runs: a handler that passes 90, written out, past amount <= 50 compiles, and the call is refused with Denied. |
| [recipes-least-access-clerk](recipes-least-access-clerk.kav) | recipes | positive | a clerk granted only the one method it calls, and the console |
| n/a | layout | | made by the tool from the cases above; `can` is a keyword only at the start of a line in an agent (1.6), and every case keeps it there |
| n/a | inputs | | `can` takes capability names, written out, never values; every way to write them is in [forms.cases.toml](forms.cases.toml) |
| n/a | types | | `can` names capabilities, not values, so it takes and gives no type (8.3) |
| n/a | nest | | `can` is a line of an agent's body only (8.3): it holds nothing, and nothing but an agent holds it |
| n/a | chain | | `can` is a declaration and gives no value to chain |
| n/a | fails | | `can` is checked while compiling (8.3); a call refused while running is refused by a `limit` or an `approve`, as [stages-literal-past-a-limit](stages-literal-past-a-limit.kav) shows |

Already in the conformance tests: a handler that needs what `can` doesn't list, agents get no defaults, `Approvals` can't be in `can` ([tests/conformance/08-capabilities](../../../conformance/08-capabilities/README.md)).
