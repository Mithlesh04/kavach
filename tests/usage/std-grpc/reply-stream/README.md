# std.grpc.reply_stream

`grpc.reply_stream<T>(values) -> GrpcReply` makes a handler's answer that streams `values`, one message each: `GrpcReply.Stream(messages)`. The client reads them with `grpc.each` as they arrive. It needs no capability ([spec 14.14](../../../../docs/spec/14-standard-library/14-grpc.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-three-updates](basic-three-updates.kav) | basic | positive | Three values, three messages, in order |
| [conformance: grpc-streams-deliver-each-message](../../../conformance/14-standard-library/grpc-streams-deliver-each-message.kav) | basic | positive | Covered by conformance: over the network |
| [forms-named-arguments.cases.toml](../forms-named-arguments.cases.toml) | forms | positive, 1 row | by name, its type written out: row `reply_stream` |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| n/a | inputs | | It takes one list; how lists are made is the list's own cases |
| [types-record-shapes.cases.toml](../types-record-shapes.cases.toml) | types | positive, 1 row | `T` a record of another shape: row `reply_stream` |
| [nest-from-a-mapped-list](nest-from-a-mapped-list.kav) | nest | positive | The list built inside the call |
| n/a | chain | | A `GrpcReply` has no methods: it is returned or matched |
| [places-in-a-lambda.cases.toml](../places-in-a-lambda.cases.toml) | places | positive, 1 row | inside a lambda `map` runs: row `reply_stream` |
| [mix-a-handler-with-match.cases.toml](../mix-a-handler-with-match.cases.toml) | mix | positive, 1 row | picked by `if` or `match` in a handler, each reply matched in a `for` loop: row `reply_stream` |
| [mix-a-handler-with-optional-fields.cases.toml](../mix-a-handler-with-optional-fields.cases.toml) | mix | positive, 1 row | in a handler for a record with an optional field and a limit from a module constant; each reply matched with a guard and decoded with a `catch` fallback: row `reply_stream` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 3 rows | None, one, a thousand |
| [misuse-one-value-not-a-list](misuse-one-value-not-a-list.kav) | misuse | negative | One value where a list goes |
| n/a | fails | | `reply_stream` can't fail |
| [recipes-stream-search-results](recipes-stream-search-results.kav) | recipes | positive | Search results streamed one product each |
| [recipes-the-first-fibonacci-numbers](recipes-the-first-fibonacci-numbers.kav) | recipes | positive | Fibonacci numbers, the 0 as an empty message |
| [recipes-stream-the-rows-of-a-csv](recipes-stream-the-rows-of-a-csv.kav) | recipes | positive | CSV rows streamed to a client |
| n/a | stages | | no capability, and no `require` the compiler can check against a value known while compiling (7.7): it gives the same result at every stage |
