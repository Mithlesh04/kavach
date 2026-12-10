# std.grpc.call

`grpc.call<Req, Res>(target, method, request) -> Res ! GrpcError` calls `method` (`/shop.Orders/Place`) on the server at `target` with `request`, and decodes its answer into a `Res`. A status other than OK fails with `Status(code, message)`; nobody listening fails with `Network`. `http://` targets speak HTTP/2 without encryption. It needs `Net` ([spec 14.14](../../../../docs/spec/14-standard-library/14-grpc.md)). Every case calls a server the same program starts on `127.0.0.1:0`.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-quote-a-basket](basic-quote-a-basket.kav) | basic | positive | A typed request and answer |
| [forms-network-named-arguments.cases.toml](../forms-network-named-arguments.cases.toml) | forms | positive, 1 row | every argument by name: row `call` |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 4 rows | The request as a literal, a variable, a lambda's result, a computed field |
| [types-request-and-answer.cases.toml](../types-request-and-answer.cases.toml) | types | positive, 1 row | two record types as `Req` and `Res`: row `call` |
| [nest-in-a-template](nest-in-a-template.kav) | nest | positive | Inside a template |
| [chain-answer-to-sorted-names](chain-answer-to-sorted-names.kav) | chain | positive | A list in the answer sorted and joined |
| [places-in-a-task](places-in-a-task.kav) | places | positive | Called in a spawned task, read with `wait` |
| [mix-network-in-a-for-loop.cases.toml](../mix-network-in-a-for-loop.cases.toml) | mix | positive, 1 row | with a `for` loop or a handler that matches the method: row `call` |
| [mix-network-with-optional-fields.cases.toml](../mix-network-with-optional-fields.cases.toml) | mix | positive, 1 row | in a `for` loop with a `catch` fallback, against a handler that matches a request's optional field with a guard: row `call` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | Empty, past ASCII, long text, the smallest Int |
| [conformance: grpc-a-plain-call-to-a-stream-gives-the-first](../../../conformance/14-standard-library/grpc-a-plain-call-to-a-stream-gives-the-first.kav) | edges | positive | Covered by conformance: a call to a streaming method |
| [misuse-request-of-another-type](misuse-request-of-another-type.kav) | misuse | negative | Text where the request record goes |
| [conformance: grpc-calls-need-net](../../../conformance/14-standard-library/grpc-calls-need-net.kav) | misuse | negative | Covered by conformance: `call` without `Net` |
| [conformance: grpc-calls-from-types](../../../conformance/14-standard-library/grpc-calls-from-types.kav) | fails | failure | Covered by conformance: `Status` from the handler and an unknown method |
| [conformance: grpc-a-server-nobody-runs-is-a-network-error](../../../conformance/14-standard-library/grpc-a-server-nobody-runs-is-a-network-error.kav) | fails | failure | Covered by conformance: `Network(Refused)` |
| [recipes-total-a-bill](recipes-total-a-bill.kav) | recipes | failure | A till prices each item, skipping the one with no price |
| [recipes-a-rate-with-a-fallback](recipes-a-rate-with-a-fallback.kav) | recipes | positive | a stored rate when the service has none |
| [recipes-ask-three-shops-at-once](recipes-ask-three-shops-at-once.kav) | recipes | positive | three calls in three tasks, answers in list order |
| [stages-test-needs-net.cases.toml](../stages-test-needs-net.cases.toml), row `std.grpc.call` | stages | negative | `main` has every capability; a `test` block without `uses Net` is refused at check |
