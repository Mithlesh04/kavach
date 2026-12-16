# 0246. Helpers a handler calls, not a server that decides

- **Status:** Proposed
- **Date:** 2026-12-10
- **Changes:** spec [14.11.8](../spec/14-standard-library/11-http/08-serving.md); `stdlib/http/` (`caching.kav`, `compressing.kav`, `cookies.kav`, `cors.kav`, `files.kav`)

## Context

`http.serve` (spec 14.11) answers HTTP/1.1, HTTP/2 and HTTP/3, holds clients to limits and sends files. What a site needs on top of that was missing: compressed answers, cookies, `304` for what a browser holds already, ranges for video and resumed downloads, a folder of files served safely, and CORS (a study of std.http's gaps against Go, Express, axum and nginx, 2026-12-10). Routing, middleware, sessions and rate limits belong to a web framework (Rath), not to the standard library.

Each of these has a part that needs care (a "zip bomb" upload, a path that climbs out of the folder, a `*` origin with credentials) and a part that is policy (which paths, which origins, how long to cache).

## Decision

1. **Functions of a request and a response, called by the handler.** `http.compressed(r, response)`, `http.not_modified(r, response)`, `http.with_cors(r, cors, response)` and the others take what the handler has and give what it sends. `http.serve` itself changes nothing: no answer is compressed, cached or given CORS headers unless the handler asks. A framework wraps them as middleware; a small program calls them directly.
2. **Safe defaults where it matters.** A cookie is `Secure`, `HttpOnly` and `SameSite=Lax` unless it says otherwise; a decoded request body stops at `most` bytes (10 MB); `from_dir` sends nothing outside its folder, no hidden file, and follows no link inside it; `*` with CORS never allows credentials. Changed 2026-12-16 (a maintainer): a `Cors` with `credentials` and `*` or `"null"` is refused when it is made, as is an origin no browser sends, so `credentials` is never dropped without a word.
3. **Reuse.** Compression is `std.compress` (14.21), dates are `std.time`'s patterns (14.4), ranges are mapped from the file with `fs.map` (14.3), and files are sent by `http.file`. Nothing is added to the runtime or the compiler.
4. **The smallest set.** One range at a time (several in one answer are left for later), no precompressed files, no signed cookies, no `412`: each is an open question in 14.11.8.

## Consequences

- A program gets each behaviour by one call, and sees in its handler what is done to its answers; nothing happens behind its back.
- A handler must remember to call them. A framework does it once for every route.
- Compressing a body costs time on each answer; a cache in front, or a framework that keeps the compressed bytes, saves it.

## Alternatives considered

- **Compression and `304` inside `http.serve`, on by default** (as Caddy does). Every program would pay for it and would need a switch to turn it off for answers it streams or compresses itself, and the server would have to guess which answers may be cached. Rejected: a default that changes every answer is a crucial design choice, and helpers give the same result with no switch.
- **A middleware type in std.http** (`fn(Handler) -> Handler`). That is the framework's design to make, with its routing; the standard library would fix it too early. Rejected.
- **Leaving all of it to Rath.** The parts that need care (bounds on decoding, the path guard, cookie syntax, CORS's credential rule) would be written again by each framework. Rejected: the standard library keeps what every user needs and must get right.
