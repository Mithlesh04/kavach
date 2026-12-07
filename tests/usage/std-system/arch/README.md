# std.system.arch

`system.arch() -> String` gives the processor's architecture: `"x86_64"`, `"aarch64"` or another. It needs no capability ([spec 14.25](../../../../docs/spec/14-standard-library/25-system.md)). Which one it is depends on the machine, so cases print only what holds everywhere.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-needs-no-capability](basic-needs-no-capability.kav) | basic | positive | called from a `pub fn` with no `uses` |
| n/a | inputs | | it takes no arguments |
| [nest-passed-to-a-label](nest-passed-to-a-label.kav) | nest | positive | passed straight to another function |
| [chain-is-not-empty](chain-is-not-empty.kav) | chain | positive | `system.arch().is_empty()` |
| n/a | edges | | no argument to push to an edge; the value is the machine's |
| [misuse-arch-is-text](misuse-arch-is-text.kav) | misuse | negative | the architecture is a `String`, not an `Int` |
| [recipes-download-name](recipes-download-name.kav) | recipes | positive | an updater names the download for this machine |
| [stages-free-in-a-test.cases.toml](../stages-free-in-a-test.cases.toml), row `std.system.arch` | stages | positive | free to read, so a `test` block given no capability may call it |
