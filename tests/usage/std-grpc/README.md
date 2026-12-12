# std-grpc

Usage cases for `std.grpc`, gRPC clients and servers from Kavach types ([spec 14.14](../../../docs/spec/14-standard-library/14-grpc.md)). Format: [format.md](../format.md).

Every case that uses the network has `Needs: net` and calls only a server the same program starts on `127.0.0.1:0`, over `http://`; none prints an address or a port. The message functions (`encode`, `decode`, `read`, `read_all`, `reply`, `reply_stream`, `failed`) work on values, so their cases build a `GrpcCall` by hand and need no network.

Every item has a `recipes` case. `layout` cases are made by the tool from the others. The `forms`, `types`, `places` and `mix` tables below cover several items each, one row per item.

| Item | Folder | Cases | Missing |
|---|---|---|---|
| `std.grpc.call` | [call/](call/README.md) | 15 (13 positive, 1 negative, 1 failure) | - |
| `std.grpc.call_stream` | [call-stream/](call-stream/README.md) | 6 (5 positive, 1 negative) | - |
| `std.grpc.each` | [each/](each/README.md) | 5 (3 positive, 1 negative, 1 failure) | - |
| `std.grpc.each_stream` | [each-stream/](each-stream/README.md) | 5 (4 positive, 1 negative) | - |
| `std.grpc.serve` | [serve/](serve/README.md) | 9 (6 positive, 2 negative, 1 failure) | - |
| `std.grpc.serve_talks` | [serve-talks/](serve-talks/README.md) | 5 (4 positive, 1 negative) | - |
| `std.grpc.talk_with` | [talk-with/](talk-with/README.md) | 6 (5 positive, 1 negative) | - |
| `std.grpc.read` | [read/](read/README.md) | 9 (7 positive, 1 negative, 1 failure) | - |
| `std.grpc.read_all` | [read-all/](read-all/README.md) | 11 (9 positive, 1 negative, 1 failure) | - |
| `std.grpc.reply` | [reply/](reply/README.md) | 9 (8 positive, 1 negative) | - |
| `std.grpc.reply_stream` | [reply-stream/](reply-stream/README.md) | 8 (7 positive, 1 negative) | - |
| `std.grpc.failed` | [failed/](failed/README.md) | 12 (11 positive, 1 negative) | - |
| `std.grpc.encode` | [encode/](encode/README.md) | 18 (17 positive, 1 negative) | - |
| `std.grpc.decode` | [decode/](decode/README.md) | 14 (11 positive, 1 negative, 2 failure) | - |
| `stages`: the 5 client calls | [stages-test-needs-net.cases.toml](stages-test-needs-net.cases.toml) | 5 (5 negative) | - |
| `forms`: the message functions | [forms-named-arguments.cases.toml](forms-named-arguments.cases.toml) | 7 (7 positive) | - |
| `forms`: the network functions | [forms-network-named-arguments.cases.toml](forms-network-named-arguments.cases.toml) | 7 (7 positive) | - |
| `types`: 5 message functions | [types-record-shapes.cases.toml](types-record-shapes.cases.toml) | 5 (5 positive) | - |
| `types`: the 5 client calls | [types-request-and-answer.cases.toml](types-request-and-answer.cases.toml) | 5 (5 positive) | - |
| `places`: 6 message functions | [places-in-a-lambda.cases.toml](places-in-a-lambda.cases.toml) | 6 (6 positive) | - |
| `places`: 4 client calls | [places-in-a-spawned-task.cases.toml](places-in-a-spawned-task.cases.toml) | 4 (4 positive) | - |
| `mix`: the message functions | [mix-a-handler-with-match.cases.toml](mix-a-handler-with-match.cases.toml) | 7 (7 positive) | - |
| `mix`: the network functions | [mix-network-in-a-for-loop.cases.toml](mix-network-in-a-for-loop.cases.toml) | 7 (7 positive) | - |
| `mix`: the message functions, with optional fields | [mix-a-handler-with-optional-fields.cases.toml](mix-a-handler-with-optional-fields.cases.toml) | 7 (7 positive) | - |
| `mix`: the network functions, with optional fields | [mix-network-with-optional-fields.cases.toml](mix-network-with-optional-fields.cases.toml) | 7 (7 positive) | - |
