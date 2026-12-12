# std.app.open

`app.open(target) ! AppError` hands a link or a file to the program the person chose for it: a web page to their browser, a `mailto:` link to their mail program, a file to its program. Only `http`, `https` and `mailto` links and paths are handed on; any other scheme, `file:` too, fails with `Unavailable`. It needs `Process`. Under `kavach test` it checks its target and opens nothing. Spec [14.30](../../../../docs/spec/14-standard-library/30-app.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-help-and-mail-links](basic-help-and-mail-links.kav) | basic | positive | an `https` and a `mailto` link under test |
| [conformance: app-open-opens-nothing-under-test](../../../conformance/14-standard-library/app-open-opens-nothing-under-test.kav) | basic | conformance | a file path under test: already a conformance test, linked, not copied |
| [conformance: app-open-refuses-other-schemes](../../../conformance/14-standard-library/app-open-refuses-other-schemes.kav) | fails | conformance | `ftp:`, `javascript:`, `file:` |
| [conformance: app-open-in-a-narrowed-process-fails](../../../conformance/14-standard-library/app-open-in-a-narrowed-process-fails.kav) | fails | conformance | inside `uses Process("git")` |
| [conformance: app-open-needs-process](../../../conformance/14-standard-library/app-open-needs-process.kav) | misuse | conformance | without `uses Process` |
| n/a | forms, layout, inputs, types, nest, chain, places, mix, edges, misuse, fails, recipes, stages | | `std.app` is experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): `basic` cases only until it is stable |
