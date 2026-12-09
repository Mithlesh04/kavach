# runtime/plugin

`kavach-plugin-host`, the program each plugin runs in (spec [8.10](../../docs/spec/08-capabilities-and-agents/10-plugins.md), [decision 0219](../../docs/decisions/0219-safe-mod-scripts.md)). `kavach build` puts it beside a program that uses `std.plugin`; the game starts one for each `plugin.load`.

It locks itself into the sandbox first (`kavach_runtime_process::sandbox`), then reads the plugin's source from the game, checks it as `kavach check` does (`kavach_driver::plugins`), and runs its functions in the interpreter, one call at a time (`kavach_interp::serve_plugin`). Everything it says to the game is a line of JSON on its standard output; everything it hears is a line on its standard input.

| File | Job |
|---|---|
| `src/main.rs` | The sandbox, the first line, the check, and the calls |
| `build.rs` | Links only the functions the host calls (`/OPT:REF`), so on Windows it loads no `user32.dll`, which `win32k` being off forbids |

Build it alone, `cargo build -p kavach-plugin-host`: built in one command with `kavach-cli`, Cargo joins their features and the host links the interpreter's system parts and `user32.dll`, which its AppContainer can't load. The tests of `std.plugin` (`tools/cli/tests/plugins.rs`) need it beside `kavach`.
