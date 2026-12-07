# std.log.info

`log.info(event)`: writes the event at level `info`, as one line on standard output: `INFO`, a space, and the event in its printed form (1.11). Only values of types that implement `LogEvent` can be logged. Spec [14.12](../../../../docs/spec/14-standard-library/12-log.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-an-event](basic-an-event.kav) | basic | positive | one record |
| n/a | forms | | one way to write it: `log.info(event)` |
| n/a | layout | | made by the tool from other cases |
| [inputs-a-variable-and-a-call](inputs-a-variable-and-a-call.kav) | inputs | positive | a variable, a call |
| n/a | types | | any type that implements `LogEvent`; the field types are in `edges` |
| [nest-in-a-loop-with-a-call-inside](nest-in-a-loop-with-a-call-inside.kav) | nest | positive | in a loop, between prints |
| n/a | chain | | it gives nothing, so nothing follows it |
| [places-inside-a-lambda](places-inside-a-lambda.kav) | places | positive | in a lambda given to `for_each` |
| [mix-an-event-type-set-lower](mix-an-event-type-set-lower.kav) | mix | positive | `[log.levels]` writes one type below `level` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | empty text, Devanagari, a list, `none`, `0.00` |
| [misuse-a-list-of-events](misuse-a-list-of-events.kav) | misuse | negative | a list of events |
| n/a | fails | | logging never fails: no error and no `require` |
| [recipes-log-each-order-placed](recipes-log-each-order-placed.kav) | recipes | positive | one event per order placed |
| n/a | stages | | no contract, and the spec gives no stage its own rule for events: every stage writes the same lines |

Text refused, a record that isn't an event, secrets hidden, `Display`, no capability: conformance [log-takes-only-events](../../../conformance/14-standard-library/log-takes-only-events.kav), [log-a-record-without-log-event-cant-be-logged](../../../conformance/14-standard-library/log-a-record-without-log-event-cant-be-logged.kav), [log-hides-secrets](../../../conformance/14-standard-library/log-hides-secrets.kav), [log-display-chooses-the-written-form](../../../conformance/14-standard-library/log-display-chooses-the-written-form.kav), [log-needs-no-capability](../../../conformance/14-standard-library/log-needs-no-capability.kav).
