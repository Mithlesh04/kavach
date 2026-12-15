# std.devices.open_serial

`devices.open_serial(path, baud) -> SerialPort ! DeviceError` opens the serial port at `path` at `baud` bits a second; `port.write`, `port.read` and `port.close` use it. It needs `Serial`. A baud rate that isn't above 0 fails with `Failed` before any port is opened, on every machine, so these cases never touch a real port. Spec [14.18](../../../../docs/spec/14-standard-library/18-devices.md).

| Case | Category | Check | About |
|---|---|---|---|
| [forms-named-arguments](forms-named-arguments.kav) | forms | failure | `path:` and `baud:` passed by name |
| [inputs-baud-from-a-list](inputs-baud-from-a-list.kav) | inputs | failure | a baud of 0 from a list, matched as `Failed` |
| [nest-in-a-function-that-can-fail](nest-in-a-function-that-can-fail.kav) | nest | failure | passed on with `try` to the caller |
| [edges-any-path-with-baud-zero.cases.toml](edges-any-path-with-baud-zero.cases.toml) | edges | failure, 3 rows | an empty, a Unicode and a spaced path, kept as written in the error; a 0 written in the code fails while running, not when compiling |
| [edges-a-negative-baud](edges-a-negative-baud.kav) | edges | failure | a baud of -1 |
| [fails-a-folder-is-not-a-port](fails-a-folder-is-not-a-port.kav) | fails | failure | the working folder, `.` |
| [misuse-baud-is-whole](misuse-baud-is-whole.kav) | misuse | negative | a `Float` baud |
| [misuse-without-try](misuse-without-try.kav) | misuse | negative | the error left unhandled |
| [misuse-by-the-ports-number](misuse-by-the-ports-number.kav) | misuse | negative | `open_serial_id`, which is for the standard library only |
| [recipes-explain-a-bad-board-setting](recipes-explain-a-bad-board-setting.kav) | recipes | failure | settings from a record, the error explained in one line |
| [conformance: devices-baud-zero-is-refused](../../../conformance/14-standard-library/devices-baud-zero-is-refused.kav) | fails | conformance | baud 0 and below |
| [conformance: devices-a-missing-port-is-not-found](../../../conformance/14-standard-library/devices-a-missing-port-is-not-found.kav) | fails | conformance | a missing port is `NotFound` |
| [conformance: devices-a-folder-is-not-a-serial-port](../../../conformance/14-standard-library/devices-a-folder-is-not-a-serial-port.kav) | fails | conformance | a folder is `Failed` |
| [conformance: serial-ports-need-the-serial-capability](../../../conformance/14-standard-library/serial-ports-need-the-serial-capability.kav) | misuse | conformance | `Serial` must be listed |
| n/a | basic, chain, mix | | opening a real port, and writing or reading after it, depend on the machine's devices; 11.5 has no fake for `Serial`, so only what fails before a port opens is checked |
| n/a | layout | | made by the tool from the other cases |
| n/a | types | | `path` is a `String` and `baud` a whole number; a `Float` is the misuse case |
| n/a | places | | the same as any function that lists `Serial`; a place that changes the result needs an open port |
| [stages-generated-tests-skip-serial](stages-generated-tests-skip-serial.kav) | stages | positive | Serial has no fake yet, so kavach test makes no generated cases for a function that uses it: its ensure, which no result meets, is never tried, and the run passes. |
| [stages-test-needs-serial](stages-test-needs-serial.kav) | stages | negative | main has every capability, but a test block has none it isn't given: opening a port in a test without uses Serial is refused by kavach check, and no port is touched. |
