# kavach-cli/outline

`kavach outline <file or module>`: a module without function bodies ([13.3](../../../../docs/spec/13-ai-tooling.md)). Its output's form is an open question of chapter 13, so cases check the exit code.

| Case | Category | Check | About |
|---|---|---|---|
| [basic.cases.toml](basic.cases.toml) | basic | positive, 3 rows | a file, a module name, and `kv outline` |
| [inputs-one-file](inputs-one-file.kav) | inputs | positive | kavach outline takes a file in no project, with its types, signatures, contracts, examples and doc comments. |
| [misuse-unknown-option](misuse-unknown-option.kav) | misuse | failure | kavach outline always leaves out function bodies and has no --no-bodies, so it prints its usage with exit code 2. |
