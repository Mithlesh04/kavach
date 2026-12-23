# 8.6 Audit log

The runtime records every capability call an agent makes. Nothing in the code needs to remember to log it.

```
2026-11-02T10:14:07Z RefundBot request#8812 Payments.refund(order_id: 1042, amount: 7499.00)
  verdict: approved by maria for finance (amount > 5_000)
  result: ok Receipt(id: "re_3Kx…")
```

**`request#8812` is the event's number:** the one in the request a person answers, `RefundBot-8812-1` (8.3), so the entry of an approved call is found by its request. An agent with a journal (8.5) keeps the number across restarts and goes on counting after its last event. One without a journal numbers its events from 1 in each run. Each control of the agent (8.11), such as a pause, is a line too: `control: paused by anna (audit)`.

An `ask` is a call too (`Ai.ask`), and its lines say which model answered and how many tokens it took, so what each agent costs can be read from its log ([decision 0056](../../decisions/0056-the-model-is-chosen-in-code.md)):

```
2026-11-04T22:40:12Z Reviewer request#3 ask("Review this clause: …")
  verdict: allowed
  model: claude-opus-5-5, tokens: 412 in, 96 out
  result: ok Verdict(risky: true, reason: "…")
```

An `ask` with a list of models (8.4, *Fallbacks*) has a `model:` line for each model it moved on from, saying the error that moved it on, then the line of the model that answered, or that was tried last:

```
2026-11-04T22:40:12Z Reviewer request#4 ask("Review this clause: …")
  verdict: allowed
  model: claude-opus-5-5, moved on: RateLimited
  model: claude-haiku-5-5, tokens: 412 in, 96 out
  result: ok Verdict(risky: false, reason: "…")
```

Each `ask` that reached a model has a `cost:` line after its `model:` lines, with the cost of every try and how far to trust it (8.4, *Usage and cost*), or why it isn't known:

```
  model: claude-opus-5-5, tokens: 412 in, 96 out
  cost: about $0.003568 (estimate: prices as of 2026-11-22; the provider's bill is exact)
```

```
  model: gpt-5.5, tokens: 412 in, 96 out
  cost: not known (no price for gpt-5.5)
```

A count of a prompt's tokens (`ai.count`, 8.4) is a call too (`Ai.count`). Its `model:` line names the model counted for, and its result is the count, so a count made offline says so; it takes no tokens and has no `cost:` line:

```
2026-11-04T22:40:11Z Reviewer request#3 ai.count("Review this clause: …")
  verdict: allowed
  model: claude-opus-5-5
  result: ok 412 tokens (counted by the provider)
```

Under `kavach run --dry-run` (8.5), the log isn't written: its entries are printed to the error output. No model is asked, and the line says which one a real run would use: `model: claude-opus-5-5 (dry run: no tokens)`. So each call's model can be checked before a run that costs.

With `Audit(format: AuditFormat.JsonLines)` in the agent's settings, each entry is one JSON object on a line of its own instead, for log shippers (Vector, Fluent Bit, the OpenTelemetry Collector's file receiver): `time`, `agent`, `request`, `call`, `shown`, `verdict`, then `model`, `input_tokens`, `output_tokens` and `cost` for an `ask`, and `result`. `cost` is `{"dollars": "0.003568", "note": "estimate: …"}`, the dollars as text so no digit is lost, or `{"unknown": "no price for gpt-5.5"}`. An `ask` that moved on from a model has `moved_on` before `model`, a list with one `{"model": …, "error": …}` for each.

```
{"time":"2026-11-04T22:40:12Z","agent":"Reviewer","request":3,"call":"Ai.ask","shown":"ask(\"Review this clause: …\")","verdict":"allowed","model":"claude-opus-5-5","input_tokens":412,"output_tokens":96,"result":"ok Verdict(risky: true, reason: \"…\")"}
```

With `otlp: true` as well, and a collector in `[log.otlp]` (14.12), each entry also goes to that collector as an OpenTelemetry log record named `AgentAudit`, its body the call with its arguments as the text line shows it (secret ones as `<secret>`), with the JSON line's fields as attributes (`agent`, `request`, `call`, `verdict`, `moved_on`, `model`, `input_tokens`, `output_tokens`, `cost`, `result`; `cost` as the line's text after `cost: `; `moved_on` as text, `claude-opus-5-5: RateLimited`, joined by `; `) and `WARN` for a refused call, `INFO` otherwise. It is sent in batches by the thread that sends `std.log` events, so a slow collector never holds up an agent, and the file stays the record that counts. `otlp: true` without a `[log.otlp]` section is an error.

