# kavach-toml/capabilities

`[capabilities] default`: what every function of the package may use without writing `uses` ([8.1](../../../../docs/spec/08-capabilities-and-agents/01-capabilities.md), rule 7). Left out, it is `["Console"]`. A `pub` function that prints under `default = []` without `uses Console` is the conformance test [no-default-capabilities](../../../conformance/08-capabilities/no-default-capabilities/src/main.kav).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-default-left-out](basic-default-left-out.kav) | basic | positive | the default is `["Console"]` |
| [basic-default-empty-with-uses](basic-default-empty-with-uses.kav) | basic | positive | `default = []` with `uses Console` written |
| [forms-default-several](forms-default-several.kav) | forms | positive | several defaults: `Console` and `Env` |
| [misuse-default-not-allowed.cases.toml](misuse-default-not-allowed.cases.toml) | misuse | negative, 3 rows | `System.critical`, `Approvals` and `Foreign` can't be defaults |
| [misuse-unknown-key.cases.toml](misuse-unknown-key.cases.toml) | misuse | negative, 3 rows | keys the section doesn't have |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 5 rows | lists of one, two, three and more capabilities, in any order |
| [places.cases.toml](places.cases.toml) | places | positive, 3 rows | `[capabilities]` in a workspace root, a member, or both: each package's own |
| [mix.matrix.toml](mix.matrix.toml) | mix | positive | each `default` with a function that writes `uses` or leaves it to be inferred, reading `[env.vars]` |
| [edges-default-empty-main-and-private](edges-default-empty-main-and-private.kav) | edges | positive | `default = []`: `main` and a private function still print |
| [recipes-pure-pricing](recipes-pure-pricing.kav) | recipes | positive | a pricing package whose pub functions are pure |
| [recipes-env-for-every-function](recipes-env-for-every-function.kav) | recipes | positive | `Env` in `default`, read by `pub` functions without `uses` |
| [recipes-a-report-that-says-it-prints](recipes-a-report-that-says-it-prints.kav) | recipes | positive | `default = []`, one function with `uses Console` |
| n/a | types | | `default` takes a list of capability names only (10.11); another type isn't covered (group README) |
| n/a | nest | | `[capabilities]` has no sub-section (10.11) |
| n/a | chain | | a setting gives no value that feeds a next call |
| n/a | fails | | the defaults are checked when compiling (8.1): nothing about them fails while running |
| n/a | layout | | TOML's own layout (spaces, comments, blank lines) is read by the TOML reader; the tool's layout variants rewrite Kavach code only |
| [stages-effect-in-a-function-never-called](stages-effect-in-a-function-never-called.kav) | stages | negative | `default = []`: a print in a function never called is refused by `check` |
