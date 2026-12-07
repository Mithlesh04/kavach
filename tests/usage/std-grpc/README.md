# std-grpc

Usage cases for `std.grpc`, gRPC clients and servers from Kavach types ([spec 14.14](../../../docs/spec/14-standard-library/14-grpc.md)). Format: [format.md](../format.md).

Every case that uses the network has `Needs: net` and calls only a server the same program starts on `127.0.0.1:0`, over `http://`; none prints an address or a port. The message functions (`encode`, `decode`, `read`, `read_all`, `reply`, `reply_stream`, `failed`) work on values, so their cases build a `GrpcCall` by hand and need no network.

Every item has a `recipes` case. `layout` cases are made by the tool from the others. No item has a `mix` case yet, and only `call` and `encode` have `places` cases.

| Item | Folder | Cases | Missing |
|---|---|---|---|
| `std.grpc.call` | [call/](call/README.md) | 14 (12 positive, 1 negative, 1 failure) | mix |
| `std.grpc.call_stream` | [call-stream/](call-stream/README.md) | 5 (4 positive, 1 negative) | places, mix (inputs, nest n/a) |
| `std.grpc.each` | [each/](each/README.md) | 4 (2 positive, 1 negative, 1 failure) | places, mix (inputs, nest, chain n/a) |
| `std.grpc.each_stream` | [each-stream/](each-stream/README.md) | 4 (3 positive, 1 negative) | places, mix (inputs, nest, chain n/a) |
| `std.grpc.serve` | [serve/](serve/README.md) | 8 (5 positive, 2 negative, 1 failure) | places, mix (nest, chain n/a) |
| `std.grpc.serve_talks` | [serve-talks/](serve-talks/README.md) | 4 (3 positive, 1 negative) | places, mix (inputs, nest, chain n/a) |
| `std.grpc.talk_with` | [talk-with/](talk-with/README.md) | 5 (4 positive, 1 negative) | places, mix (inputs, nest, chain n/a) |
| `std.grpc.read` | [read/](read/README.md) | 8 (6 positive, 1 negative, 1 failure) | places, mix |
| `std.grpc.read_all` | [read-all/](read-all/README.md) | 10 (8 positive, 1 negative, 1 failure) | places, mix (inputs n/a) |
| `std.grpc.reply` | [reply/](reply/README.md) | 8 (7 positive, 1 negative) | places, mix (chain n/a) |
| `std.grpc.reply_stream` | [reply-stream/](reply-stream/README.md) | 7 (6 positive, 1 negative) | places, mix (inputs, chain n/a) |
| `std.grpc.failed` | [failed/](failed/README.md) | 11 (10 positive, 1 negative) | places, mix (chain n/a) |
| `std.grpc.encode` | [encode/](encode/README.md) | 17 (16 positive, 1 negative) | mix; edges: zero values, the spec doesn't say |
| `std.grpc.decode` | [decode/](decode/README.md) | 13 (10 positive, 1 negative, 2 failure) | places, mix |
| `stages`: the 5 client calls | [stages-test-needs-net.cases.toml](stages-test-needs-net.cases.toml) | 5 (5 negative) | - |
