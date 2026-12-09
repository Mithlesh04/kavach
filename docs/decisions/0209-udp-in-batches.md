# 0209. UDP in batches

- **Status:** Proposed (the API and sending on Linux built 2026-12-09; receiving in one call waits for a maintainer's word on `quinn-udp`)
- **Date:** 2026-12-09
- **Changes, once accepted:** spec [14.10](../spec/14-standard-library/10-net.md#datagrams-in-batches) (`sock.send_all`, `sock.receive_some`); `runtime/net/src/net/udp_batch.rs`; `runtime/net/Cargo.toml` (`quinn-udp`, if chosen)

## Context

A game server or a relay sends and receives thousands of small datagrams a second. `sock.send` and `sock.receive` (spec 14.10) take one system call each, and each call costs more than the datagram it carries. Linux can carry many datagrams in one call: `sendmmsg` sends a list, each to its own address; `recvmmsg` receives a list; GSO and GRO join datagrams of one size to one address into one buffer. Windows has USO and URO for the same joining, through `WSASendMsg` and `WSARecvMsg`.

Calling them needs `unsafe`, which `runtime/net` allows only in its Windows IOCP folder (AGENTS.md section 8). The to-do's item named `quinn-udp`, the crate QUIC implementations use for this, which wraps the calls safely.

## Decision

- **The API** (spec 14.10): `sock.send_all(datagrams: [Datagram])` sends each datagram to the address in its `from`; `sock.receive_some() -> [Datagram]` waits for at least one, then gives every one already waiting, up to 64. A batch carries the same datagrams as single calls; only the number of system calls changes.
- **Sending on Linux:** `sendmmsg`, up to 64 datagrams a call, through `rustix::net::sendmmsg`, the safe call of the `rustix` already in `runtime/net` for Linux ([decision 0188](0188-peer-credentials-through-rustix.md)). No new dependency, no `unsafe`.
- **Receiving, and other systems, for now:** one call a datagram, as `receive` does, but one wait for the whole batch.
- **Proposed next, for a maintainer:** `recvmmsg` with GRO on Linux and macOS's batch calls through `quinn-udp` (a new dependency: it adds `quinn-udp` and its small tree, as `rustix` has no `recvmmsg`). On Windows, the sockets stay on the completion port (decision 0159), so `quinn-udp`, which uses non-blocking calls, doesn't fit there: USO and URO would be an overlapped `WSASendMsg` and `WSARecvMsg` in `runtime/net/src/net/iocp/udp.rs`, under decision 0159's `unsafe`.

## Consequences

- A server sending to many clients makes one system call for up to 64 datagrams on Linux.
- Receiving still takes one call a datagram until `recvmmsg` lands; the program's code doesn't change when it does.
- GSO, which joins datagrams of one size to one address, isn't used: `sendmmsg` already sends to many addresses at once, which is what a game server does.

## Alternatives considered

- **`quinn-udp` for sending too:** its send takes one destination a call (with GSO), so a server answering many clients would make one call per client; `sendmmsg` makes one for all.
- **`unsafe` calls through `libc` in `runtime/net`:** no dependency, but a new place for `unsafe`, with its own record and review.
- **A `Datagram` with a `to` field, or a new type for sending:** clearer names, but a datagram received could no longer be sent back as it is, and one more type to learn (for a maintainer's review).
