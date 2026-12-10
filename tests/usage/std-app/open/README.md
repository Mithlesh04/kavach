# std.app.open

`app.open(target) ! AppError` hands a link or a file to the program the person chose for it: a web page to their browser, a `mailto:` link to their mail program, a file to its program. Only `http`, `https` and `mailto` links and paths are handed on; any other scheme, `file:` too, fails with `Unavailable`. It needs `Process`. Under `kavach test` it checks its target and opens nothing. Spec [14.30](../../../../docs/spec/14-standard-library/30-app.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-help-and-mail-links](basic-help-and-mail-links.kav) | basic | positive | an `https` and a `mailto` link under test |
| [conformance: app-open-opens-nothing-under-test](../../../conformance/14-standard-library/app-open-opens-nothing-under-test.kav) | basic | conformance | a file path under test: already a conformance test, linked, not copied |
| [conformance: app-open-refuses-other-schemes](../../../conformance/14-standard-library/app-open-refuses-other-schemes.kav) | fails | conformance | `ftp:`, `javascript:`, `file:` |
| [conformance: app-open-in-a-narrowed-process-fails](../../../conformance/14-standard-library/app-open-in-a-narrowed-process-fails.kav) | fails | conformance | inside `uses Process("git")` |
| [conformance: app-open-needs-process](../../../conformance/14-standard-library/app-open-needs-process.kav) | misuse | conformance | without `uses Process` |
| [forms-named-arguments.cases.toml](../forms-named-arguments.cases.toml) | forms | positive, 1 row | arguments passed by name |
| [inputs-values-from-elsewhere.cases.toml](../inputs-values-from-elsewhere.cases.toml) | inputs | positive, 1 row | arguments from variables, expressions and calls |
| [types-each-type.cases.toml](../types-each-type.cases.toml) | types | positive, 1 row | the types it takes and gives, written out |
| [places-where-it-may-appear.cases.toml](../places-where-it-may-appear.cases.toml) | places | positive, 1 row | in a function, a lambda, a loop, a `match` arm and a task |
| [mix-with-other-features.cases.toml](../mix-with-other-features.cases.toml) | mix | positive, 1 row | with files, dicts, records, optionals, `catch` and loops |
| [edges-limits.cases.toml](../edges-limits.cases.toml) | edges | positive, 3 rows | Unicode and one-letter names, the ends of each limit, nothing scripted |
| [misuse-wrong-arguments-or-capability.cases.toml](../misuse-wrong-arguments-or-capability.cases.toml) | misuse | negative, 1 row | arguments of the wrong type or number, a missing capability, or a secret printed |
| [fails-unavailable-in-a-test.cases.toml](../fails-unavailable-in-a-test.cases.toml) | fails | failure, 4 rows | `Unavailable` from a value 14.30 refuses: the test fails |
| [recipes-a-help-menu](recipes-a-help-menu.kav) | recipes | positive | a help menu opens each entry's page or mail link with the person's own programs; under `kavach test` nothing opens |
| n/a | layout | | made by the tool from the other cases (format.md): no line break changes what a call means |
| n/a | stages | | no contract on a value: every mistake is an error value (`AppError.Unavailable`) found only while running, so a value known while compiling and one worked out while running give the same |
| n/a | nest, chain | | it gives nothing, so it is neither inside an expression nor has a result to chain from |
