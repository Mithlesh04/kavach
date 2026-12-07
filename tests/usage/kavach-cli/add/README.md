# kavach-cli/add

`kavach add <name> --path <folder>`: add a dependency, write the capabilities it uses into its `can`, and write `kavach.lock` ([10.5](../../../../docs/spec/10-modules-and-packages/05-command-line.md), [10.12](../../../../docs/spec/10-modules-and-packages/12-dependencies.md)). Only `--path`, with the library in the case's own files: `--git` needs the network.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-path-dependency](basic-path-dependency.kav) | basic | positive | kavach add name --path folder adds a library in a folder as a dependency, and ends with exit code 0. |
| [inputs-library-with-capabilities](inputs-library-with-capabilities.kav) | inputs | positive | kavach add accepts a library that uses a capability, which it writes into the dependency's can. |
| [misuse-unknown-option](misuse-unknown-option.kav) | misuse | failure | A folder is given with --path; kavach add has no --folder, so it prints its usage with exit code 2. |
| n/a | forms | | `--git` with `--tag`, `--branch`, `--rev` and `--unsafe`: they fetch from the network |
| n/a | misuse | | a name that isn't a module name, a folder with no library: the spec gives no exit code |
