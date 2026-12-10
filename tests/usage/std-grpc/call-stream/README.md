# std.grpc.call_stream

`grpc.call_stream<Req, Res>(target, method, requests) -> Res ! GrpcError` is client streaming: it sends each of `requests` as its own message on one call, ends the stream, and decodes the one answer into a `Res`. The handler gets them all in `call.messages` (`grpc.read_all`), and `call.message` is the first. It needs `Net` ([spec 14.14](../../../../docs/spec/14-standard-library/14-grpc.md)). Every case calls a server the same program starts on `127.0.0.1:0`.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-send-every-price](basic-send-every-price.kav) | basic | positive | Three messages, one answer |
| [forms-network-named-arguments.cases.toml](../forms-network-named-arguments.cases.toml) | forms | positive, 1 row | every argument by name: row `call_stream` |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| n/a | inputs | | The requests are one list; the ways to pass a value are `call`'s inputs |
| [types-request-and-answer.cases.toml](../types-request-and-answer.cases.toml) | types | positive, 1 row | two record types as `Req` and `Res`: row `call_stream` |
| n/a | nest | | Covered by `call`'s nest: the answer is used the same way |
| [chain-answer-in-a-sentence](chain-answer-in-a-sentence.kav) | chain | positive | The answer's text upper-cased |
| [places-in-a-spawned-task.cases.toml](../places-in-a-spawned-task.cases.toml) | places | positive, 1 row | in a spawned task, out of `wait`: row `call_stream` |
| [mix-network-in-a-for-loop.cases.toml](../mix-network-in-a-for-loop.cases.toml) | mix | positive, 1 row | with a `for` loop or a handler that matches the method: row `call_stream` |
| [mix-network-with-optional-fields.cases.toml](../mix-network-with-optional-fields.cases.toml) | mix | positive, 1 row | in a `for` loop with a `catch` fallback, against a handler that matches a request's optional field with a guard: row `call_stream` |
| [edges-one-message-is-also-the-first](edges-one-message-is-also-the-first.kav) | edges | positive | One request reads as `call.message` |
| [misuse-one-request-not-a-list](misuse-one-request-not-a-list.kav) | misuse | negative | One request where a list goes |
| [conformance: grpc-client-streams-send-every-message](../../../conformance/14-standard-library/grpc-client-streams-send-every-message.kav) | fails | failure | Covered by conformance: no requests, answered with `Status` |
| [recipes-sum-meter-readings](recipes-sum-meter-readings.kav) | recipes | positive | A day of meter readings summed on one call |
| [recipes-count-the-words-of-a-text](recipes-count-the-words-of-a-text.kav) | recipes | positive | a text sent one word per message |
| [recipes-tally-the-ballots](recipes-tally-the-ballots.kav) | recipes | positive | ballots streamed and tallied |
| [stages-test-needs-net.cases.toml](../stages-test-needs-net.cases.toml), row `std.grpc.call_stream` | stages | negative | `main` has every capability; a `test` block without `uses Net` is refused at check |
