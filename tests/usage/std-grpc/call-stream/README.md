# std.grpc.call_stream

`grpc.call_stream<Req, Res>(target, method, requests) -> Res ! GrpcError` is client streaming: it sends each of `requests` as its own message on one call, ends the stream, and decodes the one answer into a `Res`. The handler gets them all in `call.messages` (`grpc.read_all`), and `call.message` is the first. It needs `Net` ([spec 14.14](../../../../docs/spec/14-standard-library/14-grpc.md)). Every case calls a server the same program starts on `127.0.0.1:0`.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-send-every-price](basic-send-every-price.kav) | basic | positive | Three messages, one answer |
| [chain-answer-in-a-sentence](chain-answer-in-a-sentence.kav) | chain | positive | The answer's text upper-cased |
| [edges-one-message-is-also-the-first](edges-one-message-is-also-the-first.kav) | edges | positive | One request reads as `call.message` |
| [misuse-one-request-not-a-list](misuse-one-request-not-a-list.kav) | misuse | negative | One request where a list goes |
| [recipes-sum-meter-readings](recipes-sum-meter-readings.kav) | recipes | positive | A day of meter readings summed on one call |
| [conformance: grpc-client-streams-send-every-message](../../../conformance/14-standard-library/grpc-client-streams-send-every-message.kav) | fails | failure | Covered by conformance: no requests, answered with `Status` |
| n/a | inputs | | The requests are one list; the ways to pass a value are `call`'s inputs |
| n/a | nest | | Covered by `call`'s nest: the answer is used the same way |
| [stages-test-needs-net.cases.toml](../stages-test-needs-net.cases.toml), row `std.grpc.call_stream` | stages | negative | `main` has every capability; a `test` block without `uses Net` is refused at check |
