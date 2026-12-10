# kavach-toml/agents

`[agents] folder`: where every agent keeps its state, journal and audit log ([8.5](../../../../docs/spec/08-capabilities-and-agents/05-agent-modes.md)). An agent's own settings are in its code, so `[agents.<Name>]` is an error.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-folder](basic-folder.kav) | basic | positive | `folder` is valid |
| [misuse-agent-section.cases.toml](misuse-agent-section.cases.toml) | misuse | negative, 3 rows | `[agents.RefundBot]` is an error |
| [misuse-unknown-key.cases.toml](misuse-unknown-key.cases.toml) | misuse | negative, 3 rows | keys `[agents]` doesn't have |
| [forms.cases.toml](forms.cases.toml) | forms | positive, 5 rows | under a header, as a dotted key, an inline table, a literal string, a quoted key |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 6 rows | the default, one folder, a nested one, `./`, `.` and a hidden folder |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | a space, Unicode, a trailing `/`, a deep folder, one letter |
| [places.cases.toml](places.cases.toml) | places | positive, 3 rows | `[agents]` in a workspace root, a member, or both |
| [mix.cases.toml](mix.cases.toml) | mix | positive, 4 rows | `[agents]` beside `[ai]`, `[log]` and `[capabilities]` |
| [recipes-helpdesk-settings](recipes-helpdesk-settings.kav) | recipes | positive | a help desk's settings before its first agent |
| [recipes-a-shop-assistant-project](recipes-a-shop-assistant-project.kav) | recipes | positive | state under `data/agents`, with `[ai]` and `[log]` |
| [recipes-a-member-with-its-own-folder](recipes-a-member-with-its-own-folder.kav) | recipes | positive | a workspace member with its own `[agents]` folder |
| n/a | types | | `folder` takes text only (10.11); another type isn't covered (group README) |
| n/a | nest | | `[agents]` has no sub-section: `[agents.<Name>]` is an error ([misuse-agent-section](misuse-agent-section.cases.toml)) |
| n/a | chain | | a setting gives no value that feeds a next call |
| n/a | fails | | the folder is used only by an agent that keeps state (8.5), and the spec gives no failure from the setting itself; an agent's locked folder is 8.5's own |
| n/a | layout | | TOML's own layout (spaces, comments, blank lines) is read by the TOML reader; the tool's layout variants rewrite Kavach code only |
| n/a | stages | | the settings are worked out when the program is compiled (8.5), the same for run and build; a case can't change `kavach.toml` between the two |
