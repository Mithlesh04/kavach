# runtime/window/vendor/

Third-party crates that `runtime/window` needs with a change of ours, used through `[patch.crates-io]` in the workspace's `Cargo.toml`. Each is the crate as crates.io publishes it, committed unchanged, then patched in a commit of its own. Vendored code is exempt from the 500-line limit and the licence header.

| Folder | What, and why |
|---|---|
| `winit/` | `winit` 0.30.13 with [winit #4710](https://github.com/rust-windowing/winit/pull/4710): a Wayland window the compositor suspends gives `Occluded`, which `std.window` gives as `Covered` (spec [14.22.10](../../../docs/spec/14-standard-library/22-window/10-covered-windows.md), [decision 0330](../../../docs/decisions/0330-covered-windows-on-wayland.md)). Dropped once a `winit` release gives it |
