# uses

`uses` lists the capabilities a function, method or function type may use: `fn save(o: Order) ! DbError uses Fs`. A function without it may use only the package's defaults (`Console` unless `kavach.toml` says otherwise); `Fs` and `Net` can be narrowed to reading, a folder, a host or a port. Spec [8.1](../../../../docs/spec/08-capabilities-and-agents/01-capabilities.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-function-lists-console](basic-function-lists-console.kav) | basic | positive | a function lists `Console` and main calls it |
| [forms.cases.toml](forms.cases.toml) | forms | positive, 10 rows | every spelling of the clause: several, `Fs.read`, a folder, a host, a port |
| [places-method](places-method.kav) | places | positive | a method lists what it uses |
| [places-function-type](places-function-type.kav) | places | positive | `uses ()` in a function type |
| [mix-env-secret-and-reveal](mix-env-secret-and-reveal.kav) | mix | positive | `uses Env`, a secret result and `reveal` |
| [misuse-sleep-without-clock](misuse-sleep-without-clock.kav) | misuse | negative | `time.sleep` in a function that lists only Console |
| [stages-folder-checked-when-it-runs](stages-folder-checked-when-it-runs.kav) | stages | failure | Fs.read is checked while compiling, but the folder in uses Fs.read("…") only when the program runs: a path written out that leaves the folder compiles, and the read fails with Denied. |

Already in the conformance tests (not repeated): a `pub` function must list its uses, inferred uses, `Fs.read` alone, folders and hosts written as text, ports from 1 to 65535 ([tests/conformance/08-capabilities](../../../conformance/08-capabilities/README.md)).
