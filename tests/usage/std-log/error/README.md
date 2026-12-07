# std.log.error

`log.error(event)`: writes the event at level `error`, the highest: something that failed. Spec [14.12](../../../../docs/spec/14-standard-library/12-log.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-a-failed-payment](basic-a-failed-payment.kav) | basic | positive | one record |
| n/a | forms | | one way to write it: `log.error(event)` |
| n/a | layout | | made by the tool from other cases |
| [inputs-an-error-value-as-a-field](inputs-an-error-value-as-a-field.kav) | inputs | positive | an error value written into a field |
| n/a | types | | any type that implements `LogEvent`, as for `info` |
| [nest-in-a-match-arm](nest-in-a-match-arm.kav) | nest | positive | in a `match` arm of a `catch` |
| n/a | chain | | it gives nothing |
| [places-in-a-method](places-in-a-method.kav) | places | positive | in a type's method |
| [mix-a-record-inside-the-event](mix-a-record-inside-the-event.kav) | mix | positive | a record as a field |
| [edges-a-secret-field](edges-a-secret-field.kav) | edges | positive | only a secret field |
| [misuse-a-panic-message](misuse-a-panic-message.kav) | misuse | negative | a template |
| n/a | fails | | logging never fails: no error and no `require` |
| [recipes-skip-bad-rows](recipes-skip-bad-rows.kav) | recipes | positive | an error per bad row, the rest imported |
| n/a | stages | | no contract, and the spec gives no stage its own rule for events: every stage writes the same lines |
