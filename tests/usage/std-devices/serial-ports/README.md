# std.devices.serial_ports

`devices.serial_ports() -> [String]` lists the serial ports there are by their paths: `COM3` on Windows, `/dev/ttyUSB0` on Linux. It needs `Serial`. See [spec 14.18](../../../../docs/spec/14-standard-library/18-devices.md).

Which ports there are depends on the machine (`Needs: machine`), so no case prints the list or its length: they check what holds for any list, even an empty one, and never open a real port.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-every-port-has-a-path](basic-every-port-has-a-path.kav) | basic | positive | a loop over the list, no path empty |
| [conformance: devices-serial-ports-are-listed-by-path](../../../conformance/14-standard-library/devices-serial-ports-are-listed-by-path.kav) | basic | conformance | the list is `[String]`, every path named |
| n/a | forms | | one way to call it |
| n/a | layout | | made by the tool from the other cases |
| n/a | inputs | | it takes nothing; a path given is a misuse case |
| n/a | types | | it gives `[String]` |
| [nest-the-count-in-a-condition](nest-the-count-in-a-condition.kav) | nest | positive | `len()` inside an `if` |
| [chain-filter-then-count](chain-filter-then-count.kav) | chain | positive | `filter` then `len`: no path is empty, and no port is opened |
| n/a | places | | the same as any call that needs `Serial` |
| n/a | mix | | the recipe uses it with `contains` and `if`; a mix that opens a port would reach a real device |
| n/a | edges | | an empty list or a long one depends on the machine |
| n/a | fails | | it never fails: with no ports it gives `[]` |
| [misuse-a-path-given](misuse-a-path-given.kav) | misuse | negative | a path passed to it |
| [misuse-try-where-nothing-fails](misuse-try-where-nothing-fails.kav) | misuse | warning | `try` on a call that can't fail: a warning |
| [recipes-is-the-board-plugged-in](recipes-is-the-board-plugged-in.kav) | recipes | positive | the board in the settings looked for among the ports |
| [stages-test-needs-serial](stages-test-needs-serial.kav) | stages | negative | a `test` block without `uses Serial` is refused at check |
| [conformance: serial-ports-need-the-serial-capability](../../../conformance/14-standard-library/serial-ports-need-the-serial-capability.kav) | misuse | conformance | `Serial` must be listed |
