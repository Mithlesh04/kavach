# operator.default

`a ?? b` gives the optional `a`'s value, or `b` when `a` is `none`. It binds loosest of all and groups from the right.

Spec: [2.7 Optionals](../../../../docs/spec/02-types/07-optionals.md). Usage cases written from the spec; the rules themselves are checked in [tests/conformance/02-types](../../../conformance/02-types/).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-guest-name](basic-guest-name.kav) | basic | positive | `a ?? b` gives the optional's value when it has one, else the default on the right. |
| [types.cases.toml](types.cases.toml) | types | positive, 10 rows | `??` on an optional of each type |
| [nest-chain-right-to-left](nest-chain-right-to-left.kav) | nest | positive | `a ?? b ?? c` groups from the right, so the first value present wins. |
| [nest.cases.toml](nest.cases.toml) | nest | positive, 5 rows | `??` binds loosest |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | 0, false, empty text and an empty list are values |
| [misuse-default-of-another-type](misuse-default-of-another-type.kav) | misuse | negative | The default after `??` must fit the optional's type: an Int can't stand in for a String. |
| [recipes-port-setting](recipes-port-setting.kav) | recipes | positive | A setting read from a dict falls back to a default port when the key is missing. |
| n/a | stages | | whether the left side is `none` is a value of the run; the spec gives `??` no rule that changes with the stage (2.7) |
