# 14.11.9 Testing handlers

Helpers for testing handlers, with no socket or with a server on a free port ([decision 0248](../../../decisions/0248-http-tests-and-live-connections.md)).

A handler is a function, so a test can call it. Two helpers make the call the way a server makes it, as Go's `httptest` does.

| Function | Gives |
|---|---|
| `http.call(handler, method, target, headers: [Header] = [], body: Bytes = Bytes([])) -> Response` | `handler` run on a request made as `http.serve` makes one, with no socket |
| `http.test_server(handler, run: fn(TestServer) ! Error) ! Error` | `handler` served on a free port of `127.0.0.1` while `run` runs; the server stops when `run` returns |
| `s.url` | The test server's address, `http://127.0.0.1:<port>`, with no `/` at the end |
| `s.stop()` | Stops the test server early: later requests to it fail to connect |

`http.call` splits `target` into `path` and `query`, as the server does (`/find?q=tea` gives `r.path == "/find"` and `r.query == "q=tea"`). It writes header names in lower case and leaves `peer` empty. The handler runs in a task of its own. The response comes back the way a client reads it:

- A handler that panics gives 500, as on a server.
- A response whose headers can't be sent gives 500, as on a server (*What a response may hold*, [14.11.7](07-limits-and-safety.md)).
- Header names are in lower case. The server's own headers (`content-length`, `connection`) are not added.
- A streamed body (`stream`, a file) is read into `body`, and `stream` is `none`.
- For `HEAD`, `body` is empty and `stream` is `none`, as the server sends no body.

A response that takes over the connection (`http.websocket`, `http.events`) comes back as it is, with its status: its `take_over` runs only on a real connection.

```kavach
fn hello(r: Request) -> Response {
    http.text(200, `hello {r.query}`)
}

test "hello says who" {
    const r = http.call(hello, "GET", "/hi?anna")
    assert r.status == 200
    assert r.body.text() == "hello anna"
    assert r.header("Content-Type") == "text/plain; charset=utf-8"
}
```

`http.test_server` is for what needs a real connection: a client, a WebSocket, limits, HTTP/2. It listens on `127.0.0.1:0`, so the system picks a free port, and serves `handler` in a task while `run` runs. A task can't outlive the function that started it (9.2), so the server lives inside the call: when `run` returns, the server stops, and `test_server` gives what `run` gave. A port that can't be opened fails with its `NetError`.

```kavach
test "the client gets the page" uses Net {
    try http.test_server(hello, s => {
        const page = try http.get(`{s.url}/home?tea`)
        assert page.body.text() == "hello tea"
    })
}
```
