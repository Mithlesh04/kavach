# std.grpc.call

`grpc.call<Req, Res>(target, method, request) -> Res ! GrpcError` calls `method` (`/shop.Orders/Place`) on the server at `target` with `request`, and decodes its answer into a `Res`. A status other than OK fails with `Status(code, message)`; nobody listening fails with `Network`. `http://` targets speak HTTP/2 without encryption. It needs `Net` ([spec 14.14](../../../../docs/spec/14-standard-library/14-grpc.md)). Every case calls a server the same program starts on `127.0.0.1:0`.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-quote-a-basket](basic-quote-a-basket.kav) | basic | positive | A typed request and answer |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 4 rows | The request as a literal, a variable, a lambda's result, a computed field |
| [nest-in-a-template](nest-in-a-template.kav) | nest | positive | Inside a template |
| [chain-answer-to-sorted-names](chain-answer-to-sorted-names.kav) | chain | positive | A list in the answer sorted and joined |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | Empty, past ASCII, long text, the smallest Int |
| [misuse-request-of-another-type](misuse-request-of-another-type.kav) | misuse | negative | Text where the request record goes |
| [places-in-a-task](places-in-a-task.kav) | places | positive | Called in a spawned task, read with `wait` |
| [recipes-total-a-bill](recipes-total-a-bill.kav) | recipes | failure | A till prices each item, skipping the one with no price |
| [conformance: grpc-calls-from-types](../../../conformance/14-standard-library/grpc-calls-from-types.kav) | fails | failure | Covered by conformance: `Status` from the handler and an unknown method |
| [conformance: grpc-a-server-nobody-runs-is-a-network-error](../../../conformance/14-standard-library/grpc-a-server-nobody-runs-is-a-network-error.kav) | fails | failure | Covered by conformance: `Network(Refused)` |
| [conformance: grpc-calls-need-net](../../../conformance/14-standard-library/grpc-calls-need-net.kav) | misuse | negative | Covered by conformance: `call` without `Net` |
| [conformance: grpc-a-plain-call-to-a-stream-gives-the-first](../../../conformance/14-standard-library/grpc-a-plain-call-to-a-stream-gives-the-first.kav) | edges | positive | Covered by conformance: a call to a streaming method |
| [stages-test-needs-net.cases.toml](../stages-test-needs-net.cases.toml), row `std.grpc.call` | stages | negative | `main` has every capability; a `test` block without `uses Net` is refused at check |
