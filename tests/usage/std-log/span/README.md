# std.log.span

`log.span(name) { … }`, and `log.span(name, from: header) { … }`: runs its block as one span of a trace, timed from its start to its end, and gives the block's value. A span inside another is its child. `from:` continues the trace a W3C `traceparent` header names, when the code isn't in a span already. Spec [14.12](../../../../docs/spec/14-standard-library/12-log.md#traces), [4.8](../../../../docs/spec/04-control-flow.md#48-blocks-given-to-a-call).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-a-block-gives-its-value](basic-a-block-gives-its-value.kav) | basic | positive | the block's value |
| n/a | forms | | its two forms, with and without `from:`, are in `basic` and `inputs` |
| n/a | layout | | made by the tool from other cases; the block starts on the call's line (4.8) |
| [inputs-continue-a-trace-from-a-header](inputs-continue-a-trace-from-a-header.kav) | inputs | positive | `from:` and a name in a variable |
| n/a | types | | it gives its block's value, whatever its type |
| [nest-a-span-inside-a-span](nest-a-span-inside-a-span.kav) | nest | positive | a child span |
| n/a | chain | | a block given to a call; its value is shown in `basic` |
| [places-a-function-that-can-fail](places-a-function-that-can-fail.kav) | places | positive | the body of a function that can fail, with `try` |
| [mix-events-inside-a-span](mix-events-inside-a-span.kav) | mix | positive | events written inside it |
| [mix-break-and-continue-in-the-block](mix-break-and-continue-in-the-block.kav) | mix | positive | `continue` and `break` inside the block act on the loop |
| [mix-return-from-the-block](mix-return-from-the-block.kav) | mix | positive | `return` inside the block leaves the function |
| [mix-the-value-of-a-match-arm](mix-the-value-of-a-match-arm.kav) | mix | positive | the value of `match` arms, one with a guard |
| [mix-inside-a-lambda-given-to-map](mix-inside-a-lambda-given-to-map.kav) | mix | positive | the body of a lambda given to `map`, with a closure |
| [edges-an-empty-block](edges-an-empty-block.kav) | edges | positive | an empty block |
| [misuse-a-number-for-a-name](misuse-a-number-for-a-name.kav) | misuse | negative | a number for the name |
| [fails-a-panic-in-the-block](fails-a-panic-in-the-block.kav) | fails | failure | a panic inside the block |
| [recipes-jobs-from-a-queue](recipes-jobs-from-a-queue.kav) | recipes | positive | each job continues its message's trace |
| [recipes-an-import-with-a-span-per-row](recipes-an-import-with-a-span-per-row.kav) | recipes | positive | a child span per row, all in the import's trace |
| [recipes-a-failing-step-ends-its-span](recipes-a-failing-step-ends-its-span.kav) | recipes | positive | a `fail` inside the span, caught by the caller |
| n/a | stages | | no contract on the name or header; `--tracy` builds and `KAVACH_TRACE` write outside standard output (see the group README) |

No trace before and after a span, tasks keep the trace, `from:` ignored inside a span: conformance [spans-carry-the-trace](../../../conformance/14-standard-library/spans-carry-the-trace.kav), [log-a-span-inside-another-is-its-child](../../../conformance/14-standard-library/log-a-span-inside-another-is-its-child.kav).
