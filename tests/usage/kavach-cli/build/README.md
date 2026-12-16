# kavach-cli/build

`kavach build`: compile a project or one file to an executable, with `-o`, `--compress`, `--compress=max`, `--lib`, `--bundle`, `--tracy`, `--watch-nan`, `--env`, `--env-file`, `--no-env-file` and `--release` ([10.5](../../../../docs/spec/10-modules-and-packages/05-command-line.md), [10.10](../../../../docs/spec/10-modules-and-packages/10-a-library-for-other-languages.md), [10.17](../../../../docs/spec/10-modules-and-packages/17-shipping-an-app.md)). A case runs one command, so it checks that the build succeeds or is refused, not the program it wrote: the `build` stage of every other case runs what `kavach build` makes.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-project](basic-project.kav) | basic | positive | kavach build with no file, inside a project, compiles src/main.kav to an executable and ends with exit code 0. |
| [forms-lib-one-file](forms-lib-one-file.kav) | forms | positive | kavach build --lib with one file builds it as a library for other languages. |
| [forms-lib-project](forms-lib-project.kav) | forms | positive | kavach build --lib in a project builds its src/lib.kav as a shared library with a C header. |
| [forms-options.cases.toml](forms-options.cases.toml) | forms | positive, 10 rows | `kv build`, `src/main.kav`, `--compress`, `--compress=max`, `--watch-nan`, `--tracy`, `--env`, `--env-file`, `--no-env-file`, `--bundle` |
| [forms-release](forms-release.kav) | forms | positive | kavach build --release makes an optimized build of the project. |
| [forms-exe-added-on-windows.cases.toml](forms-exe-added-on-windows.cases.toml) | forms | positive, 3 rows | `-o app`, `-o app.exe` and no `-o` on Windows |
| [inputs-one-file.cases.toml](inputs-one-file.cases.toml) | inputs | positive, 3 rows | one file, with `-o`, and packed |
| [edges-compile-error](edges-compile-error.kav) | edges | negative | kavach build refuses a program with a type error and writes no executable. |
| [edges-empty-main](edges-empty-main.kav) | edges | positive | A project whose main does nothing still builds, with exit code 0. |
| [misuse-run-option](misuse-run-option.kav) | misuse | failure | --dry-run belongs to kavach run; kavach build doesn't take it and ends with exit code 2. |
| [misuse-hot-is-for-run](misuse-hot-is-for-run.kav) | misuse | failure | --hot swaps in changed functions while kavach run runs the program; kavach build doesn't take it and ends with exit code 2. |
| [recipes-ship-with-settings](recipes-ship-with-settings.kav) | recipes | positive | A service is built packed, with its log level set for production on the command line over [env.vars]. |
| [recipes-workspace](recipes-workspace.kav) | recipes | positive | kavach build at a workspace's root builds every member, and ends with exit code 0 when all of them build. |
| n/a | stages | | what `build` checks that `run` doesn't (`[build] icon`, the app settings) is in [kavach-toml/build/](../../kavach-toml/build/README.md) |
| n/a | misuse | | a file that doesn't exist: the spec gives no exit code |
| [misuse-a-file-with-only-tests](misuse-a-file-with-only-tests.kav) | misuse | failure | no place to start: exit code 1 |
| n/a | edges | | the symbol file written beside every program (`game.debug`, `game.pdb`, 10.5): it is binary, and `Expect-file:` holds text |
| [chain-then-version](chain-then-version.kav) | chain | positive | The program kavach build writes carries what built it, so kavach version reads it and ends with exit code 0. |
| [mix-path-dependency](mix-path-dependency.kav) | mix | positive | kavach build compiles the project's path dependency into the program, and ends with exit code 0. |
| n/a | fails | | a build of correct code fails only when the machine fails it (no linker, a full disk), which a case can't cause; code it refuses is under `edges` and `misuse` |
| n/a | layout, types, nest, places | | a command line, not code: the shell splits its words, so it has no layout; it takes words, not typed values; it can't sit inside an expression; it runs from a shell, not from a place in code |
