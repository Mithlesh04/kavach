# 0302. Compressing piece by piece

- **Status:** Proposed
- **Date:** 2026-12-16
- **Changes:** spec [14.21](../spec/14-standard-library/21-compress.md) (`deflate_piece`, `crc32`), [14.11.8](../spec/14-standard-library/11-http/08-serving.md) (streamed bodies); `runtime/core/src/compress.rs`, `stdlib/http/compressing.kav`, `http.kav` (`Response.ending`)

## Context

`http.compressed` ([decision 0246](0246-http-serving-helpers.md)) compressed only a body held whole: a file or a stream went out as it was. `std.compress` takes and gives whole `Bytes`. A streamed body has to be compressed as it comes, and each piece has to reach the client when it is sent, not when the compressor has gathered enough. WebSocket messages (RFC 7692) need the same kind of piece.

## Decision

1. **`compress.deflate_piece(data, level)`** gives a piece of a deflate stream that stands alone: it refers to nothing before it, and ends on a byte (zlib's sync flush). Pieces join into one stream. **`compress.crc32(data, before)`** gives the checksum gzip, zip and PNG end with. Both are plain functions with no state, in the runtime beside `encode_bytes`.
2. **`http.compressed` sends a streamed body in gzip**: a head, a piece for each piece, and an end, written in Kavach over those two. Every client takes gzip.
3. **A `Response` has `ending`**, what is sent after its stream's last item: a stream's `map` (2.22) changes items, but can't add one.

## Consequences

- A stream costs the memory of one piece, and no piece waits for the next.
- Pieces don't share what they have in common: a file in 64 KB pieces comes out a few percent larger than as one gzip stream, and a stream of very small pieces compresses little.
- `deflate_piece` and `crc32` serve zip and PNG writers too.

## Alternatives considered

- **A compressor that keeps its state** (`compress.encoder(format)`, then `write`, `flush` and `finish`), in all formats: it compresses small pieces better, but it is a new kind of value in the checker, both engines and every backend, with a lifetime of its own. It can come when a program needs it.
- **gzip members one after another**, which `encode` can make today: the format allows it, but browsers and many libraries read the first one and stop.
- **zstd frames one after another**: allowed too, but fewer clients take zstd, and some of them read one frame.
- **Compressing only bodies held whole**, as before: the largest answers, files and exports, are those that gain most.
