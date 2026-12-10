# std.log.trace_id

`log.trace_id() -> String?`: the current trace's id, 32 hexadecimal digits, or `none` outside a span: for an error page or a header in a reply. Spec [14.12](../../../../docs/spec/14-standard-library/12-log.md#traces).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-32-hex-digits](basic-32-hex-digits.kav) | basic | positive | 32 digits inside a span |
| n/a | forms | | one way to write it: `log.trace_id()` |
| n/a | layout | | made by the tool from other cases |
| n/a | inputs | | it takes no arguments |
| n/a | types | | it always gives a `String?` |
| [nest-in-an-error-page](nest-in-an-error-page.kav) | nest | positive | in interpolation |
| [chain-optional-then-upper](chain-optional-then-upper.kav) | chain | positive | `?.upper()`, inside and outside a span |
| [places-in-a-spawned-task](places-in-a-spawned-task.kav) | places | positive | in a task spawned in a span |
| [mix-a-reply-record](mix-a-reply-record.kav) | mix | positive | a field of a record |
| [mix-a-dict-printed-whole](mix-a-dict-printed-whole.kav) | mix | positive | ids in a dict of optionals, printed whole |
| n/a | edges | | outside a span it is `none`: conformance below |
| [misuse-an-argument](misuse-an-argument.kav) | misuse | negative | an argument |
| n/a | fails | | it never fails: outside a span it gives `none` |
| [recipes-quote-the-trace-on-failure](recipes-quote-the-trace-on-failure.kav) | recipes | positive | a failed request's reply quotes the trace |
| [recipes-reply-headers-name-the-trace](recipes-reply-headers-name-the-trace.kav) | recipes | positive | a reply header with the trace id only inside a span |
| [recipes-tasks-of-one-request](recipes-tasks-of-one-request.kav) | recipes | positive | spawned lookups keep the request's trace |
| n/a | stages | | no arguments and no contract: every stage gives the same id or `none` |

Outside a span: conformance [log-name-span-outside-a-span-does-nothing](../../../conformance/14-standard-library/log-name-span-outside-a-span-does-nothing.kav), [spans-carry-the-trace](../../../conformance/14-standard-library/spans-carry-the-trace.kav).
