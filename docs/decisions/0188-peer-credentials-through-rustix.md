# 0188. A Unix socket's peer user through `rustix`

- **Status:** Accepted (a maintainer chose 2026-12-08: `rustix`, at the version already in the tree)
- **Date:** 2026-12-08
- **Changes, once accepted:** `runtime/net/Cargo.toml` (a Linux-only dependency); spec [14.10](../spec/14-standard-library/10-net.md#unix-sockets) (`conn.peer_user()`)

## Context

PostgreSQL's `peer` sign-in trusts the system's word on who is on the other side of a Unix socket: the user id the kernel recorded when the connection was made (`SO_PEERCRED` on Linux). The pg package asked `std.net` for it (to-do, "What the pg, sql and sqlite packages ask of Kavach").

Reading it is one `getsockopt` call. Rust's standard library has it as `UnixStream::peer_cred`, but that is unstable. `socket2` and `mio`, which `runtime/net` uses already, don't offer it. Calling `getsockopt` through `libc` needs `unsafe`, which `runtime/net` allows only in its Windows IOCP folder (AGENTS.md section 8).

## Decision

- `runtime/net` depends on `rustix` 1.x with the `net` feature, on Linux only, and reads the peer's credentials with its safe `rustix::net::sockopt::socket_peercred`.
- The version is the one `Cargo.lock` already has: other crates in the tree use `rustix`, so the lock file gains no new crate.
- `conn.peer_user()` gives the user id on Linux, and `none` on other systems and on TCP connections.

## Consequences

- No new `unsafe` code, and nothing new to download or audit.
- macOS (`getpeereid`) and Windows have no peer user yet: `none` there.
- `rustix` also has `sendmsg` with `SCM_RIGHTS`, so passing descriptors over a Unix socket (the UI framework's ask 18) could use it later without another dependency.

## Alternatives considered

- **One `unsafe` `getsockopt` through `libc`:** no dependency, but a new place for `unsafe`, with its own decision and review, for one call.
- **No peer user for now:** Unix sockets alone would work, but PostgreSQL's `peer` sign-in, the reason for the ask, would not.
