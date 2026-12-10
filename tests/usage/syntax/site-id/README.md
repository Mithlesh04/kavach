# site_id

`site_id() -> Int` gives the id of the place the running hook was called from. It is a prelude function (10.2) that only a hook's own body may call, not a lambda or `spawn` inside it; to use the id in a lambda, keep it in a `const` first. Places are numbered 1, 2, 3 in the order they are written, a hook called from a hook has `outer * 1_000_003 + n`, and a keyed call hashes its key into the id. Spec [3.11](../../../../docs/spec/03-functions.md#311-hooks). The rules of hooks themselves are in [hooks](../hooks/README.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-first-place-is-one](basic-first-place-is-one.kav) | basic | positive | the first place a hook is called from is 1 |
| [types-an-int](types-an-int.kav) | types | positive | the id is an `Int`, kept in a typed `const` and used in arithmetic |
| [nest.cases.toml](nest.cases.toml) | nest | positive, 6 rows | in a template, arithmetic, a comparison, a tuple, a record, an `if` condition |
| [chain.cases.toml](chain.cases.toml) | chain | positive, 4 rows | then `is_odd`, `is_even`, `abs`, `pow` |
| [places.cases.toml](places.cases.toml) | places | positive, 4 rows | a `pub hook`, a generic hook, kept in a `const` for a lambda, a hook called from a hook |
| [mix-match-on-the-id-in-a-record](mix-match-on-the-id-in-a-record.kav) | mix | positive | a `match` with a guard on the id, given in a record |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | three places in one call, the tenth place, one key twice at one place, a keyed and a plain place |
| [misuse.cases.toml](misuse.cases.toml) | misuse | negative, 4 rows | in `main`, in a lambda and a `spawn` inside a hook, in a method |
| [misuse-given-an-argument](misuse-given-an-argument.kav) | misuse | negative | `site_id(1)` |
| [recipes-field-ids-for-a-form](recipes-field-ids-for-a-form.kav) | recipes | positive | stable ids for a form's fields |
| [stages-refused-in-a-function-never-called](stages-refused-in-a-function-never-called.kav) | stages | negative | refused by `kavach check` in a function that never runs |
| n/a | forms | | written one way only: `site_id()`, a prelude function with no arguments (3.11, 10.2) |
| n/a | layout | | made by the tool from the cases above; no line break changes the call |
| n/a | inputs | | it takes no arguments (3.11) |
| n/a | fails | | the id comes from the program's text when compiling (3.11), so nothing about it fails while running |

Already a conformance test: [site-id-is-only-for-a-hooks-body](../../../conformance/03-functions/site-id-is-only-for-a-hooks-body.kav) (a plain function). The ids of hooks in hooks and of keys are in the [hooks](../hooks/README.md) cases and their conformance tests.
