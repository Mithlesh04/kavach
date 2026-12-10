# std-app

Usage tests for `std.app` ([spec 14.30](../../../docs/spec/14-standard-library/30-app.md)): a program's own folders, the system's dialogs, keeping the screen awake, opening links, the secret store and a tray icon. Dialogs, the tray and the screen run only against the fake window, secrets only against the fake store of `kavach test`, and links open nothing under it; a folder is made only in a throwaway Linux container.

| Item | Covers | Cases |
|---|---|---|
| [data-dir](data-dir/README.md) | `app.data_dir` | 3 |
| [open-file](open-file/README.md) | `app.open_file`, `Filter` | 2 |
| [config-dir](config-dir/README.md) | `app.config_dir` | 2 |
| [cache-dir](cache-dir/README.md) | `app.cache_dir` | 2 |
| [crash-reports](crash-reports/README.md) | `app.crash_reports` | 2 |
| [save-file](save-file/README.md) | `app.save_file` | 2 |
| [pick-folder](pick-folder/README.md) | `app.pick_folder` | 2 |
| [keep-awake](keep-awake/README.md) | `app.keep_awake` | 2 |
| [open](open/README.md) | `app.open` | 2 |
| [secret-get](secret-get/README.md) | `app.secret_get` | 2 |
| [secret-set](secret-set/README.md) | `app.secret_set` | 2 |
| [secret-remove](secret-remove/README.md) | `app.secret_remove` | 2 |
| [tray](tray/README.md) | `app.tray`, `tray.events`, `TrayEvent` | 2 |
| [chain-results-feed-on.cases.toml](chain-results-feed-on.cases.toml) | chain | 7 | its result feeds the next call |
| [edges-limits.cases.toml](edges-limits.cases.toml) | edges | 15 | Unicode and one-letter names, the ends of each limit, nothing scripted |
| [fails-unavailable-in-a-test.cases.toml](fails-unavailable-in-a-test.cases.toml) | fails | 12 | `Unavailable` from a value 14.30 refuses: the test fails |
| [forms-named-arguments.cases.toml](forms-named-arguments.cases.toml) | forms | 12 | arguments passed by name |
| [inputs-values-from-elsewhere.cases.toml](inputs-values-from-elsewhere.cases.toml) | inputs | 13 | arguments from variables, expressions and calls |
| [misuse-wrong-arguments-or-capability.cases.toml](misuse-wrong-arguments-or-capability.cases.toml) | misuse | 14 | arguments of the wrong type or number, a missing capability, or a secret printed |
| [mix-with-other-features.cases.toml](mix-with-other-features.cases.toml) | mix | 13 | with files, dicts, records, optionals, `catch` and loops |
| [nest-inside-expressions.cases.toml](nest-inside-expressions.cases.toml) | nest | 7 | inside another expression |
| [places-where-it-may-appear.cases.toml](places-where-it-may-appear.cases.toml) | places | 14 | in a function, a lambda, a loop, a `match` arm and a task |
| [types-each-type.cases.toml](types-each-type.cases.toml) | types | 13 | the types it takes and gives, written out |
