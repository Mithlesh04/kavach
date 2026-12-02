# 0167. Socket options: no delay by default, methods and a listen argument

- **Status:** Accepted
- **Date:** 2026-12-02

## Context

Rath, a web framework written in Kavach, asked for socket options in `std.net` (to-do, "What Rath needs", item 11): `TCP_NODELAY`, `SO_REUSEPORT`, UDP multicast join and leave, and some low-latency ones (`TCP_QUICKACK`, busy polling, hardware timestamps). `std.net` had none of them. The runtime already turned `TCP_NODELAY` on for plain connections, but the spec didn't say so, a TLS client connection didn't get it, and a program couldn't turn it off.

A maintainer chose from these options (2026-12-02):

- **`TCP_NODELAY`:** on by default for every TCP connection; off by default; or on only for connections a server accepts.
- **API shape:** methods on the socket plus arguments to `net.listen`, with no new types; or one `SocketOptions` record passed when a socket is made.

## Decision

- **`TCP_NODELAY` is on for every TCP connection**, made or accepted, plain or TLS, as Go does. `conn.set_no_delay(false)` turns it off and `true` back on. It can't fail: on a QUIC or closed connection it does nothing, and a dropped connection fails at its next read or write.
- **Methods plus a listen argument:** `conn.set_no_delay(on)`, `net.listen(address, reuse_port: true)`, `sock.join_multicast(group)` and `sock.leave_multicast(group)` (spec 14.10, "Socket options").
- **`reuse_port`** sets `SO_REUSEPORT` through `socket2` (already used for the listen queue, decision 0079; its `all` feature adds the option, no new crate). On Windows it fails with `NetError.Failed`: Windows has no `SO_REUSEPORT`, and its `SO_REUSEADDR` lets a second listener take the port while one listener gets every connection. Failing says so at once; ignoring it would make the second `listen` fail with "address in use", and using `SO_REUSEADDR` would give a server that seems to run on every core and uses one.
- **Multicast** joins on the system's default interface (`0.0.0.0` for IPv4, interface 0 for IPv6). A text that isn't a multicast address fails before the system is asked.

## Consequences

- Requests and answers go out when written; no program waits 40 ms for Nagle's algorithm and a delayed ACK.
- A server can give each core its own listener on Linux.
- Not built yet, left in the to-do: busy polling (`SO_BUSY_POLL`, `SO_PREFER_BUSY_POLL`), `TCP_QUICKACK` and hardware timestamps (`SO_TIMESTAMPING`). `reuse_port` is on `net.listen` only, not `net.listen_tls`; choosing a multicast interface other than the default isn't possible.

## Alternatives considered

- **`TCP_NODELAY` off by default:** the system's default, but every request-and-answer protocol (HTTP, gRPC, PostgreSQL) then waits on Nagle's algorithm unless each program remembers to turn it off.
- **On only for accepted connections:** clients would wait the same way, and HTTP clients are part of Kavach too.
- **One `SocketOptions` record:** one place for every option, but a new type for three settings, and options that change while a connection lives (`set_no_delay`) still need a method.
