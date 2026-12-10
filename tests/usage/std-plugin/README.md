# std-plugin

Usage cases for `std.plugin`: Kavach source a program loads while it runs, in a sandboxed process of its own, granted only the program's own capabilities. Spec [8.10](../../../docs/spec/08-capabilities-and-agents/10-plugins.md).

Loading starts the `kavach-plugin-host` process and, on Windows, gives it read access to itself, so every case here is checked only (`Stages: check`): none runs a plugin on the host.

| Folder | Item | About |
|---|---|---|
| [load](load/README.md) | `std.plugin.load` | load a plugin's source as an interface of the program |

## Not covered yet

- What a call gives once a plugin runs: steps running out, a panic, the 10-second limit, `PluginError.Rejected`'s lines (8.10 rules 6 to 8). They need the plugin's process, so they wait for a throwaway container.
