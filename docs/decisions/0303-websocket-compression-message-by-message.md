# 0303. WebSocket messages compressed one by one, and deadlines on each call

- **Status:** Proposed
- **Date:** 2026-12-16
- **Changes:** spec [14.11.6](../spec/14-standard-library/11-http/06-websockets.md) (deadlines, a message in pieces, compressed messages); `stdlib/http/websocket.kav` (new, split from `upgrade.kav`), `upgrade.kav`, `http.kav`

## Context

`std.http`'s WebSockets sent each message as one frame, uncompressed. A quiet socket failed `receive` after `std.net`'s 30 seconds, and `.timeout(d)`, the language's way to say another time, cancels the task that reads and loses the half of a message it had. RFC 7692 (`permessage-deflate`) is what browsers offer for compression. By default it keeps a 32 KB window for each direction of each socket between messages, about 64 KB a socket and more in the compressor: 10,000 quiet sockets would hold gigabytes.

## Decision

1. **`compress: Bool = false`** on `http.websocket` and `http.websocket_connect`. Both ends agree to keep nothing between messages (`server_no_context_takeover`, `client_no_context_takeover`), so each message is one `compress.deflate_piece` ([decision 0302](0302-compressing-piece-by-piece.md)) and no state is kept.
2. **The message limit holds for the decompressed message**: decompressing stops there, and the socket closes with 1009.
3. **`wait:` on `receive` and each send**, 30 seconds by default. `receive` counts silence, not the whole message, and keeps what came, so it can be called again. A send that runs out of time, or whose task is cancelled, closes the connection: half a frame may be out.
4. **`ws.send_pieces(pieces)`** sends a stream as one message, a frame for each piece. Messages take turns, and pings, pongs and the goodbye go between frames.
5. **What breaks RFC 6455 closes the socket** with 1002 or 1007, as it asks: before, an unmasked client's frame, a reserved bit and a stray continuation went through.

## Consequences

- A quiet socket costs nothing more with compression on.
- Small messages that repeat each other, such as a chat's, compress less than with a window kept. Those under 128 bytes aren't compressed at all.
- A server for browsers works with any of them; a client needs a server that agrees to keep no window, which RFC 7692 lets it ask for.

## Alternatives considered

- **Compression on by default**: a cost in time for every message, and a secret beside text an attacker chooses can be guessed from a message's size (as CRIME did with TLS). Node's `ws` and Go's libraries leave it off too.
- **Keeping the window**: better for small messages, but it needs a compressor with a state for each socket, in the runtime.
- **A record of settings (`WsLimits`)**: a type and a page for two durations that differ from call to call.
- **`receive` with a deadline for the whole message**: a large message on a slow line would fail for moving slowly; silence is what tells a dead peer.
- **A pong timer inside the WebSocket**: [decision 0248](0248-http-tests-and-live-connections.md) left it to the program, and `wait` makes it a few lines.
