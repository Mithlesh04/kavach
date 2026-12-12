# kavach-cli/version

`kavach --version` and `kavach version <program>` ([10.5](../../../../docs/spec/10-modules-and-packages/05-command-line.md)). Their lines hold the compiler's version, commit and build time, which change, so cases check the exit code; a program's own `--version` without `version_flag` is checked by its output.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-compiler-version](basic-compiler-version.kav) | basic | positive | kavach --version prints the compiler's version and commit, and ends with exit code 0. |
| [inputs-program-without-version-flag](inputs-program-without-version-flag.kav) | inputs | positive | Without version_flag in kavach.toml, --version is an argument like any other, for the program to read. |
| [misuse-two-programs](misuse-two-programs.kav) | misuse | failure | kavach version reads one program; a second is an argument it doesn't take, so it prints its usage with exit code 2. |
| [forms-kv-alias](forms-kv-alias.kav) | forms | positive | kv is a short alias for kavach, so kv --version prints the compiler's version and commit, and ends with exit code 0. |
| [build: chain-then-version](../build/chain-then-version.kav) | chain | positive | `kavach build`, then `kavach version .kavach/bin/shop` reads what built it |
| n/a | edges, mix, recipes | | every line it prints holds the compiler's version and commit, or the build's time, which change; even `SOURCE_DATE_EPOCH` fixes only the time, so no case can check more than the exit code the other cases check |
| n/a | fails | | a file that isn't a program Kavach built: the spec gives no exit code (a second program is under misuse) |
| n/a | layout, types, nest, places | | a command line, not code: the shell splits its words, so it has no layout; it takes words, not typed values; it can't sit inside an expression; it runs from a shell, not from a place in code |
| n/a | stages | | `kavach version` is no stage: a case with `Command:` runs it instead of the stages (format.md) |
