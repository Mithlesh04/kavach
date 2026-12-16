# 14.11.10 A client for server-sent events

A client that reads a stream of server-sent events and reconnects when it ends ([decision 0248](../../../decisions/0248-http-tests-and-live-connections.md)).

`http.event_source(url, headers: [Header] = [], last_event_id: String = "", roots: String = "") -> EventSource ! HttpError` connects to a stream of server-sent events, as a browser's `EventSource` does (the WHATWG HTML standard, 9.2). It sends `GET url` with `accept: text/event-stream` and the `headers` given, over HTTP/1.1, and `last-event-id` when `last_event_id` isn't empty. `roots` checks an `https://` server's certificate (14.10).

| Written | Gives |
|---|---|
| `source.next() -> ServerEvent? ! HttpError` | The next event, waiting for it; `none` once the server says there are no more. It needs `Net` and `Clock`, as it waits before reconnecting |
| `source.last_id() -> String` | The last event id `next()` has read, sent back on reconnecting. An event that has come but that `next()` hasn't read yet doesn't count |
| `source.close()` | Closes the connection |
| `ServerEvent(event:, data:, id:)` | One event: its name (`"message"` when the server gave none), its data (its `data:` lines joined with `\n`), and the last id so far |

```kavach
const news = try http.event_source("http://127.0.0.1:8080/news")
while true {
    const e = (try news.next()) ?? break
    print(`{e.event}: {e.data}`)
}
```

The stream is read as the standard says. Lines end with CR LF, LF or CR. A line starting with `:` is a comment. `data`, `event`, `id` and `retry` are the fields; one space after the colon is left out, and other fields are skipped. An empty line ends an event; an event with no `data:` line is not given. An `id` holding a NUL is skipped. `retry: <ms>` sets how long to wait before reconnecting.

**Reconnecting.** When the connection ends, `next()` waits the `retry` time (3 seconds until the server sets one), connects again with `last-event-id`, and goes on, so the program sees one stream of events. When connecting again fails, `next()` fails with that error; the next call to `next()` tries again. A first answer, or a reconnect's answer, that isn't 200 with `content-type: text/event-stream` fails with `Status(code)` or `BadMessage`. A 204 means there are no more events: `next()` gives `none`, and so does every call after it.

Each event is held to `FetchLimits`' `max_body_bytes`, and the answer's head to its `max_header_bytes` ([14.11.7](07-limits-and-safety.md)): past them, `TooLarge`. A chunked answer is read chunk by chunk as it comes.
