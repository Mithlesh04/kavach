# std.log.traceparent

`log.traceparent() -> String?`: the current span's W3C `traceparent` header (`00-<trace id>-<span id>-<flags>`), or `none` outside a span. With `log.span(name, from: header)` it carries a trace over any connection. Spec [14.12](../../../../docs/spec/14-standard-library/12-log.md#traces).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-the-trace-in-the-header](basic-the-trace-in-the-header.kav) | basic | positive | the version and the trace id |
| n/a | forms | | one way to write it: `log.traceparent()` |
| n/a | layout | | made by the tool from other cases |
| n/a | inputs | | it takes no arguments |
| n/a | types | | it always gives a `String?` |
| [nest-passed-to-the-next-span](nest-passed-to-the-next-span.kav) | nest | positive | given to later spans' `from:` |
| [chain-split-into-four-parts](chain-split-into-four-parts.kav) | chain | positive | then `split` |
| [places-in-a-spawned-task](places-in-a-spawned-task.kav) | places | positive | in a task spawned in a span |
| [mix-a-message-record](mix-a-message-record.kav) | mix | positive | an optional field of a record |
| [mix-a-header-through-a-channel](mix-a-header-through-a-channel.kav) | mix | positive | in a message's dict, through a channel to a task |
| [edges-outside-a-span](edges-outside-a-span.kav) | edges | positive | `none` before and after a span |
| [misuse-the-optional-used-as-text](misuse-the-optional-used-as-text.kav) | misuse | negative | a `String?` used as a `String` |
| n/a | fails | | it never fails: outside a span it gives `none` |
| [recipes-carry-a-trace-over-a-queue](recipes-carry-a-trace-over-a-queue.kav) | recipes | positive | a trace carried on queued messages |
| [recipes-a-trace-carried-in-a-file](recipes-a-trace-carried-in-a-file.kav) | recipes | positive | the header written to a file and continued from it |
| [recipes-the-parts-of-a-header](recipes-the-parts-of-a-header.kav) | recipes | positive | the header's four parts and their lengths |
| n/a | stages | | no arguments and no contract: every stage gives the same header or `none` |

The header's shape: conformance [log-traceparent-names-the-trace-and-span](../../../conformance/14-standard-library/log-traceparent-names-the-trace-and-span.kav).
