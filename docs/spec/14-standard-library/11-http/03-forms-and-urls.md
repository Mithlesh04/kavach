# 14.11.3 Forms and URLs

Forms read and sent, and URLs: what a URL may hold, encoding its parts, and URLs in parts.

**Forms with files.** A `multipart/form-data` body (an HTML form with files) is read a part at a time, each part's data as it comes, so a large upload is never all in memory ([decision 0090](../../../decisions/0090-forms-read-part-by-part.md)). `http.form(r) -> Form ! HttpError` opens it, from `r.body` or from `r.read_body()` alike.

| Written | Gives |
|---|---|
| `form.next() -> FormPart? ! HttpError` | The next part, or `none` after the last; data of the part before not read yet is skipped |
| `part.name`, `part.filename`, `part.content_type` | The field's name, the file's name (`String?`, `none` for a plain field) and its `content-type` (`text/plain` when not given) |
| `part.read() -> Bytes? ! HttpError` | The part's next piece of data, or `none` at its end |
| `part.text() -> String ! HttpError` | The rest of the part as text: for small fields |

A form that isn't `multipart/form-data`, has no boundary, or is cut off fails with `BadMessage`. Reading the parts (`next`, `read` and `text`) needs `Net` (8.1), even of a body already held, as a form's body may still be on its way.

```kavach
fn upload(r: Request) -> Response ! HttpError uses Net, Console {
    const form = try http.form(r)
    let received = 0
    while true {
        const part = (try form.next()) ?? break
        if part.filename == none {
            print(`{part.name} = {try part.text()}`)
            continue
        }
        while true {
            received += ((try part.read()) ?? break).len()
        }
    }
    http.text(200, `received {received} bytes`)
}
```

**Sending forms.** `http.post_form(url, fields: [Param]) -> Response ! HttpError` posts a plain form: `content-type: application/x-www-form-urlencoded`, its body `http.query_text(fields)`. `http.post_multipart(url, fields: [FormField], on_progress: fn(FetchProgress)? = none) -> Response ! HttpError` posts a `multipart/form-data` form, as the web's `FormData` does. A `FormField(name: String, value: Bytes = Bytes([]), filename: String? = none, content_type: String = "", stream: Stream<Bytes>? = none)` is a plain field, or a file when it has a `filename`; its data is `value`, then each piece of `stream`, so a file given as `fs.chunks(path, 65_536)` (14.3) is read from disk as it is sent, never whole in memory. A file's `content_type` is `application/octet-stream` when not given. The form goes over HTTP/1.1, in chunks, between boundaries made of random bytes; a `"`, CR or LF in a name or a file's name is sent as `%22`, `%0D` or `%0A`, as browsers send them. Both hold the response to the default `FetchLimits`.

```kavach
const photo = FormField(name: "photo", filename: "cat.jpg", content_type: "image/jpeg", stream: try fs.chunks("cat.jpg", 65_536))
const r = try http.post_multipart("https://shop.example/upload", [FormField(name: "title", value: "Cat".bytes()), photo])
```

`http.form_fields(r) -> [Param] ! HttpError` reads a plain form a server was sent: an `application/x-www-form-urlencoded` body, from `r.body` or `r.read_body()` alike, split by `http.parse_query`. A body of another type, one that isn't UTF-8, or a `%` without two hexadecimal digits fails with `BadMessage`. It needs `Net`, as reading a form with files does: the body may still be on its way.

**What a URL may hold.** A URL can come from outside, so the client takes only a plain one, and a URL can never add a line or a header to a request. After `http://` or `https://` comes the host: a name of ASCII letters, digits, `-`, `.` and `_`, at most 253 characters (a name past ASCII is written in its `xn--` form), or an IPv6 address in brackets, `http://[::1]:8080/`. Then an optional port, 1 to 65535 (80 or 443 when left out), then the path. Anything else gives `BadUrl` before anything is sent: a user and password before the host (`http://user:pw@host/`; send them in an `authorization` header), an empty or unreadable port, and a control character (a CR, LF, tab or NUL) anywhere in the URL. It is an error value, not a contract, so a bad URL written in the code compiles and fails when the call runs. The path and its `?query` are sent as written, `..` included; a space and characters past ASCII are sent percent-encoded (`/a b` is sent as `/a%20b`), and the `#fragment` is not sent. `http.websocket_connect` takes `ws://` and `wss://` URLs by the same rules, and a session's `s.get(path)` and the other session calls take their `path` by the rules of a path.

```kavach
match http.get("http://user:pw@example.com/") {
    ok(r) => print(r.status),
    err(e) => print(e),        // BadUrl(url: "http://user:pw@example.com/")
}
```

**Encoding a URL's parts.** The client sends a path as written, so text put into a URL (a search word, a name with a `/` or a `&`) is encoded first with `http.percent_encode(text)`: every byte of its UTF-8 but RFC 3986's unreserved characters (ASCII letters, digits, `-`, `.`, `_`, `~`) becomes `%XX`, in capitals, so `&`, `=`, `/`, `?`, `+`, `%` and a space can't change what the URL means. `http.percent_decode(text)` turns each `%XX` back into its byte, in capitals or not; a `+` stays a `+` (a form's `+` for a space is the form's own rule). A `%` without two hexadecimal digits after it, or bytes that aren't UTF-8, fail with `BadUrl(url: text)`.

```kavach
const q = http.percent_encode("tea & café")
print(q)                                   // tea%20%26%20caf%C3%A9
print(try http.percent_decode(q))          // tea & café
match http.percent_decode("100%") {
    ok(t) => print(t),
    err(e) => print(e),                    // BadUrl(url: "100%")
}
```

**URLs in parts.** `http.parse_url(text) -> Url ! HttpError` splits a URL as the web's `URL` does, and `url.text()` puts one together again. It takes `http://`, `https://`, `ws://` and `wss://` URLs by the rules above, and fails with `BadUrl` as a request would. `Url(scheme: String, host: String, port: Int, path: String = "/", query: [Param] = [], fragment: String = "")` holds the scheme without `://`, the host as written (an IPv6 address in its brackets), the port (the scheme's own when left out: 80, or 443 for `https` and `wss`), the path percent-encoded, as sent, and the fragment as written, as it is never sent (`http.percent_decode` decodes them), and the query as a list of `Param(name: String, value: String)`, decoded. `url.text()` writes the port only when it isn't the scheme's own, and the query with `http.query_text`.

| Function | Gives |
|---|---|
| `http.parse_query(text) -> [Param] ! HttpError` | The names and values in a query or a form's text, in order, a name given twice kept twice: split at each `&` (empty pieces left out), then at the first `=` (none: the value is `""`), each `+` read as a space and each part percent-decoded; fails as `http.percent_decode` does |
| `http.query_text(params) -> String` | `params` as a query: `name=value` joined with `&`, each name and value percent-encoded with `http.percent_encode` |

```kavach
const url = try http.parse_url("https://shop.example/search?q=green+tea&page=2#top")
print(url.port)                                           // 443
print(url.query.find(p => p.name == "q")?.value)          // green tea
const next = Url(scheme: url.scheme, host: url.host, port: url.port, path: url.path,
    query: [Param(name: "q", value: "green tea"), Param(name: "page", value: "3")])
print(next.text())                     // https://shop.example/search?q=green%20tea&page=3
```