**Each record carries the hash of the one before** ([decision 0186](../../decisions/0186-audit-records-in-a-hash-chain.md)), so a record changed, removed or put in after it was written can be found. A record is an entry or a note: a line that doesn't start with two spaces, and the lines after it that do. A value with a line break goes on in a line of its own, indented by two spaces, so where a record ends is never in doubt. Text in a call's arguments has none: it is quoted, with a line break written `\n`, as inside a record (1.11). A line break comes from a result shown as it prints, such as a `String` an `ask` answered, or from a type's own `Display` form. Each record ends with `prev:`, the SHA-256 of the whole record before it in the file, as written, in lowercase hexadecimal; the first record of a file has 64 zeros. The examples above leave it out:

```
2026-11-02T10:14:07Z RefundBot request#8812 Payments.refund(order_id: 1042, amount: 7499.00)
  verdict: allowed
  result: ok Receipt(id: "re_3Kx…")
  prev: 0e5751c026e543b2e8ab2eb06099daa1d1e5df47778f7787faab45cdf12fe3a8
```

In a JSON line, `prev` is the last field: `…,"result":"ok Receipt(id: \"re_3Kx…\")","prev":"0e5751c0…"}`. After a restart, the chain goes on from the last record in the file.

**Signed records.** `Audit(signing_key_env: "AUDIT_KEY")` signs each record with Ed25519. The environment variable holds the secret key `crypto.ed25519_secret()` gives (14.19), as base64 (`base64.encode(reveal(key))`, 14.20). A record gets a `signature:` line after its `prev:` line: the signature, in base64, of the record up to and with its `prev:` line. In a JSON line, `signature` comes after `prev`, the signature of the line as it would be without it. The key is read when the agent starts; a variable that is not set, or holds no Ed25519 secret key, stops the program there with a panic, `the audit log's signing key AUDIT_KEY is not set (spec 8.6)`, so no record goes unsigned. The key never appears in the log, an error or the journal (8.7).

```
  prev: 0e5751c026e543b2e8ab2eb06099daa1d1e5df47778f7787faab45cdf12fe3a8
  signature: 3oP1XvV0Rr2…==
```

**Checking a log.** `kavach audit verify <log>` (10.5) reads each record in turn and checks its `prev`. With `--key <public key>`, the public key that goes with the secret one (`crypto.ed25519_public(key)`, in base64), it also checks that each record is signed by it. A log that holds prints how many records it checked, and exits with 0:

```
$ kavach audit verify agents/RefundBot/audit.log --key 9VvT0b…=
ok: 214 records, each following the one before, each signed by the key
```

At the first record that breaks the chain, it says which and why, and exits with 1: `record 37 at line 112: its prev is not the hash of record 36`, `record 1 at line 1: its prev is not 64 zeros, so records before it are missing`, `record 37 at line 112: it is not signed by the key`. Without `--key`, signatures are not checked, and the line says so. Removing records from the end of a log breaks no chain: a copy of the last record's hash kept elsewhere, or the collector's copy of every entry (`otlp: true`), shows it.

`kavach test` writes no audit log and sends none, so a test's calls never stand among real ones; `kavach run --dry-run` shows the entries and writes none (8.5).

The audit log is append-only. Secret values (8.7) appear as `<secret>`: an argument of a `secret` parameter, a `secret` field, and the result of a `-> secret T` method.

**An audit log that can't be written** (a full disk, a folder that went away) never lets an agent go on unrecorded ([decision 0073](../../decisions/0073-durable-agents-across-restarts.md)). An entry is written after its call, so the entry that fails is printed to standard error instead, with a line saying the audit log can't be written. From then on, each of the agent's calls first tries to write a line to the log, `audit log writable again (1 entry printed to standard error)`. Until that works, the call is refused with `Denied`, `the audit log can't be written: No space left on device (os error 28)`, without running, and the rest of the program goes on:

```kavach
const sent = bot.request(order) catch e => {
    print(e)        // Denied(reason: "the audit log can't be written: …")
    return
}
```

**A handler that panics** is stopped there; the audit log gets `RefundBot request panicked: index 5 is out of range: the list has 2 items at main.kav:7` (the agent's name, then the handler's), and the send fails with the same `panicked: …` (8.8). In a durable agent the event stays unfinished in its journal, so it runs again at the next start, until it is set aside (8.5). Each run that panics writes the line again, with the panic printed as before, and after a restart the `finished after a restart` line below too. A send that joined the event (8.3) fails with the same `panicked: …`.

**An event that finishes after a restart** has no sender waiting for it (8.3), so its outcome goes to the audit log, with the event's number, whether `start` waited for it or it went on after asking a person: `RefundBot finished after a restart: event #17 of request: ok Receipt(id: "r17")`, or `RefundBot finished after a restart: event #17 of request: error Denied(reason: "not approved by finance (amount > 5_000): duplicate")`. An error nothing read is also printed to standard error, so it is seen with the audit log off too: `error in an event run again after a restart: event #17 of request: Denied(reason: "not approved by finance (amount > 5_000): duplicate")`. A program that sent the same event again gets the outcome too, and then nothing is printed ([decision 0072](../../decisions/0072-approvals-that-wait-across-restarts.md)).
