# 0159. Completion-based socket I/O on Windows, in our own code

- **Status:** Accepted (a maintainer's choice, 2026-12-01)
- **Date:** 2026-12-01

## Context

A task waits for a socket the readiness way ([decision 0046](0046-io-event-loop-through-mio.md)): it tries the operation, the system says it would block, the task waits for the socket to be ready, then it tries again. On Linux and macOS (epoll, kqueue) that costs little.

Windows has no readiness queue. `mio` builds one on top of the I/O completion port, through an undocumented driver call (`IOCTL_AFD_POLL`) that it issues again after every event. So one read that waits makes four system calls: the read that would block, the poll `mio` issues again, the wait on the port, and the read again.

On one core, `http.serve` spends about 40 µs of CPU a request against Go's 29 ([benchmarks/http](../../benchmarks/http/README.md#what-is-left)), and most of it is outside Kavach code. Go, like most fast servers on Windows, uses the completion port the way it is meant to be used: it asks for the read, and the data is already in the buffer when the completion arrives.

A maintainer chose (2026-12-01): our own completion-port code in `runtime/net`, through `windows-sys`, with `unsafe` allowed there.

## Decision

**On Windows, every socket a task waits on uses overlapped I/O on a completion port of our own. Linux and macOS keep epoll and kqueue through `mio`, unchanged.**

1. **One completion port per worker** replaces `mio`'s poll on Windows completely. `mio` is no longer built on Windows. A worker can wait on only one port, and `mio` doesn't let other code read from its port or post to it, so the two can't share one.
2. **Everything goes through the port:** TCP reads (`WSARecv`) and writes (`WSASend`), accepts (`AcceptEx`), UDP datagrams (`WSARecvFrom`, `WSASendTo`), and the wake-up from another thread (`PostQueuedCompletionStatus`). TLS reads and writes through the same TCP calls, so TLS, a TLS listener's handshakes and `start_tls` use it too.
3. **The caller's side doesn't change.** Each completion counts as a read or a write event on its socket, under the socket's number. A task notes the count before it tries, and waits only if no event came since (decision 0046, point 1). The interpreter and native code wait exactly as before.
4. **The runtime owns every buffer the system writes to or reads from.** An operation in flight is a heap block holding the `OVERLAPPED`, the buffer and the result, with a reference count. The system holds one reference from the call until its completion is taken off the port, or until the call fails at once. So a buffer is never freed while the system may still use it, whatever happens to the socket or the task.
5. **At most one read and one write in flight per socket.** A try that can't finish returns "wait" only while an operation is in flight, so its completion always wakes the task.
6. **Reads.** A try gives the bytes already received; otherwise it asks for more. Each socket's read buffer starts at 8 KiB and doubles, up to 64 KiB, while reads fill it.
7. **Writes.** A try copies up to 64 KiB of the data into the socket's write buffer and sends it. The bytes count as sent only when the send completes. A completed send counts for the next write only if that write's data starts with the same bytes. Otherwise the send belonged to a write that was given up (its task was cancelled, or it timed out), and those bytes went out, as a given-up write's do with readiness.
8. **Finishing at once.** When the socket belongs to the system's own provider (`XP1_IFS_HANDLES`), it is set to skip the port when a call succeeds at once (`FILE_SKIP_COMPLETION_PORT_ON_SUCCESS`). A read whose data is there already then costs one call, and a write with room costs one call. With another provider, each call waits for its completion on the port. A socket on the port is put in blocking mode, as Go's are: an overlapped call on it is in flight or done, never "would block".
9. **Cancelling.** A task that is cancelled, or times out, while its read is in flight leaves the read in flight. The bytes it brings stay in the buffer for the next read on that connection, as unread bytes stay in the system's buffer with readiness. Nothing is lost, and nothing waits for a cancel. When the socket is closed or dropped, `CancelIoEx` cancels its read, and the read's buffer is freed only when the cancel's completion comes off the port (point 4). A send in flight is not cancelled: the socket is closed when that send completes, so a closed connection still sends everything written to it, as `closesocket` does with the system's own buffer.
10. **Sockets and workers.** A socket joins the port of the worker that first reads or writes on it, not of the one that made it, so an accepted connection lives on its handler's worker. Windows has no documented way to move a socket to another port. A socket used later from another worker stays on its first port: its completions are taken there and wake the task across threads, as an event from another thread does today.
11. **`unsafe`** is allowed in `runtime/net/src/net/iocp/` only, and only for: making and waiting on the completion port (`CreateIoCompletionPort`, `GetQueuedCompletionStatusEx`, `PostQueuedCompletionStatus`), the socket's completion mode (`SetFileCompletionNotificationModes`), the overlapped calls (`WSARecv`, `WSASend`, `WSARecvFrom`, `WSASendTo`, `AcceptEx`) and the error each leaves (`WSAGetLastError`), `CancelIoEx`, `WSAGetOverlappedResult`, the two socket options `SO_PROTOCOL_INFOW` and `SO_UPDATE_ACCEPT_CONTEXT`, and taking back the reference the system held: from a completion's `OVERLAPPED` pointer, or at once when no completion will come. The `OVERLAPPED` itself is a block of atomic cells, so the operation needs no `unsafe impl Send` or `Sync`. Each use has a `SAFETY:` comment. AGENTS.md section 8 lists the exception.

## Consequences

- A read that waits costs two system calls instead of four, and a read whose data is there costs one. The measured gains are in [benchmarks/http](../../benchmarks/http/README.md) and [benchmarks/net](../../benchmarks/net/README.md).
- Windows and the other systems now wait in two different ways under one interface (`runtime/net/src/net/poller.rs`). The conformance tests run on both.
- Each open connection keeps a read buffer of 8–64 KiB while it waits, and its write buffer, until it is closed.
- A connection whose first read was on one worker, and whose later reads are on another, wakes its task across threads (point 10). The TLS listener's connections are the common case: their handshakes run on the accepting worker.
- `runtime/net` has `unsafe` code, bounded to one folder and listed in AGENTS.md.

## Alternatives considered

- **Keep `mio` for accepting and UDP, and our port for reads and writes.** A worker can wait on only one port. Bridging `mio`'s events to our port needs a thread of its own, one more switch between threads for each accept. Rejected: `AcceptEx` and `WSARecvFrom` are short, and one way of waiting is simpler.
- **Post our completions to `mio`'s port.** `mio` keeps its port private, and reads every packet on it as one of its own. Rejected.
- **Cancel the read with `CancelIoEx` whenever a task is cancelled.** Correct, as the read's completion still says how many bytes arrived. But it costs a call and a completion each time, and `http.serve` cancels its watch task after most requests; the next read would then ask again. Leaving the read in flight gives the same bytes to the same next read, for nothing. Rejected; `CancelIoEx` is kept for closing.
- **Credit a send when it is made, not when it completes.** A write would finish sooner when the system's buffer is full. But a program that writes and then ends would lose the bytes still in flight, which readiness never does. Rejected.
- **A zero-byte read as a readiness signal, then a read into a shared buffer** (as some libraries do to save memory per connection). Three calls a wait instead of two. Rejected for speed; the per-connection buffer starts small instead (point 6).
- **Move a socket to another port with `NtSetInformationFile(FileReplaceCompletionInformation)`.** A driver-level call, and its behaviour with operations in flight is not documented. Rejected for now (point 10).
