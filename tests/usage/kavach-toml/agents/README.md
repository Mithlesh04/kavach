# kavach-toml/agents

`[agents] folder`: where every agent keeps its state, journal and audit log ([8.5](../../../../docs/spec/08-capabilities-and-agents/05-agent-modes.md)). An agent's own settings are in its code, so `[agents.<Name>]` is an error.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-folder](basic-folder.kav) | basic | positive | `folder` is valid |
| [misuse-agent-section.cases.toml](misuse-agent-section.cases.toml) | misuse | negative, 3 rows | `[agents.RefundBot]` is an error |
| [misuse-unknown-key.cases.toml](misuse-unknown-key.cases.toml) | misuse | negative, 3 rows | keys `[agents]` doesn't have |
| n/a | stages | | the settings are worked out when the program is compiled (8.5), the same for run and build; a case can't change `kavach.toml` between the two |
