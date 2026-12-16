# kavach-toml/layout

`[layout]`: where a project's files are: `source`, `main`, `lib` and `tests` ([10.3](../../../../docs/spec/10-modules-and-packages/03-project-layout.md)). Each key may be left out and then has the usual place. What a key names must be there, but for `tests`.

A case's own code is always `src/main.kav` ([format.md](../../format.md)). So most cases use `source = "."` with `main = "src/main.kav"`; the one with `source = "app"` runs `kavach run` on its other files.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-keys.cases.toml](basic-keys.cases.toml) | basic | positive, 10 rows | each key with a valid value, every key, none |
| [basic-a-tests-folder-of-your-own](basic-a-tests-folder-of-your-own.kav) | basic | positive | `tests = "checks"`: kavach test runs its story |
| [forms.cases.toml](forms.cases.toml) | forms | positive, 3 rows | a section, single quotes, spaces and a comment |
| [forms-before-every-section.cases.toml](forms-before-every-section.cases.toml) | forms | positive, 2 rows | an inline table, dotted keys |
| [inputs-src-is-then-an-ordinary-folder](inputs-src-is-then-an-ordinary-folder.kav) | inputs | positive | `source = "app"`, `main = "start.kav"`: `src/` is no part of the program |
| [places-a-dependency-with-its-own-layout](places-a-dependency-with-its-own-layout.kav) | places | positive | a library with `source` and `lib` of its own |
| [places-a-workspace-member](places-a-workspace-member.kav) | places | positive | a member with a layout of its own, beside a root without one |
| [mix-limits-follow-the-layout](mix-limits-follow-the-layout.kav) | mix | positive | `[limits.files]` names a module beside `kavach.toml` |
| [edges-what-a-flat-project-leaves-out](edges-what-a-flat-project-leaves-out.kav) | edges | positive | `source = "."` without the tests folder, hidden folders and other projects |
| [misuse.cases.toml](misuse.cases.toml) | misuse | negative, 22 rows | a place that isn't there, outside the project, of the wrong kind, or named by two keys |
| [misuse-unknown-key.cases.toml](misuse-unknown-key.cases.toml) | misuse | negative, 4 rows | keys `[layout]` doesn't have |
| [misuse-a-dependencys-layout](misuse-a-dependencys-layout.kav) | misuse | negative | a mistake in a dependency's `[layout]`, shown in its own `kavach.toml` |
| [fails-a-story-in-the-tests-folder](fails-a-story-in-the-tests-folder.kav) | fails | failure | a false assert in the project's own tests folder |
| [recipes-a-service-that-moved-to-kavach](recipes-a-service-that-moved-to-kavach.kav) | recipes | positive | a service keeps its folders, with stories in `spec/` |
| n/a | types | | every key takes a path as text (10.11) |
| n/a | nest | | a section of four keys: nothing nests in it |
| n/a | chain | | a setting gives no value that feeds a next call |
| n/a | layout | | TOML's own layout is read by the TOML reader; the tool's layout variants rewrite Kavach code only |
| n/a | stages | | the layout is read before compiling, so every stage finds the same files |
