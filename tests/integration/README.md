# Integration tests

Larger Kavach programs that exercise many features together. Each file's `test` blocks run with `kavach test` (the Rust test `tools/cli/tests/integration.rs` runs them all).

| File | What it checks |
|---|---|
| [fuzz-decoders.kav](fuzz-decoders.kav) | Hostile and corrupted bytes never crash the wire decoders: Protocol Buffers (`grpc.decode<T>`), HPACK, QPACK (to-do item 4) |
| [fuzz-urls.kav](fuzz-urls.kav) | Hostile URLs, methods and headers never crash the HTTP client or change its request: byte soup and damaged URLs read as `BadUrl` or a clean target, and sent to a local server, never add a line or header; hostile methods and request headers, and handlers' hostile response headers, are refused or sent exactly as meant; hostile HTTP/2 request headers get 400 from `http.serve`, and only they (to-do item 11) |
| [fuzz-wire.kav](fuzz-wire.kav) | A server answering junk never crashes the HTTP/1 and HTTP/2 clients, and hostile text never crashes `json.decode<T>` (to-do item 4) |
| [fuzz-servers.kav](fuzz-servers.kav) | Hostile clients never crash the servers: junk and damaged requests to `http.serve` over HTTP/1, HTTP/2, a WebSocket and a multipart form, and damaged messages to `grpc.serve`; the server still answers afterwards (to-do item 11) |
| [fuzz-text.kav](fuzz-text.kav) | Hostile text and bytes never crash the readers: times, zones and patterns, CSV, base64, JSON, run-time regular expressions, compressed data, images, and numbers read from text and bytes (to-do item 11) |
