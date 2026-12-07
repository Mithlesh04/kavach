# kavach-cli/audit

`kavach audit [--fail-on-unsafe]`: list unsafe code, revealed secrets, capability use and each package's default capabilities across all dependencies ([10.5](../../../../docs/spec/10-modules-and-packages/05-command-line.md), [8.1](../../../../docs/spec/08-capabilities-and-agents/01-capabilities.md)). Only the default-capabilities line has a form in the spec, and it shares the output with lines that have none, so cases check the exit code.

| Case | Category | Check | About |
|---|---|---|---|
| [basic](basic.kav) | basic | positive | kavach audit lists a project's capability use and default capabilities, and ends with exit code 0. |
| [forms-fail-on-unsafe-none](forms-fail-on-unsafe-none.kav) | forms | positive | kavach audit --fail-on-unsafe ends with exit code 0 when no code in the program or its dependencies is unsafe. |
| [inputs-unsafe-in-dependency](inputs-unsafe-in-dependency.kav) | inputs | failure | kavach audit looks across all dependencies: unsafe code in a path dependency makes --fail-on-unsafe end with exit code 1. |
| [edges-no-default-capabilities](edges-no-default-capabilities.kav) | edges | positive | A package with default = [] has no default capabilities; kavach audit says none for it and ends with exit code 0. |
| [misuse-unknown-option](misuse-unknown-option.kav) | misuse | failure | The option is --fail-on-unsafe; kavach audit doesn't take --strict, so it prints its usage with exit code 2. |
| [fails-fail-on-unsafe](fails-fail-on-unsafe.kav) | fails | failure | kavach audit --fail-on-unsafe ends with exit code 1 when it lists unsafe code, so CI can refuse it. |
| [recipes-ci-step](recipes-ci-step.kav) | recipes | positive | A CI step runs kavach audit --fail-on-unsafe on a shop that uses a pure path dependency, and passes. |
| n/a | forms | | `--panics` (11.10): listed in chapter 11, not in 10.5 |
