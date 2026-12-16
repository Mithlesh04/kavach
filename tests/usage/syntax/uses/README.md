# uses

`uses` lists the capabilities a function, method or function type may use: `fn save(o: Order) ! DbError uses Fs`. A function without it may use only the package's defaults (`Console` unless `kavach.toml` says otherwise); `Fs` and `Net` can be narrowed to reading, a folder, a host or a port. Spec [8.1](../../../../docs/spec/08-capabilities-and-agents/01-capabilities.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-function-lists-console](basic-function-lists-console.kav) | basic | positive | a function lists `Console` and main calls it |
| [forms.cases.toml](forms.cases.toml) | forms | positive, 10 rows | every spelling of the clause: several, `Fs.read`, a folder, a host, a port |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 20 rows | every built-in capability listed by name, `System.critical.read` too |
| [nest-calls-down-a-chain](nest-calls-down-a-chain.kav) | nest | positive | each call goes to a function that needs no more than its caller has |
| [nest-a-lambda-pays-for-its-print](nest-a-lambda-pays-for-its-print.kav) | nest | positive | a pure function calls a lambda; the function that wrote it lists `Console` |
| [places-method](places-method.kav) | places | positive | a method lists what it uses |
| [places-function-type](places-function-type.kav) | places | positive | `uses ()` in a function type |
| [mix-env-secret-and-reveal](mix-env-secret-and-reveal.kav) | mix | positive | `uses Env`, a secret result and `reveal` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 8 rows | ports 1 and 65535, an IPv6 host, a host in capitals, the folder `.`, a Japanese folder, capabilities that can't be defaults, six at once |
| [misuse-sleep-without-clock](misuse-sleep-without-clock.kav) | misuse | negative | `time.sleep` in a function that lists only Console |
| [misuse-a-limit-written-wrongly.cases.toml](misuse-a-limit-written-wrongly.cases.toml) | misuse | negative, 6 rows | a port out of range, a host, port or folder taken from a value |
| [fails-host-not-allowed](fails-host-not-allowed.kav) | fails | failure | `127.0.0.1` under `Net(host: "localhost")` is `Denied`, nothing sent |
| [recipes-pure-prices-and-a-printing-shell](recipes-pure-prices-and-a-printing-shell.kav) | recipes | positive | `default = []`: pure price rules, one function that prints |
| [stages-folder-checked-when-it-runs](stages-folder-checked-when-it-runs.kav) | stages | failure | Fs.read is checked while compiling, but the folder in uses Fs.read("…") only when the program runs: a path written out that leaves the folder compiles, and the read fails with Denied. |
| n/a | layout | | made by the tool from the cases above; a line break after a `,` in the list continues it (1.1) and changes nothing |
| n/a | types | | `uses` lists capabilities, not values; a function type's `uses` is in [places-function-type](places-function-type.kav) |
| n/a | chain | | `uses` is part of a signature (3.5) and gives no value to chain |

Already in the conformance tests (not repeated): a `pub` function must list its uses, inferred uses, `Fs.read` alone, folders and hosts written as text, ports from 1 to 65535 ([tests/conformance/08-capabilities](../../../conformance/08-capabilities/README.md)).
