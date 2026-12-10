# std.random.bytes

`random.bytes(n: Int) -> Bytes uses Random`: `n` random bytes, `n` from 0 to 65,536 (a `require`); for more, call it again. Spec [14.15](../../../../docs/spec/14-standard-library/15-random.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-sixteen-bytes](basic-sixteen-bytes.kav) | basic | positive | 16 bytes |
| [forms-named-argument](forms-named-argument.kav) | forms | positive | `n:` by name |
| n/a | layout | | made by the tool from other cases |
| [inputs-a-variable-and-an-expression](inputs-a-variable-and-an-expression.kav) | inputs | positive | a variable, an expression |
| n/a | types | | it takes `Int` and gives `Bytes` only |
| [nest-in-arithmetic](nest-in-arithmetic.kav) | nest | positive | the length in arithmetic |
| [chain-joined-bytes](chain-joined-bytes.kav) | chain | positive | two calls joined |
| [places-in-a-for-loop](places-in-a-for-loop.kav) | places | positive | in a `for` loop |
| [mix-as-base64-text](mix-as-base64-text.kav) | mix | positive | written as base64 |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 2 rows | 1, 65,535 |
| [misuse-no-count](misuse-no-count.kav) | misuse | negative | no count |
| [fails-a-negative-count](fails-a-negative-count.kav) | fails | failure | -1 |
| [recipes-a-session-id](recipes-a-session-id.kav) | recipes | positive | a session id for a cookie |
| [recipes-a-salt-for-each-user](recipes-a-salt-for-each-user.kav) | recipes | positive | a 16-byte salt per user |
| [recipes-a-six-digit-pin](recipes-a-six-digit-pin.kav) | recipes | positive | a PIN of six digits from bytes |
| [stages-a-known-negative-count](stages-a-known-negative-count.kav) | stages | negative | -1 known while compiling is refused; worked out while running it panics ([fails-a-negative-count](fails-a-negative-count.kav)) |

0, 33, 65,536 and 65,537: conformance [random-bytes-have-the-asked-length](../../../conformance/14-standard-library/random-bytes-have-the-asked-length.kav), [random-bytes-are-at-most-64-kib](../../../conformance/14-standard-library/random-bytes-are-at-most-64-kib.kav).
