# 0244. What the HTTP client does by default

- **Status:** Proposed
- **Date:** 2026-12-10
- **Changes:** spec [14.11.11](../spec/14-standard-library/11-http/11-around-a-request.md) (new), [14.11](../spec/14-standard-library/11-http/README.md) (redirects, `FetchLimits`); `stdlib/http/policy.kav`, `stdlib/http/sending.kav` (new), `client.kav`, `remembering.kav`, `http.kav`

## Context

`std.http`'s client sent one request on one connection and gave back whatever came: no redirects, no time limits of its own beyond the network's 30-second waits, compressed bodies as bytes, no proxies, no retries, and a `Client` that opened a connection per request. Every mature client (`fetch`, Go's `net/http`, `reqwest`, `httpx`, `requests`) does these things, and programs that call web APIs need them. The choices below are the ones a program meets without asking.

## Decision

1. **Redirects are followed by default**, up to `FetchLimits.max_redirects` (10); `0` turns it off. Past the limit: `TooLarge(field: "max_redirects", limit:)`, as other `FetchLimits` fields fail, so `HttpError` gets no new variant. `303`, and `POST` after `301`/`302`, become `GET`; `307`/`308` keep method and body. `authorization`, `proxy-authorization` and `cookie` are dropped when the origin changes.
2. **Timeouts are `FetchLimits` fields**, as the server's are `ServeLimits` fields: `connect_timeout` 10 s, `read_timeout` 30 s (the network's own wait), `total_timeout` none. A timeout is `Network(TimedOut)`.
3. **Bodies are decoded by default**: the client asks for `gzip, br, zstd` when the caller didn't name `accept-encoding`, and decodes with `std.compress`, held to `max_body_bytes`. Naming `accept-encoding` turns it off; there is no separate switch.
4. **Retries are a function of their own**, `http.retrying(method, call, retry:)`, not an argument of `http.request`: waiting needs `Clock` (8.1), and giving `http.request` `Clock` would change every caller's capabilities. Idempotent methods only unless `any_method`.
5. **Proxies are given, never found**: `proxy: Proxy?` on `http.request` and `http.new_client`; `http.proxy_from_env()` (needs `Env`) reads `http_proxy`, `https_proxy` and `no_proxy` when the program asks. `https://` goes through `CONNECT`.
6. **A `Client` keeps its HTTP/1.1 connections** (at most 8 idle an origin, 30 s), reused only by idempotent requests, which are sent again on a new connection when the kept one turns out closed. `http.request` keeps nothing.

## Consequences

- A program that wanted a `3xx` back writes `max_redirects: 0`. Existing tests that read a redirect's status say so.
- Requests carry `accept-encoding` unless told otherwise.
- HTTP/2 and HTTP/3 answers keep the network's 30-second waits; SOCKS5, HTTPS proxies and keeping HTTP/2 connections are open questions in 14.11.11.

## Alternatives considered

- **No redirects by default** (as before, and as `curl` without `-L`): safer for a server-side client that must not wander, but every browser-like client follows, and `max_redirects: 0` keeps that choice one field away.
- **A `TooManyRedirects` or `TimedOut` variant of `HttpError`**: clearer to match, but a new variant breaks every exhaustive `match`, and the existing `TooLarge` and `Network(TimedOut)` already name what to change.
- **`retry:` on `http.request`**: one call instead of two, but needs `Clock` on every HTTP call.
- **Reading proxy variables in every call**, as Go and `requests` do: hidden input that changes where data goes, and a capability (`Env`) every caller would need.
- **A pool shared by the whole program**: no state to pass, but hidden state is what `Client` was made to avoid (14.11).
