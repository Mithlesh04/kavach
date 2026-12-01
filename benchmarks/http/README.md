# benchmarks/http

`http.serve` ([spec 14.11](../../docs/spec/14-standard-library/11-http.md)) under load: requests arrive at a fixed rate, whatever the server does, so a stall shows as a slow or failed request instead of a lower rate. Each request is `GET /json` on a kept-open connection, answered with a small JSON body encoded for that request. Go's `net/http` answers the same requests.

| File | What it is |
|---|---|
| [kavach/bare.kav](kavach/bare.kav) | `http.serve` alone, with its default limits: `GET /json` answers `{"message":"Hello, World!"}` |
| [go/main.go](go/main.go) | The same with Go's `net/http` |
| [k6.js](k6.js) | The load, from Rath's benchmarks: k6's constant arrival rate, `RATE` requests a second for `DURATION` |

## Running them

Build the servers, start one, and run k6 against it:

```
cargo build --release -p kavach-cli -p kavach-runtime-native
target/release/kavach build benchmarks/http/kavach/bare.kav -o bare.exe
cd benchmarks/http/go && go build -o ../../../gohttp.exe . && cd ../../..
ADDR=127.0.0.1:18080 ./bare.exe &
k6 run -e TARGET=http://127.0.0.1:18080 -e ROUTE=json -e RATE=5000 -e DURATION=30s --summary-export out.json benchmarks/http/k6.js
```

The server's CPU time comes from the system after the run (on Windows, `(Get-Process bare).TotalProcessorTime`).

## Method

