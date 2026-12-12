# kavach-cli/audit-verify

`kavach audit verify <log> [--key <public key>]`: check an agent's audit log, where each record ends with `prev:`, the SHA-256 of the record before it as written, and the first record's `prev` is 64 zeros; with `--key`, each record's `signature:` too ([8.6](../../../../docs/spec/08-capabilities-and-agents/06-audit-log.md), [10.5](../../../../docs/spec/10-modules-and-packages/05-command-line.md)). Exit code 0 when the log holds, 1 at the first record that breaks. The logs here were hashed and signed outside Kavach, with the RFC 8032 test keys. Only the line of a log that holds, checked with `--key`, has a form in the spec, so the other cases check the exit code.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-two-records](basic-two-records.kav) | basic | positive | kavach audit verify checks a two-record audit log whose second record carries the hash of the first, and ends with exit code 0. |
| [forms-key](forms-key.kav) | forms | positive | kavach audit verify --key checks each record's Ed25519 signature too, and prints how many records it checked, each signed by the key. |
| [forms-json-lines](forms-json-lines.kav) | forms | positive | A log written as JSON lines chains each line to the one before with its last field, prev, and kavach audit verify checks it the same way. |
| [edges-last-record-removed](edges-last-record-removed.kav) | edges | positive | Removing records from the end of a log breaks no chain: a log cut back to its first record still holds, with exit code 0. |
| [misuse-unknown-option](misuse-unknown-option.kav) | misuse | failure | kavach audit verify takes a log and --key; an option it doesn't take, --strict, prints its usage with exit code 2. |
| [misuse-missing-log](misuse-missing-log.kav) | misuse | failure | A log that doesn't exist is a problem kavach audit verify reports, with exit code 1. |
| [fails-record-changed](fails-record-changed.kav) | fails | failure | A record changed after it was written no longer has the hash the next record carries, so kavach audit verify ends with exit code 1. |
| [fails-first-record-removed](fails-first-record-removed.kav) | fails | failure | A log whose first record was removed starts with a prev that is not 64 zeros, so kavach audit verify ends with exit code 1. |
| [fails-other-key](fails-other-key.kav) | fails | failure | Records signed by one key don't pass kavach audit verify --key with another key's public key: exit code 1. |
| [fails-key-but-not-signed](fails-key-but-not-signed.kav) | fails | failure | With --key, a record that has no signature line is not signed by the key, so kavach audit verify ends with exit code 1. |
| n/a | fails | | The line naming the record that breaks (`record 37 at line 112: …`): the spec doesn't say whether it goes to standard output or standard error |
| n/a | forms | | Without `--key`, the line "says so": its wording isn't given |
| [inputs-log-in-another-folder](inputs-log-in-another-folder.kav) | inputs | positive | kavach audit verify takes the path of any log, such as a copy kept in a backups folder, not only the one in the agent's folder. |
| n/a | chain, mix, recipes | | a log to check comes from an agent's run (8.6), with the clock's times in it and an agent folder (8.5); the cases here hold logs written and hashed outside Kavach, and a run that writes one is the agents' cases' work |
| n/a | layout, types, nest, places | | a command line, not code: the shell splits its words, so it has no layout; it takes words, not typed values; it can't sit inside an expression; it runs from a shell, not from a place in code |
| n/a | stages | | `kavach audit verify` is no stage: a case with `Command:` runs it instead of the stages (format.md) |
