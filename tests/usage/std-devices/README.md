# std-devices

Usage tests for `std.devices` ([spec 14.18](../../../docs/spec/14-standard-library/18-devices.md)): serial ports. Only what fails before a port is opened is checked, and the list of ports is never printed, so no case reaches a real device.

| Item | Covers | Cases |
|---|---|---|
| [open-serial](open-serial/README.md) | `devices.open_serial`, `DeviceError` | 8 (one a table of 3 rows) |
| [open-serial-id](open-serial-id/README.md) | `devices.open_serial_id`, by the port's number | 7 |
| [serial-ports](serial-ports/README.md) | `devices.serial_ports` | 7 |

## Open questions

- 14.18, 7.7: a baud of 0 written out (`devices.open_serial(path, 0)`) fails with `Failed` only when the program runs; it is no `require`, so 7.7 doesn't make it a compile error. Proposed: keep it so, as a baud read from settings fails the same way.
- 14.18: the reason of a baud below 0. The spec writes `Failed(path, "0 isn't a baud rate")` for any baud that isn't above 0, while the conformance test `devices-baud-zero-is-refused` expects `"-9600 isn't a baud rate"`. The cases print only `Failed` for a negative baud until the spec says which.
- 14.18: `open_serial_id`'s signature. The spec names it and says `open_serial` is built on it, by the port's number, but doesn't write its type: the cases take it as `(path: String, baud: Int) -> Int ! DeviceError`, the number going only to `close_serial`.
