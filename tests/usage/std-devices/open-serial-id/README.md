# std.devices.open_serial_id

`devices.open_serial_id(path, baud)` opens a serial port and gives its number; `read_serial(id, max)`, `write_serial(id, data)` and `close_serial(id)` use the port by that number. `open_serial` and the methods of a `SerialPort` are built on them. A baud that isn't above 0 fails with `Failed` before any port is opened, and a path that is a file or a folder fails with `Failed(path, "not a serial port")` on every system. It needs `Serial`. See [spec 14.18](../../../../docs/spec/14-standard-library/18-devices.md).

Only what fails before a port is opened is checked, so no case reaches a real device: 11.5 has no fake for `Serial`.

| Case | Category | Check | About |
|---|---|---|---|
| n/a | basic | | opening a real port depends on the machine's devices (see above) |
| n/a | forms | | one way to call it; the named form is shown for [open_serial](../open-serial/README.md) |
| n/a | layout | | made by the tool from the other cases |
| n/a | inputs | | the path and baud are taken as `open_serial` takes them, shown in [open-serial](../open-serial/README.md) |
| n/a | types | | `path` is a `String` and `baud` a whole number; a `Float` is a misuse case |
| [nest-in-a-function-that-passes-it-on](nest-in-a-function-that-passes-it-on.kav) | nest | failure | inside `close_serial`, in a function that passes its error on |
| n/a | chain | | the number it gives goes to the other `_serial` calls, which need an open port |
| n/a | places | | the same as `open_serial` |
| n/a | mix | | needs an open port (see above) |
| [edges-a-negative-baud](edges-a-negative-baud.kav) | edges | failure | a baud of -1 |
| [fails-baud-zero-before-opening](fails-baud-zero-before-opening.kav) | fails | failure | a baud of 0 |
| [fails-a-folder-is-not-a-port](fails-a-folder-is-not-a-port.kav) | fails | failure | the working folder, `.` |
| [misuse-baud-is-whole](misuse-baud-is-whole.kav) | misuse | negative | a `Float` baud |
| [misuse-without-try](misuse-without-try.kav) | misuse | negative | the error left unhandled |
| n/a | recipes | | needs an open port (see above) |
| [stages-test-needs-serial](stages-test-needs-serial.kav) | stages | negative | a `test` block without `uses Serial` is refused at check |
