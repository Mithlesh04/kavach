# std-system

Usage cases for `std.system`: what machine the program runs on, every part of it, its programs, ports and users, and its events ([spec 14.25](../../../docs/spec/14-standard-library/25-system.md)). How the cases are written: [format.md](../format.md).

**Safety.** A case that reads the machine says `Needs: machine`, so it runs only in a throwaway container. Even there the cases change nothing and print nothing private:

- Machine facts are printed only as a `Bool` or a fixed word, or as a value the spec fixes (`system.os().name` is `"linux"` on Linux).
- Private values (the hostname, users, programs, ports, applications, ids) are read but never printed, compared or counted beyond a check of the list's shape. Recipes run on records written in the case, and call the real function only to show it fits.
- `terminate`, `free_port`, `add_user`, `remove_user` and `lock` never run: they appear only in cases with compile errors, and in cases that say `Stages: check` (`stages = "check"`), which are only checked. The refusals `add_user` makes while running are left to the conformance test, as a broken check would change the machine.
- `events` listens only to the fake of `with System = fake(events: [...])` (11.8), except on macOS, where it fails at once.
- `gpus` cases that print names set `KAVACH_FAKE_GPUS` with `Env:`.

| Item | Folder | Cases | Missing |
|---|---|---|---|
| `std.system.os` | [os/](os/README.md) | 5 (4 positive, 1 negative) | - |
| `std.system.arch` | [arch/](arch/README.md) | 5 (4 positive, 1 negative) | - |
| `std.system.cores` | [cores/](cores/README.md) | 5 (4 positive, 1 negative) | - |
| `std.system.memory` | [memory/](memory/README.md) | 5 (4 positive, 1 negative) | - |
| `std.system.cpu` | [cpu/](cpu/README.md) | 5 (4 positive, 1 negative) | - |
| `std.system.gpus` | [gpus/](gpus/README.md) | 7 (6 positive, 1 negative) | - |
| `std.system.hostname` | [hostname/](hostname/README.md) | 3 (2 positive, 1 negative) | - (nest, chain n/a: private) |
| `std.system.uptime` | [uptime/](uptime/README.md) | 5 (4 positive, 1 negative) | - |
| `std.system.board` | [board/](board/README.md) | 5 (4 positive, 1 negative) | - |
| `std.system.bios` | [bios/](bios/README.md) | 5 (4 positive, 1 negative) | - |
| `std.system.model` | [model/](model/README.md) | 5 (4 positive, 1 negative) | - |
| `std.system.memory_modules` | [memory-modules/](memory-modules/README.md) | 5 (4 positive, 1 negative) | - |
| `std.system.disks` | [disks/](disks/README.md) | 5 (4 positive, 1 negative) | - |
| `std.system.volumes` | [volumes/](volumes/README.md) | 5 (4 positive, 1 negative) | - |
| `std.system.network` | [network/](network/README.md) | 5 (4 positive, 1 negative) | - |
| `std.system.displays` | [displays/](displays/README.md) | 5 (4 positive, 1 negative) | - |
| `std.system.battery` | [battery/](battery/README.md) | 5 (4 positive, 1 negative) | - |
| `std.system.sensors` | [sensors/](sensors/README.md) | 4 (3 positive, 1 negative) | recipes: the type of `Sensor.value` (needs-spec) |
| `std.system.devices` | [devices/](devices/README.md) | 5 (4 positive, 1 negative) | - |
| `std.system.drivers` | [drivers/](drivers/README.md) | 5 (4 positive, 1 negative) | - |
| `std.system.apps` | [apps/](apps/README.md) | 3 (2 positive, 1 negative) | - (nest, chain n/a: private) |
| `std.system.ids` | [ids/](ids/README.md) | 3 (2 positive, 1 negative) | - (nest, chain n/a: private) |
| `std.system.running` | [running/](running/README.md) | 3 (2 positive, 1 negative) | - (nest, chain n/a: private) |
| `std.system.ports` | [ports/](ports/README.md) | 3 (2 positive, 1 negative) | - (nest, chain n/a: private) |
| `std.system.users` | [users/](users/README.md) | 3 (2 positive, 1 negative) | - (nest, chain n/a: private) |
| `std.system.user` | [user/](user/README.md) | 4 (2 positive, 2 negative) | - (nest, chain n/a: private) |
| `std.system.terminate` | [terminate/](terminate/README.md) | 4 (1 positive, 3 negative) | - (its positive cases are checked only) |
| `std.system.free_port` | [free-port/](free-port/README.md) | 7 (5 positive, 2 negative) | - |
| `std.system.add_user` | [add-user/](add-user/README.md) | 2 (2 negative) | basic, fails: never run, as a broken check would make a user; the conformance test checks the refusals |
| `std.system.remove_user` | [remove-user/](remove-user/README.md) | 3 (1 positive, 2 negative) | - (its positive cases are checked only) |
| `std.system.lock` | [lock/](lock/README.md) | 4 (1 positive, 3 negative) | - (its positive cases are checked only) |
| `std.system.events` | [events/](events/README.md) | 8 (6 positive, 1 failure, 1 negative) | - |
| `stages`: 28 items | [stages-test-needs-uses.cases.toml](stages-test-needs-uses.cases.toml) | 28 (28 negative) | - |
| `stages`: `os`, `arch`, `cores` | [stages-free-in-a-test.cases.toml](stages-free-in-a-test.cases.toml) | 3 (3 positive) | - |
| `places`: every function that reads the machine | [places-in-a-spawned-task.cases.toml](places-in-a-spawned-task.cases.toml) | 26 (26 positive) | - |
| `mix`: every function that reads the machine | [mix-in-a-record.cases.toml](mix-in-a-record.cases.toml) | 26 (26 positive) | - |
| `forms`: the functions that change the machine, checked only | [forms-check-only.cases.toml](forms-check-only.cases.toml) | 4 (4 positive) | - |
| `places`: the functions that change the machine, checked only | [places-check-only.cases.toml](places-check-only.cases.toml) | 5 (5 positive) | - |
| `mix`: the functions that change the machine, checked only | [mix-check-only.cases.toml](mix-check-only.cases.toml) | 5 (5 positive) | - |

`net.free_port` and `net.is_free`, listed in 14.25, are in the `std-net` group, as they belong to `std.net`.

## Open questions

These cases are left out until the spec answers:

- 14.25: what `system.terminate(pid)` gives for a pid no program has. Proposed: `NotFound(what: "program <pid>")`, as the conformance test already expects.
- 14.25: the type of `Bios.date`. Proposed: `String`, as the firmware writes it.
- 14.25: the types of `Sensor.value` and `MemoryModule.slot`. Proposed: `Float` and `String`.
- 14.25: whether "the same event twice in a row is given once" holds for a fake's script too. Proposed: no, a script is given as written.
- 14.25, 11.8: how to check `add_user`'s refusals (a password with a line break, a name of 21 plain characters) without a machine whose users could change. Proposed: under `with System = fake`, `add_user` checks the name and password first and fails with `Failed`, and only then refuses with `Denied`.