- **Machine:** [the laptop](../README.md#the-machine): Intel Core i7-13700HX, 16 cores (8 fast with two threads each, CPUs 0–15; 8 efficient, CPUs 16–23), 24 threads, 32 GB, Windows 11 on mains power. Loopback only (`127.0.0.1`).
- **Versions:** Kavach at the commits named below, `kavach build` with the LLVM backend and the release runtime; Go 1.22.6 (`go build`); k6 2.2.0.
- **Load:** `k6.js`, 30 seconds a run at 1,000, 5,000 and 10,000 requests a second. k6 opens up to `RATE / 10` connections (500 at 5,000/s, 1,000 at 10,000/s) and keeps them open.
- **Runs:** 3 of each, one server after another in turns, a new server process for each run. Tables give the range over the 3 runs, not one picked run. Free memory and CPU load were noted before each run; the machine had 7–9 GB free and 0–35% load (other sessions' work).
- **Cores, like for like** ([rules](../README.md#rules)):
  - *One core each:* the server pinned to CPU 2 from its start (`start /affinity 0x4`), with `KAVACH_CORES=1` (one worker) and `GOMAXPROCS=1`; k6 on CPUs 4–23.
  - *Eight CPUs each:* the server on CPUs 0–7 (4 fast cores), `KAVACH_CORES=8`, `GOMAXPROCS=8`; k6 on CPUs 8–23.
  - *All 24 each:* nothing pinned or set: Kavach runs a worker per CPU (24) and Go's `GOMAXPROCS` is 24; k6 shares the machine with the server.
- **What is measured:** k6's `http_req_duration` percentiles, in ms; *dropped* is k6's `dropped_iterations` (requests it could not even start in time: k6 itself was short of CPU); *failed* is the share of requests that failed; *CPU* is the server process's total CPU time over the run, in seconds, from Windows.
- **k6's clock on Windows** moves in steps of about 0.5 ms, so a duration under that reads as 0: p50 was 0 in every run, and p95 often is. Compare p99 and above.

## Results

Measured 2026-12-01 on Windows. *Before* is Kavach at commit f35c8cb, *now* at 67d6ddd, after the four changes below. Each cell is the range over 3 runs; times in ms, CPU in seconds over the 30-second run. "<0.5" is below k6's clock step. No run dropped a request (k6 always had CPU to send them). The failures at 10,000/s are all at the start: k6 opens 1,000 connections at once and Windows refuses some of them before either server accepts them (`connectex: No connection could be made`); they happen to Go as often as to Kavach.

### One core each

| Server | Rate /s | p95 | p99 | p99.9 | max | failed | CPU s |
|---|---|---|---|---|---|---|---|
| Go | 1,000 | 0.40–0.50 | 1.29–1.51 | 3.7–5.7 | 7–22 | 0 | 1.9–2.2 |
| Kavach now | 1,000 | 0.51 | 0.70–1.17 | 3.0–4.8 | 6–14 | 0 | 2.9–3.8 |
| Go | 5,000 | <0.5 | 1.15–1.84 | 4.3–8.4 | 8–28 | 0 | 4.6–4.9 |
| Kavach before | 5,000 | 0.70–0.79 | 1.51–1.76 | 8.1–12.7 | 12–17 | 0 | 12.0–13.5 |
| Kavach now | 5,000 | <0.5 | 0.72–1.00 | 4.7–5.2 | 8–13 | 0 | 7.5–7.8 |
| Go | 10,000 | 0.35–0.55 | 1.53–4.00 | 13.7–22.5 | 32–44 | 0.10–0.15% | 8.3–9.1 |
| Kavach before | 10,000 | 5.7–7.9 | 19.1–36.3 | 69–95 | 95–105 | 0.17–0.31% | 25.0–25.5 |
| Kavach now | 10,000 | 0.42–0.50 | 4.20–5.37 | 41.7–57.5 | 53–112 | 0.17–0.31% | 11.9–13.0 |

### Eight CPUs each (4 fast cores)

| Server | Rate /s | p95 | p99 | p99.9 | max | failed | CPU s |
|---|---|---|---|---|---|---|---|
| Go | 1,000 | <0.5 | 0.72–0.90 | 2.2–3.0 | 5–6 | 0 | 3.6–4.4 |
| Kavach now | 1,000 | 0.50–0.51 | 0.66–0.71 | 2.4–3.4 | 6 | 0 | 4.5–4.9 |
| Go | 5,000 | <0.5 | 0.50–0.53 | 2.1–4.0 | 8–14 | 0 | 10.8–12.0 |
| Kavach before | 5,000 | 0.52–0.62 | 1.00–1.01 | 3.0–4.0 | 8–15 | 0 | 33.1–36.0 |
| Kavach now | 5,000 | <0.5 | 0.52–0.64 | 2.2–3.6 | 10–12 | 0 | 12.3–13.5 |
| Go | 10,000 | <0.5 | 0.70–1.16 | 14.1–17.6 | 60–89 | 0.21–0.30% | 19.0–19.8 |
| Kavach before | 10,000 | 0.81–0.83 | 4.30–4.85 | 17.9–29.3 | 143–178 | 0.25–0.31% | 59.7–63.5 |
| Kavach now | 10,000 | <0.5 | 1.00–1.01 | 10.9–52.6 | 109–135 | 0.06–0.26% | 27.6–28.6 |

### All 24 CPUs each (nothing pinned)

| Server | Rate /s | p95 | p99 | p99.9 | max | failed | CPU s |
|---|---|---|---|---|---|---|---|
| Go | 1,000 | <0.5 | 0.51–0.53 | 0.9–1.0 | 3–4 | 0 | 4.0–4.3 |
| Kavach now | 1,000 | <0.5 | 0.53–0.55 | 0.9–1.2 | 4–5 | 0 | 3.1–3.8 |
| Go | 5,000 | <0.5 | 0.52–0.55 | 3.4–6.4 | 8–13 | 0 | 12.0–13.8 |
| Kavach before | 5,000 | <0.5 | 0.70–0.71 | 2.5–2.8 | 10–12 | 0 | 39.5–42.4 |
| Kavach now | 5,000 | <0.5 | 0.50–0.51 | 1.5–2.0 | 6–13 | 0 | 13.9–14.2 |
| Go | 10,000 | <0.5 | 1.09–1.51 | 31.7–35.7 | 71–93 | 0.32–0.36% | 23.6–28.0 |
| Kavach before | 10,000 | 0.83–1.00 | 5.29–5.79 | 25.9–33.4 | 152–260 | 0.14–0.41% | 94.6–105.5 |
| Kavach now | 10,000 | <0.5 | 0.69–0.74 | 14.0–31.4 | 67–211 | 0.13–0.37% | 31.6–33.0 |

**What the numbers say.** On a quiet machine, `http.serve` now matches Go's p99 at 5,000 requests a second on every core count, and beats it on all 24 at 10,000/s. Where it loses: on one core at 10,000/s its p99 is 4–5 ms against Go's 1.5–4, and its p99.9 is 2–3× Go's. It also uses more CPU for the same work: 1.4× Go on one core (40 µs a request against 29), 1.2–1.5× on more. The busier the server's core, the more that shows in the tail: requests that come together wait for the ones before them.

The 11–26 ms p99 at 5,000/s first reported ([to-do](../../docs/vision/todo.md), step 2) was measured while other builds ran on the same machine. On a quiet machine the same commit gave 0.64–0.70 ms (all cores, k6 unpinned, 2026-12-01); the busy machine's numbers came from the CPU the server and k6 had to share, made worse by Kavach's own CPU use, which the changes below cut by two-thirds.

### Completion-based reads and writes on Windows (2026-12-02)

Kavach now reads and writes sockets on Windows the way Go does: an overlapped call into a buffer of the runtime's, finished when its completion comes off the port, in place of `mio`'s readiness ([decision 0159](../../docs/decisions/0159-iocp-reads-and-writes-on-windows.md)). Measured 2026-12-02 on a quiet machine (5.7–5.9 GB free, 8–19% CPU load before each run), with the same method, at 5,000 and 10,000 requests a second. *Before* is the binary measured above as *now* (67d6ddd). *Now* is built from 3d4427ec3, the completion-based code; fcf1d3c8e, landed after it, changes only threads that wait without tasks, which `http.serve` doesn't use. No run dropped a request. The failures at 10,000/s are again connections Windows refused at the start, as often for Go.

#### One core each

| Server | Rate /s | p95 | p99 | p99.9 | max | failed | CPU s |
|---|---|---|---|---|---|---|---|
| Go | 5,000 | <0.5 | 1.30–1.59 | 5.7–6.4 | 9–16 | 0 | 4.9–5.4 |
| Kavach before | 5,000 | <0.5 | 0.63–0.99 | 3.4–4.5 | 8–11 | 0 | 6.8–8.0 |
| Kavach now | 5,000 | <0.5 | 0.55–1.00 | 4.2–7.1 | 8–15 | 0 | 6.8–7.2 |
| Go | 10,000 | <0.5–0.52 | 2.07–2.67 | 15.5–29.6 | 38–102 | 0.13–0.34% | 7.7–8.5 |
| Kavach before | 10,000 | <0.5–0.50 | 4.57–5.45 | 41.7–43.5 | 46–88 | 0.14–0.31% | 12.1–13.0 |
| Kavach now | 10,000 | <0.5–0.51 | 4.04–4.62 | 27.7–40.5 | 34–121 | 0.12–0.48% | 11.6–11.8 |

#### Eight CPUs each (4 fast cores)

| Server | Rate /s | p95 | p99 | p99.9 | max | failed | CPU s |
|---|---|---|---|---|---|---|---|
| Go | 5,000 | <0.5 | 0.51–0.52 | 2.0–7.0 | 13–15 | 0 | 10.7–11.1 |
| Kavach before | 5,000 | <0.5 | 0.53–0.59 | 1.6–2.3 | 11–15 | 0 | 13.4–13.7 |
| Kavach now | 5,000 | <0.5 | 0.54–0.60 | 2.5–6.0 | 8–15 | 0 | 11.4–12.7 |
| Go | 10,000 | <0.5 | 0.75–0.80 | 11.6–58.7 | 35–80 | 0.10–0.39% | 19.4–19.9 |
| Kavach before | 10,000 | <0.5 | 0.88–1.00 | 6.1–29.6 | 66–91 | 0.13–0.23% | 28.8–30.2 |
| Kavach now | 10,000 | <0.5 | 0.81–1.00 | 9.8–18.0 | 41–55 | 0.12–0.17% | 27.6–28.0 |

#### All 24 CPUs each (nothing pinned)

| Server | Rate /s | p95 | p99 | p99.9 | max | failed | CPU s |
|---|---|---|---|---|---|---|---|
| Go | 5,000 | <0.5 | 0.51–0.52 | 3.5–6.9 | 8–12 | 0 | 13.6–14.1 |
| Kavach before | 5,000 | <0.5 | 0.51 | 1.6–2.9 | 8–14 | 0 | 13.0–14.3 |
| Kavach now | 5,000 | <0.5 | <0.5 | 1.5–2.2 | 6–11 | 0 | 11.4–12.2 |
| Go | 10,000 | <0.5 | 0.83–1.34 | 24.5–37.6 | 49–76 | 0.21–0.32% | 27.6–28.7 |
| Kavach before | 10,000 | <0.5 | 0.56–0.67 | 4.1–22.7 | 46–105 | 0.12–0.22% | 31.3–33.2 |
| Kavach now | 10,000 | <0.5 | 0.68–0.78 | 10.6–28.4 | 34–44 | 0.11–0.19% | 26.6–29.9 |

**What the numbers say.** Completions took a little CPU off, but not the gap to Go. One core at 10,000/s: 11.6–11.8 s against 12.1–13.0, about 39 µs a request against 40–43, and Go's 26–28. On eight CPUs, 4–15% less; on all 24, 10–15% less. The one-core p99 at 10,000/s moved from 4.6–5.5 to 4.0–4.6 ms, against Go's 2.1–2.7; the other tails are level within the spread of the runs. So the system calls of each wait were not most of the gap: what is left is in the runtime and the server's own work per request.

### What made the tail, and what changed

Each change was measured on its own, against the build before it ([commits](#commits)):

1. **Coroutine stacks** (`runtime/native/src/rt_coroutines/stacks.rs`). Every task made a new 512 MB stack reservation and gave it back when it ended; `http.serve` spawned two tasks a request. On Windows, freeing mapped memory stops every core running the program to flush its address cache, and a new stack faults its pages in again. Ended tasks' stacks are now kept for the next ones (up to 16 a worker, and only those that stayed within 256 KB). All 24 CPUs, 10,000/s: p99 3.2–4.0 → 0.6–0.7 ms, CPU 90–101 → 59–62 s. On one core, where no other core needs stopping, the tail barely moved (CPU 26 → 17 s).
2. **Looks that found nothing** (`runtime/net/src/net/poller.rs`). A worker with nothing to run looks at its sockets for up to 100 µs before it sleeps. On Windows, every read that would block makes the socket report that it is writable; that woke no task but ended the look and counted as a find, so the look never gave up. Only an event a task waits for now ends a look. All 24 CPUs: CPU 56–61 → 33–36 s at 10,000/s, 28–29 → 15–16 s at 5,000/s, latency the same. Back-to-back round trips on one connection got slightly slower (20,000 trips 347–354 → 365–387 ms); 100 connections at once are level.
3. **The watch** (`stdlib/http/server.kav`). While a handler runs, a second task reads the connection, so a client that leaves cancels the handler (spec 14.11). A handler that answers in its first turn, without waiting, can't be cancelled by it (tasks take turns, spec 9.7), so the watch now starts only when the handler waits. One core, 10,000/s: p99 45–50 → 6.6–12 ms, CPU 17–19 → 13 s.
4. **One parse** (`stdlib/http/server.kav`). A request without a body was parsed for its head, then whole again. One core, 10,000/s: p99 6.1 → 4.2–5.4 ms, CPU 12.8–14.1 → 11.9–13 s.

Looked at and not the cause: Nagle's delay (`TCP_NODELAY` is set on every connection), the response (one write, head and body together), keep-alive (k6's connections were never closed or opened again during a run: its connect time was 0 at p99), reference counting (no pauses; the measured pieces of a request in Kavach code take about 8 µs: parsing 4, the handler 1, the task and its wait 1, the head 0.5) and the accept loop (only busy in the first second).

### What is left

- **CPU per request.** About 39 µs on one core against Go's 26–28 (2026-12-02). Completion-based reads and writes, as Go does them, cut a read that waits from four system calls to two, but saved only 1–4 µs a request ([above](#completion-based-reads-and-writes-on-windows-2026-12-02)). The rest needs a profile of the runtime's path per request: the scheduler's turn and wait, the task per request, and the server's parsing and encoding.
- **The one-core tail at 10,000/s**: 4.0–4.6 ms against 2.1–2.7, which follows from the CPU above.
- **A busy machine.** Each connection stays on the worker that first ran it; when the system takes that worker's core for another program, its connections wait, while Go moves goroutines to any free thread. Not measured here, as the other team's work has priority on this machine.
- **Linux** was not measured (no WSL on this machine for now). Change 2 applies there too: on Linux a socket also reports writable after the peer acknowledges data.

### Commits

| Commit | Change |
|---|---|
| 72218d6 | Reuse coroutine stacks of ended tasks |
| 5c1878c | End a socket look only on events a task waits for |
| e34635a | Skip the watch for handlers that answer at once |
| 67d6ddd | Parse a request without a body once |
| 3d4427ec3 | Read and write sockets through IOCP completions on Windows (decision 0159) |
