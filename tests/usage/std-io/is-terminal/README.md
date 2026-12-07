# std.io.is_terminal

`io.is_terminal() -> Bool` says whether standard output is a terminal: `false` for a file, a pipe or a test. It needs `Console`. See [spec 14.6](../../../../docs/spec/14-standard-library/06-io-and-cli.md).

A case's output is captured, so it is never a terminal here.

| Case | Category | Check | About |
|---|---|---|---|
| [conformance: io-input-ends-with-none](../../../conformance/14-standard-library/io-input-ends-with-none.kav) | basic | positive | `false` under a test runner |
| n/a | forms | | not required for a function |
| n/a | inputs | | it takes no arguments |
| [nest-plain-output-for-a-pipe](nest-plain-output-for-a-pipe.kav) | nest | positive | inside an `if` |
| n/a | chain | | it gives a `Bool`, which has no method to chain |
| n/a | edges | | it takes nothing, and a case's output is never a terminal |
| [misuse-a-stream-argument](misuse-a-stream-argument.kav) | misuse | negative | an argument passed to it |
| [recipes-progress-or-a-log](recipes-progress-or-a-log.kav) | recipes | positive | a progress line on a terminal, plain lines otherwise |
| [stages-false-under-test](stages-false-under-test.kav) | stages | positive | Under kavach test the output goes to the test, not to a terminal, so io.is_terminal is false there on any machine. |
