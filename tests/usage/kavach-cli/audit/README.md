# kavach-cli/audit

`kavach audit [--fail-on-unsafe]` and `kavach audit --panics` (not built yet): list unsafe code and each dependency allowed `unsafe`, revealed secrets, capability use and each package's default capabilities across all dependencies ([10.5](../../../../docs/spec/10-modules-and-packages/05-command-line.md), [8.1](../../../../docs/spec/08-capabilities-and-agents/01-capabilities.md)). Only the default-capabilities line and the line for a dependency allowed `unsafe` (`geometry: unsafe = true: may do anything, its unsafe code and C are not checked`, 10.12) have a form in the spec, and they share the output with lines that have none, so cases check the exit code.

| Case | Category | Check | About |
|---|---|---|---|
| [basic](basic.kav) | basic | positive | kavach audit lists a project's capability use and default capabilities, and ends with exit code 0. |
| [forms-fail-on-unsafe-none](forms-fail-on-unsafe-none.kav) | forms | positive | kavach audit --fail-on-unsafe ends with exit code 0 when no code in the program or its dependencies is unsafe. |
| [inputs-unsafe-in-dependency](inputs-unsafe-in-dependency.kav) | inputs | failure | kavach audit looks across all dependencies: unsafe code in a path dependency makes --fail-on-unsafe end with exit code 1. |
| [edges-no-default-capabilities](edges-no-default-capabilities.kav) | edges | positive | A package with default = [] has no default capabilities; kavach audit says none for it and ends with exit code 0. |
| [edges-unsafe-dependency-without-unsafe-code](edges-unsafe-dependency-without-unsafe-code.kav) | edges | failure | A dependency allowed unsafe is listed under unsafe code as one that may do anything, even with no unsafe block, so --fail-on-unsafe ends with exit code 1. |
| [misuse-unknown-option](misuse-unknown-option.kav) | misuse | failure | The option is --fail-on-unsafe; kavach audit doesn't take --strict, so it prints its usage with exit code 2. |
| [fails-fail-on-unsafe](fails-fail-on-unsafe.kav) | fails | failure | kavach audit --fail-on-unsafe ends with exit code 1 when it lists unsafe code, so CI can refuse it. |
| [recipes-ci-step](recipes-ci-step.kav) | recipes | positive | A CI step runs kavach audit --fail-on-unsafe on a shop that uses a pure path dependency, and passes. |
| [forms-panics](forms-panics.kav) | forms | positive, known bug | kavach audit --panics lists every place that can panic; a program with no index, division, unwrap, panic or require has none, and it ends with exit code 0. |
| [forms-unsafe-dependency-listed](forms-unsafe-dependency-listed.kav) | forms | positive | Without --fail-on-unsafe, kavach audit lists a dependency allowed unsafe as one that may do anything, and still ends with exit code 0. |
| n/a | forms | | the lines `--panics` prints (11.10): its example's spacing isn't fixed, and whether a `✗` line changes the exit code isn't given |
| [chain-after-add](chain-after-add.kav) | chain | positive | kavach audit --fail-on-unsafe after kavach add looks at the new dependency too, and a pure one passes with exit code 0. |
| [mix-granted-capability](mix-granted-capability.kav) | mix | positive | A dependency granted Console in its can uses it, and kavach audit lists that use and ends with exit code 0. |
| n/a | layout, types, nest, places | | a command line, not code: the shell splits its words, so it has no layout; it takes words, not typed values; it can't sit inside an expression; it runs from a shell, not from a place in code |
| n/a | stages | | `kavach audit` is no stage: a case with `Command:` runs it instead of the stages (format.md) |
