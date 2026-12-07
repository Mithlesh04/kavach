# std.log.warn

`log.warn(event)`: writes the event at level `warn`: something unexpected that the program handled. Spec [14.12](../../../../docs/spec/14-standard-library/12-log.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-a-retry](basic-a-retry.kav) | basic | positive | one record |
| n/a | forms | | one way to write it: `log.warn(event)` |
| n/a | layout | | made by the tool from other cases |
| [inputs-an-event-with-display](inputs-an-event-with-display.kav) | inputs | positive | a `Display` event, from a variable |
| n/a | types | | any type that implements `LogEvent`, as for `info` |
| [nest-in-a-catch](nest-in-a-catch.kav) | nest | positive | in a `catch` |
| n/a | chain | | it gives nothing |
| [places-in-a-spawned-task](places-in-a-spawned-task.kav) | places | positive | in a spawned task |
| [mix-a-union-field](mix-a-union-field.kav) | mix | positive | an enum's variant as a field |
| [edges-an-event-with-no-fields](edges-an-event-with-no-fields.kav) | edges | positive | no fields |
| [misuse-a-level-as-an-argument](misuse-a-level-as-an-argument.kav) | misuse | negative | an extra argument |
| n/a | fails | | logging never fails: no error and no `require` |
| [recipes-warn-on-each-retry](recipes-warn-on-each-retry.kav) | recipes | positive | a warning for each failed attempt |
| n/a | stages | | no contract, and the spec gives no stage its own rule for events: every stage writes the same lines |
