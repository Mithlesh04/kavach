# reveal

`reveal(value)` makes a secret value public, on purpose and visibly: it is the one way out of the compiler's tracking of secrets, and `kavach audit` lists each use. Only the value inside the call is revealed: anything else made from the secret stays secret, a method of a secret gives a secret whatever its lambda returns, and a field marked `secret` still prints as `<secret>`. A value read with `env` is a secret too. Spec [8.7](../../../../docs/spec/08-capabilities-and-agents/07-secrets.md), [10.13](../../../../docs/spec/10-modules-and-packages/13-environment-variables.md), [1.10](../../../../docs/spec/01-basics/10-printing.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-a-secret-field](basic-a-secret-field.kav) | basic | positive | a secret field revealed into a plain `const` |
| [forms.cases.toml](forms.cases.toml) | forms | positive, 5 rows | around a method's result, before the method, around a slice, inside a template, around a comparison |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 6 rows | a `-> secret` result, a `secret` parameter, a `const` and a `let` set from a secret, a list and a tuple holding one |
| [types.cases.toml](types.cases.toml) | types | positive, 9 rows | `Int`, `Float`, `Bool`, `String`, `Char`, `[Int]`, `Int?`, a tuple, `Bytes` |
| [nest.cases.toml](nest.cases.toml) | nest | positive, 5 rows | in arithmetic, a comparison, a plain parameter's argument, a list literal, an `if` branch |
| [places.cases.toml](places.cases.toml) | places | positive, 5 rows | a record's method, a `match` arm, a `for` loop, a lambda, a spawned task |
| [mix-optional-pins-in-a-loop](mix-optional-pins-in-a-loop.kav) | mix | positive | an optional secret field read with `if let` in a `for`, only a check revealed |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | `none`, 10 000 characters, a line break inside, the smallest `Int`, an empty list |
| [misuse.cases.toml](misuse.cases.toml) | misuse | negative, 4 rows | no argument, two arguments, one part revealed and the other not, inside a lambda over a secret list |
| [recipes-masked-card-in-a-receipt](recipes-masked-card-in-a-receipt.kav) | recipes | positive | only a card's last four digits on a receipt |
| [chain: secret/chain.cases.toml](../secret/chain.cases.toml) | chain | positive, 4 rows | methods then `reveal`, `reveal` then methods: already in the `secret` folder, linked, not copied |
| n/a | layout | | made by the tool from the cases above; no line break changes what is revealed |
| n/a | fails | | secrets are tracked when compiling (8.7), and `reveal` only lets a value through, so it fails in no way while running |
| n/a | stages | | the rules are checked when compiling and are the same at every stage; `debug(reveal(…))`, left out of native code (1.10), prints the file's name, which a case can't fix |

Not written, as the spec doesn't say: `reveal` of a value that isn't secret. Already a conformance test: [reveal-lets-a-secret-through](../../../conformance/08-capabilities/reveal-lets-a-secret-through.kav) (in a template). `reveal` of a value read with `env` is in [env](../env/README.md).
