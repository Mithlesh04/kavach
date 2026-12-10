# std.plugin.load

`plugin.load<T>(name, source, Cap: implementation, …, steps: n) -> T`: checks the Kavach source `source` and loads it in a sandboxed process of its own, as the program's interface `T`, whose every method can fail with `Denied(reason: String)`. Only the program's own capabilities can be granted, each named by its capability, and the function that loads it uses what it grants. Fails with `PluginError.Rejected(errors)` when the source has an error. Spec [8.10](../../../../docs/spec/08-capabilities-and-agents/10-plugins.md).

Every case is checked only (`Stages: check`): loading starts a sandboxed process and changes the host program's access rights.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-load-and-call](basic-load-and-call.kav) | basic | positive | read from the mods folder, granted `Jobs`, its method called |
| [forms.cases.toml](forms.cases.toml) | forms | positive, 2 rows | a capability granted, with and without `steps:` |
| [forms-nothing-granted](forms-nothing-granted.kav) | forms | positive | only a name and the source: the loading function lists nothing |
| n/a | layout | | rule 10 writes `plugin.load<T>` on one line; whether a line break in it is refused the spec doesn't say |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 3 rows | the source read while running or embedded; the name a variable or a template |
| [types.cases.toml](types.cases.toml) | types | positive, 14 rows | each kind of plain data through a method: numbers, `Bool`, `String`, `Bytes`, list, dict, set, optional, tuple, record, union |
| [nest-call-on-the-loaded-value](nest-call-on-the-loaded-value.kav) | nest | positive | loaded inside a `print` and called at once |
| n/a | chain | | it gives an interface value; calling it at once is in [nest-call-on-the-loaded-value](nest-call-on-the-loaded-value.kav) |
| [places.cases.toml](places.cases.toml) | places | positive, 3 rows | in a method, a spawned task, each branch of an `if` |
| [mix-refusals-fall-back](mix-refusals-fall-back.kav) | mix | positive | a failed load and a refused call each fall back to the game's own layout |
| [edges-methods-with-nothing-in-or-out](edges-methods-with-nothing-in-or-out.kav) | edges | positive | a method with no arguments and one that gives nothing |
| [misuse-grant-without-uses](misuse-grant-without-uses.kav) | misuse | negative | granting `Jobs` in a function whose `uses` doesn't list it |
| [misuse-interface-cannot-be-refused.cases.toml](misuse-interface-cannot-be-refused.cases.toml) | misuse | negative, 2 rows | a method that can't fail, an error without `Denied` |
| [misuse-not-an-interface](misuse-not-an-interface.kav) | misuse | negative | a record type in place of an interface |
| n/a | fails | | a failing load or call needs the plugin's process, which no case starts on the host |
| [recipes-load-every-mod-in-the-folder](recipes-load-every-mod-in-the-folder.kav) | recipes | positive | load every `.kav` in `mods`, skip the rejected, add up the scores |
| [stages-plugin-errors-wait-for-the-load](stages-plugin-errors-wait-for-the-load.kav) | stages | positive | `kavach check` of the game passes; the plugin's own errors come only when it is loaded |
