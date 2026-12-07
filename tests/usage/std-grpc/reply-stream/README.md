# std.grpc.reply_stream

`grpc.reply_stream<T>(values) -> GrpcReply` makes a handler's answer that streams `values`, one message each: `GrpcReply.Stream(messages)`. The client reads them with `grpc.each` as they arrive. It needs no capability ([spec 14.14](../../../../docs/spec/14-standard-library/14-grpc.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-three-updates](basic-three-updates.kav) | basic | positive | Three values, three messages, in order |
| [nest-from-a-mapped-list](nest-from-a-mapped-list.kav) | nest | positive | The list built inside the call |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 3 rows | None, one, a thousand |
| [misuse-one-value-not-a-list](misuse-one-value-not-a-list.kav) | misuse | negative | One value where a list goes |
| [recipes-stream-search-results](recipes-stream-search-results.kav) | recipes | positive | Search results streamed one product each |
| [conformance: grpc-streams-deliver-each-message](../../../conformance/14-standard-library/grpc-streams-deliver-each-message.kav) | basic | positive | Covered by conformance: over the network |
| n/a | inputs | | It takes one list; how lists are made is the list's own cases |
| n/a | chain | | A `GrpcReply` has no methods: it is returned or matched |
| n/a | fails | | `reply_stream` can't fail |
| n/a | stages | | no capability, and no `require` the compiler can check against a value known while compiling (7.7): it gives the same result at every stage |
