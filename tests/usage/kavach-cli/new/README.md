# kavach-cli/new

`kavach new <name>`: create a project folder with the layout of [10.3](../../../../docs/spec/10-modules-and-packages/03-project-layout.md): `kavach.toml`, a `src/main.kav` that prints a greeting, and a `.gitignore` ([10.5](../../../../docs/spec/10-modules-and-packages/05-command-line.md)). A case can check only the exit code: the format has no way to look at the files a command writes.

| Case | Category | Check | About |
|---|---|---|---|
| [basic.cases.toml](basic.cases.toml) | basic | positive, 4 rows | one, two and three words, and `kv new` |
| [misuse-two-names](misuse-two-names.kav) | misuse | failure | kavach new makes one project at a time; a second name is an argument it doesn't take, so it ends with exit code 2. |
| [misuse-unknown-option](misuse-unknown-option.kav) | misuse | failure | kavach new takes a name and no --template; an option it doesn't take prints its usage with exit code 2. |
| [misuse-name-not-kebab-case](misuse-name-not-kebab-case.kav) | misuse | failure | A project name must be lowercase kebab-case, so kavach new refuses MyShop, makes no folder and ends with exit code 1. |
| n/a | misuse | | a missing name (wrong arguments, exit code 2) and a folder that already exists: the spec doesn't say which exit code a folder that exists gives |
| [chain-then-run](chain-then-run.kav) | chain | positive | The src/main.kav that kavach new writes prints a greeting, so kavach run on it ends with exit code 0. |
| [recipes-new-check-test](recipes-new-check-test.kav) | recipes | positive | A new project is made, checked and tested, as a developer starts one: each step ends with exit code 0. |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 2 rows | a name of one letter, and one of six words |
| n/a | forms, inputs | | `kavach new` has one form and takes one name; one, two and three words and `kv new` are in basic |
| n/a | mix | | no setting changes what `kavach new` writes: it makes the files 10.3 gives |
| n/a | fails | | a folder that already exists: the spec doesn't say which exit code it gives (see misuse) |
| n/a | layout, types, nest, places | | a command line, not code: the shell splits its words, so it has no layout; it takes words, not typed values; it can't sit inside an expression; it runs from a shell, not from a place in code |
| n/a | stages | | `kavach new` is no stage: a case with `Command:` runs it instead of the stages (format.md) |
