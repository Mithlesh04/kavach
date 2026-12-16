# kavach-cli/add

`kavach add <name> --path <folder>` and `kavach add <name> --git <url> [--tag T | --branch B | --rev C] [--unsafe]`: add a dependency, write the capabilities it uses into its `can`, and write `kavach.lock` ([10.5](../../../../docs/spec/10-modules-and-packages/05-command-line.md), [10.12](../../../../docs/spec/10-modules-and-packages/12-dependencies.md)). Every case that adds a package uses `--path`, with the library in the case's own files: `--git` fetches over the network, so its cases are command lines refused before anything is fetched, and their URL is a folder that isn't there.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-path-dependency](basic-path-dependency.kav) | basic | positive | kavach add name --path folder adds a library in a folder as a dependency, and ends with exit code 0. |
| [inputs-library-with-capabilities](inputs-library-with-capabilities.kav) | inputs | positive | kavach add accepts a library that uses a capability, which it writes into the dependency's can. |
| [misuse-unknown-option](misuse-unknown-option.kav) | misuse | failure | A folder is given with --path; kavach add has no --folder, so it prints its usage with exit code 2. |
| [forms-unsafe](forms-unsafe.kav) | forms | positive | kavach add --unsafe allows a package that sets unsafe = true, so kavach run then builds the program with it. |
| n/a | forms | | `--git` alone or with one of `--tag`, `--branch` and `--rev`: it fetches from the network |
| n/a | forms | | the line `kavach add --unsafe` prints, `geometry: unsafe = true: may do anything, …` (10.12): the spec doesn't say which stream it goes to or what else is printed; [chain-unsafe-then-audit](chain-unsafe-then-audit.kav) checks what it means |
| [misuse-unsafe-package-without-unsafe](misuse-unsafe-package-without-unsafe.kav) | misuse | failure | A package that sets unsafe = true is used only when its entry allows it, so without --unsafe the build kavach run starts stops, with exit code 1. |
| [misuse-git-refs.cases.toml](misuse-git-refs.cases.toml) | misuse | failure, 5 rows | two of `--tag`, `--branch` and `--rev`, a tag with no source, `--git` with no URL |
| n/a | misuse | | a name that isn't a module name, a folder with no library: the spec gives no exit code |
| [misuse-a-path-with-a-version.cases.toml](misuse-a-path-with-a-version.cases.toml) | misuse | failure, 3 rows | `--tag`, `--branch` or `--rev` beside `--path` |
| [chain-then-run](chain-then-run.kav) | chain | positive | After kavach add, kavach run builds the program with the new dependency, which it uses with use. |
| [chain-unsafe-then-audit](chain-unsafe-then-audit.kav) | chain | failure | A dependency added with --unsafe may do anything, so kavach audit --fail-on-unsafe lists it and ends with exit code 1, though it has no unsafe block. |
| [mix-second-dependency](mix-second-dependency.kav) | mix | positive | kavach add puts a second dependency beside one already in [dependencies], and the program uses both. |
| [edges-name-with-a-digit](edges-name-with-a-digit.kav) | edges | positive | A dependency's name may hold digits, as a module name may, so kavach add takes geo2d and the program uses it. |
| [recipes-add-then-test](recipes-add-then-test.kav) | recipes | positive | A shop adds its tax library and runs kavach test, whose example uses the library's function. |
| n/a | fails | | what `kavach add --path` can't do (a name that isn't a module name, a folder with no library) is a mistake in its command line, and the spec gives it no exit code; `--git` fetching needs the network |
| n/a | layout, types, nest, places | | a command line, not code: the shell splits its words, so it has no layout; it takes words, not typed values; it can't sit inside an expression; it runs from a shell, not from a place in code |
| n/a | stages | | `kavach add` is no stage: a case with `Command:` runs it instead of the stages (format.md) |
