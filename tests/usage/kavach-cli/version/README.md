# kavach-cli/version

`kavach --version` and `kavach version <program>` ([10.5](../../../../docs/spec/10-modules-and-packages/05-command-line.md)). Their lines hold the compiler's version, commit and build time, which change, so cases check the exit code; a program's own `--version` without `version_flag` is checked by its output.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-compiler-version](basic-compiler-version.kav) | basic | positive | kavach --version prints the compiler's version and commit, and ends with exit code 0. |
| [inputs-program-without-version-flag](inputs-program-without-version-flag.kav) | inputs | positive | Without version_flag in kavach.toml, --version is an argument like any other, for the program to read. |
| [misuse-two-programs](misuse-two-programs.kav) | misuse | failure | kavach version reads one program; a second is an argument it doesn't take, so it prints its usage with exit code 2. |
| n/a | basic | | `kavach version <program>`: the program must be built first, and a case runs one command |
