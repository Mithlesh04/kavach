# kavach-toml/capabilities

`[capabilities] default`: what every function of the package may use without writing `uses` ([8.1](../../../../docs/spec/08-capabilities-and-agents/01-capabilities.md), rule 7). Left out, it is `["Console"]`. A `pub` function that prints under `default = []` without `uses Console` is the conformance test [no-default-capabilities](../../../conformance/08-capabilities/no-default-capabilities/src/main.kav).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-default-left-out](basic-default-left-out.kav) | basic | positive | the default is `["Console"]` |
| [basic-default-empty-with-uses](basic-default-empty-with-uses.kav) | basic | positive | `default = []` with `uses Console` written |
| [forms-default-several](forms-default-several.kav) | forms | positive | several defaults: `Console` and `Env` |
| [misuse-default-not-allowed.cases.toml](misuse-default-not-allowed.cases.toml) | misuse | negative, 3 rows | `System.critical`, `Approvals` and `Foreign` can't be defaults |
| [misuse-unknown-key.cases.toml](misuse-unknown-key.cases.toml) | misuse | negative, 3 rows | keys the section doesn't have |
| [stages-effect-in-a-function-never-called](stages-effect-in-a-function-never-called.kav) | stages | negative | `default = []`: a print in a function never called is refused by `check` |
