# 14.11.8 Answering well

Helpers a handler of `http.serve` ([14.11.2](02-server.md)) calls to answer as browsers and caches expect: compression, cookies, caching and `304`, ranges, a folder of files and CORS. Each is a function of a `Request` and a `Response`, called by the handler; `http.serve` changes nothing by itself ([decision 0246](../../../decisions/0246-http-serving-helpers.md)). Routing, middleware, sessions and rate limits are left to a web framework built on these, such as Rath.

| Function | Gives |
|---|---|
| `http.compressed(r, response) -> Response` | `response` with its body compressed in the best format `r` accepts (*Compression*, below) |
| `http.decoded_body(r, most: Int = 10_000_000) -> Bytes ! HttpError` | `r`'s body, decoded by its `content-encoding`, at most `most` bytes |
| `http.cookies(r) -> {String: String}` | The cookies `r` sent, by name (*Cookies*) |
| `http.set_cookie(cookie) -> Header ! HttpError` | A `set-cookie` header for a `Cookie` |
| `http.sign_cookie(cookie, key) -> Cookie` | `cookie`, its value signed with `key`, for `http.set_cookie` (*Signed cookies*) |
| `http.signed_cookie(r, name, key) -> String?` | The value of the signed cookie `name` that `r` sent, or `none` when there is none or it was changed |
| `http.date(ms) -> String` | The moment `ms` (14.4) as an HTTP date: `Wed, 04 Nov 2026 09:05:30 GMT`. `ms` is at most 31,000,000,000,000,000 either way, about a million years (a `require`) |
| `http.cache_control(c) -> Header` | A `cache-control` header for a `CacheControl` (*Caching*) |
| `http.not_modified(r, response) -> Response` | `304 Not Modified` in place of `response` when `r` already holds it, else `response` |
| `http.changed(r, etag: String?, modified_ms: Int? = none) -> Response?` | `412 Precondition Failed` when `r` was made for another version than `etag`'s, or `none` to go on (*Writing only what was read*) |
| `http.send_file(r, path, precompressed: Bool = false) -> Response ! FsError` | The file at `path`, as `http.file` sends it, with `etag` and `last-modified`, answering `304` and ranges (*Files*) |
| `http.from_dir(r, root, strip: String = "", precompressed: Bool = false) -> Response` | The file under the folder `root` that `r`'s path names, never one outside it (*A folder of files*) |
| `http.preflight(r, cors) -> Response?` | The answer to a CORS preflight, or `none` for any other request (*CORS*) |
| `http.with_cors(r, cors, response) -> Response` | `response` with the CORS headers `r`'s origin may have |

```kavach
use std.http
use std.net

fn site(r: Request) -> Response uses Fs.read {
    http.compressed(r, http.from_dir(r, "./public"))
}

fn main() ! Error {
    const listener = try net.listen("127.0.0.1:8080")
    try http.serve(listener, site)
}
```

**Compression.** `http.compressed(r, response)` compresses the body in `br`, `zstd` or `gzip` (`std.compress`, 14.21): the one `r`'s `accept-encoding` gives the highest weight (`q`), and on equal weights the first of those three. A format the header doesn't name has weight 0, unless the header has `*`; a format with weight 0 is never used. The response then says `content-encoding`, its `content-length` (if it gave one) is left for the server to set, and its `etag` becomes weak (`W/"…"`), since the bytes differ.

The response is sent as it is when compressing can't help or isn't allowed:

- its body is shorter than 1,024 bytes, a streamed one by its `content-length` if it has one, or it has a `take_over` (14.11);
- its type isn't text: only `text/…`, types ending in `json`, `xml` or `javascript` (`application/ld+json`, `image/svg+xml`), and `application/wasm` are compressed, never pictures, video or archives, which are compressed already;
- its status is 1xx, 204, 206 or 304, it already has a `content-encoding`, or its `cache-control` says `no-transform`;
- `r` accepts none of the three, or the compressed body isn't smaller.

A response whose type and size allow compressing says `vary: accept-encoding` whether or not this client got it compressed, so a cache keeps the two apart. The 1,024 bytes and the order `br`, `zstd`, `gzip` are for a maintainer's review.

```kavach
fn page(r: Request) -> Response {
    const html = Response(status: 200, headers: [Header(name: "content-type", value: "text/html")], body: big_page())
    http.compressed(r, html)    // `accept-encoding: gzip, br` gets `content-encoding: br`
}
```

**A streamed body** (a `stream`, or a `file`; [14.11.2](02-server.md)) is compressed as it is sent, in `gzip`, when the request accepts it: each piece goes out as soon as it is made, as it would uncompressed, and the client can read all of it at once ([decision 0302](../../../decisions/0302-compressing-piece-by-piece.md)). Its length isn't known ahead, so it comes in chunks. The memory it takes is one piece's.

```kavach
fn logs(r: Request) -> Response uses Fs.read {
    http.compressed(r, http.file("./server.log") catch _ => return http.text(404, "no log"))
}
```

`http.decoded_body(r, most:)` gives a request's body decoded by its `content-encoding`: `gzip` (or `x-gzip`), `deflate`, `br` or `zstd`, several of them decoded last first, and the body as it came when there is none or `identity`. A body too large to read whole (14.11, *Large bodies*) is read first. It fails with `TooLarge(field: "most", limit: most)` past `most` bytes, decoded, so a small upload that expands without end (a "zip bomb") is stopped; and with `BadMessage` for a coding it doesn't know or a body that isn't in its coding. A handler answers these with 413 and 400.

```kavach
fn upload(r: Request) -> Response uses Net {
    const data = http.decoded_body(r, most: 1_000_000) catch e => match e {
        HttpError.TooLarge(_, limit) => return http.text(413, `past {limit} bytes`),
        _ => return http.text(400, "not readable"),
    }
    http.text(200, `got {data.len()} bytes`)
}
```

**Cookies.** `http.cookies(r)` reads every `cookie` header of `r` (RFC 6265 5.4): its `name=value` pairs, split at `;`, spaces around them left out, a value's surrounding `"` too. A pair with no `=` or a name that isn't a token is skipped; a name sent twice keeps its first value, the one for the longest path.

`http.set_cookie(cookie)` writes a `Cookie` as a `set-cookie` header. Its defaults are the safe ones: sent only over HTTPS (`Secure`), hidden from the page's scripts (`HttpOnly`), and kept from other sites' requests (`SameSite=Lax`). A cookie that must be read by scripts or sent over plain HTTP says so.

```kavach
pub type Cookie {
    pub name: String
    pub value: String
    pub path: String = "/"
    pub domain: String = ""          // "": only the host that set it
    pub max_age: Int? = none         // in seconds; 0 deletes it; none: until the browser closes
    pub secure: Bool = true
    pub http_only: Bool = true
    pub same_site: String = "Lax"    // "Strict", "Lax" or "None"
    pub partitioned: Bool = false
}
```

It fails with `BadMessage` when the header would be wrong: a name that isn't a token, a value with a character a cookie can't hold (a space, `"`, `,`, `;`, `\`, a control character or one past ASCII; encode such text first, with `http.percent_encode`), a path or domain with a `;` or a control character, a `same_site` other than the three (in any case: `lax` is `Lax`), and `SameSite=None` or `partitioned` without `secure`, which browsers refuse.

```kavach
const id = try http.set_cookie(Cookie(name: "session", value: "abc123", max_age: 3600))
print(id.value)     // session=abc123; Path=/; Max-Age=3600; Secure; HttpOnly; SameSite=Lax
const gone = try http.set_cookie(Cookie(name: "session", value: "", max_age: 0))
print(http.cookies(Request(method: "GET", path: "/", headers: [Header(name: "cookie", value: `a=1; b="two"`)], body: Bytes([]))))
// {"a": "1", "b": "two"}
```

**Signed cookies.** A client can send any cookie it likes, so a value that says who it is must be proved. `http.sign_cookie(cookie, key)` adds a signature to the value, HMAC-SHA-256 (14.19) of the cookie's name and value with `key`, as `value.signature`; `http.signed_cookie(r, name, key)` gives the value back without it, and `none` for a cookie that isn't there, was changed, was signed with another key, or was signed under another name. `key` is secret text (8.7) of at least 32 bytes, a `require`: keep one that `crypto.token()` made.

```kavach
fn login(r: Request) -> Response ! Error uses Env {
    const key = try env("COOKIE_KEY")
    const cookie = http.sign_cookie(Cookie(name: "user", value: "anna", max_age: 3600), key)
    Response(status: 200, headers: [try http.set_cookie(cookie)], body: Bytes([]))
}

fn who(r: Request) -> String? ! Error uses Env {
    http.signed_cookie(r, "user", try env("COOKIE_KEY"))     // anna, or none
}
```

A signed value can still be read by the client, so keep secrets out of it, and it can be sent again after the cookie's `max_age`: a value that must end says when itself. To change keys, sign with the new one, and read with it first and then the old one: `http.signed_cookie(r, "user", new) ?? http.signed_cookie(r, "user", old)`.

**Caching.** A response carries what a cache needs to keep it and to ask again: `etag`, a tag for this version of its body (RFC 9110 8.8.3), and `last-modified`, an HTTP date (`http.date`). `http.not_modified(r, response)` answers a request that already holds the version: for `GET` and `HEAD` and a `200` response, when `r`'s `if-none-match` names `response`'s `etag` (compared weakly, `W/` left out; `*` names any), or, when `r` has no `if-none-match`, when its `if-modified-since` is not before `response`'s `last-modified`. It then gives `304 Not Modified` with `response`'s headers, but not its body or its `content-type`, `content-length` and `content-encoding`. Otherwise it gives `response`. A date it can't read is left out, as RFC 9110 13.1.3 asks.

`http.cache_control(c)` writes a `CacheControl`, its fields in this order, each when set; with none set it says `no-cache` (keep, but ask the server each time):

```kavach
pub type CacheControl {
    pub max_age: Int? = none          // max-age=N: fresh for N seconds
    pub public: Bool = false
    pub private: Bool = false         // only the browser may keep it
    pub no_cache: Bool = false        // ask the server before each use
    pub no_store: Bool = false        // keep it nowhere
    pub must_revalidate: Bool = false
    pub immutable: Bool = false       // never changes while fresh
}

fn logo(r: Request) -> Response uses Fs.read {
    let sent = http.send_file(r, "./logo.png") catch e => return http.text(404, "none")
    sent.headers.push(http.cache_control(CacheControl(max_age: 86400, public: true)))
    sent        // cache-control: max-age=86400, public
}
```

**Writing only what was read.** Two people open the same page, and both save: the second save would silently undo the first. So a client sends the version it read with its write, in `if-match`, and the server refuses a write made for another version (RFC 9110 13.1.1). `http.changed(r, etag, modified_ms:)` gives that answer, `412 Precondition Failed`, for the handler to return before it changes anything, or `none` when it may go on. `etag` and `modified_ms` (14.4) are those of the version there is now; give `none` for both when there is none.

- `if-match` must name `etag`, or be `*` and there be a version. It is compared strongly: a weak tag (`W/…`), on either side, never matches.
- Without `if-match`, an `if-unmodified-since` must not be before `modified_ms`, in whole seconds. A date that can't be read is left out.
- For a method other than `GET` and `HEAD`, an `if-none-match` must not name `etag`; `if-none-match: *` so means "only if there is none yet", for a `PUT` that must create.
- A request with none of these headers goes on. To insist on one, answer `428` when `r.header("if-match")` is `none`.

```kavach
fn save(r: Request) -> Response ! Error uses Db {
    const order = try order_of(r)
    if let stop = http.changed(r, `"{order.version}"`) {
        return stop        // 412: someone saved it after this client read it
    }
    store(r, order)
}
```

**Files.** `http.send_file(r, path)` sends the file as `http.file(path)` does (14.11), and adds `last-modified`, from the file's last change, an `etag` made of its last change and its size (`"18c2f1a3b40-1f4"`, as nginx makes them), and `accept-ranges: bytes`. Then it answers `412` as `http.changed` does, `304` as `http.not_modified` does, and a range.

A `GET` with `range: bytes=a-b` (RFC 9110 14.2) gets `206 Partial Content` with those bytes, `b` cut to the file's end; `bytes=a-` gets the rest from `a`, and `bytes=-n` the last `n` bytes. Its `content-range` says which: `bytes 0-99/5000`. The part is mapped from the file (`fs.map`, 14.3), not read into memory, so a range of a large video costs no more than the bytes sent. A range that starts past the end gets `416 Range Not Satisfiable` with `content-range: bytes */5000`. With `if-range`, the range is sent only when it names the file's `etag` or its `last-modified` exactly; otherwise the whole file, as for a request without a range. A `range` that isn't one of the three forms is left out and the whole file is sent, as RFC 9110 allows.

A `range` may name several, `bytes=0-99, 500-599`, as a PDF reader or a download tool asks. They come in one `206` whose body has a part for each, in the order asked: `content-type: multipart/byteranges; boundary=…`, each part with the file's `content-type` and its own `content-range` (RFC 9110 14.6). Ranges that start past the end are left out; one left alone is sent as a single range is, and none left is a `416`. A client may ask for at most 16, and for no more bytes in all than the file has; past either, which is how such requests are used to overload a server, the whole file is sent.

```kavach
fn video(r: Request) -> Response uses Fs.read {
    http.send_file(r, "./clip.mp4") catch e => http.text(404, "no such file")
}
// range: bytes=1000-1999 -> 206, content-range: bytes 1000-1999/48213, 1000 bytes
// range: bytes=0-99, -100 -> 206, content-type: multipart/byteranges; boundary=…, two parts
```

**Files compressed ahead.** Compressing a file once, when a site is built, is smaller and cheaper than compressing it for each answer. With `precompressed: true`, `http.send_file` and `http.from_dir` look beside the file for the same name with `.br`, `.zst` or `.gz` after it (`app.js.br`), and send that one in its place when the request's `accept-encoding` takes it: the one it weighs highest, as `http.compressed` chooses. The answer has the file's own `content-type`, the `content-encoding`, and `vary: accept-encoding`, which it has when no such file is sent too. Its `etag`, dates and ranges are those of the compressed file. One older than the file itself is left out, as it was made from what the file was before, and so is one that is a link or a folder. It is off by default: looking for the files costs a little, and a `.gz` may lie beside a file for another reason.

```kavach
fn assets(r: Request) -> Response uses Fs.read {
    http.from_dir(r, "./public", precompressed: true)
}
// GET /app.js, accept-encoding: gzip, br -> public/app.js.br, content-encoding: br
```

**A folder of files.** `http.from_dir(r, root, strip:)` answers with the file under the folder `root` that `r.path` names, `strip` taken off its start first (`strip: "/static"` serves `/static/app.css` from `root/app.css`; a path that doesn't start with `strip` gets 404). The path is percent-decoded (14.11) and split at `/`, and nothing outside `root` is ever sent: a part that starts with `.` (so `..`, `.`, and hidden files such as `.env` and `.git`), or that holds a `\`, a `:` or a control character, gets 404, as does any path that doesn't decode. A folder sends its `index.html`, and a folder's path without a final `/` gets `301` to the path with one, so the page's relative links work. A method other than `GET` and `HEAD` gets `405` with `allow: GET, HEAD`. A file is sent with `http.send_file`, so `304` and ranges work; a file that isn't there, or can't be read, gets 404. There is no listing of a folder's files. A link inside `root`, to a file or a folder, is never followed: it gets 404, so a link can't reach outside the folder (for a maintainer's review; Go's and nginx's file servers follow links).

```kavach
fn assets(r: Request) -> Response uses Fs.read {
    http.from_dir(r, "./public", strip: "/static")
}
// GET /static/../secret.txt -> 404; GET /static/docs -> 301, location: /static/docs/
```

**CORS.** A page from one origin calling a service on another needs the service's leave (the Fetch standard's CORS). A `Cors` says which origins may call and how:

```kavach
pub type Cors {
    pub origins: [String]                     // as browsers send them, `https://app.example.com`; or ["*"]: any
    pub methods: [String] = ["GET", "HEAD", "POST"]
    pub headers: [String] = []                // request headers a page may send
    pub expose: [String] = []                 // response headers a page may read
    pub credentials: Bool = false             // cookies may come along
    pub max_age: Int = 600                    // seconds a browser keeps a preflight's answer
}
```

`http.preflight(r, cors)` answers a preflight, an `OPTIONS` request with `origin` and `access-control-request-method`, with `204`; any other request gets `none`, for the handler to answer. When the origin is listed, the method is one of `methods` and every header in `access-control-request-headers` is one of `headers` (in any case), the answer allows them: `access-control-allow-origin`, `-methods`, `-headers` and `-max-age`, and `-credentials: true` with `credentials`. Otherwise it allows nothing, and the browser stops the call.

`http.with_cors(r, cors, response)` adds to `response` what lets the page read it, when `r`'s `origin` is listed: `access-control-allow-origin` naming that origin, `access-control-allow-credentials: true` with `credentials`, and `access-control-expose-headers` with `expose`. Both say `vary: origin`, as the answer depends on it. With `origins: ["*"]` the answer allows `*`, any origin.

**Credentials** are what the browser adds to a request by itself: cookies, TLS client certificates and its own HTTP logins. An `authorization` header that the page's code sets is not one of them: it needs `headers: ["authorization"]`, not `credentials` (the Fetch standard; `access-control-allow-headers: *` wouldn't cover it either, so it is always named). Two origins can't go with `credentials` (a maintainer decided this, 2026-12-16):

| `origins` | `credentials: false` | `credentials: true` |
|---|---|---|
| has `"*"` | Allowed. Public data that every site may read: fonts, open data, a public API | Refused. Browsers refuse such an answer, so it never worked for anyone: list the sites |
| has `"null"` | Allowed. Pages with no address of their own: a file opened from the disk, a sandboxed `<iframe>`, an app's built-in page | Refused. Any website can send `null`, from a sandboxed `<iframe>`, and would act as the signed-in user |

Refused is a compile error when the values are known (7.7), and otherwise a panic where the `Cors` is made, not at the first request. The message says why and what to do:

```kavach
const page = Cors(origins: ["null"], credentials: true)     // compile error: any website can send the origin null …
const open = Cors(origins: ["*"], credentials: true)        // compile error: browsers refuse credentials with * …
const files = Cors(origins: ["null"], headers: ["authorization"])   // allowed: the page sends a token
```

A program that needs such pages to act for a user has three ways:

1. **A token in a header.** The page sends `authorization: Bearer …`, and the `Cors` has `headers: ["authorization"]` without `credentials`. Another website doesn't have the token. This works with `"null"` and `"*"` alike.
2. **The sites' addresses,** each listed in `origins`, with `credentials: true`. A page opened from the disk gets an address from a small local server: `http://localhost:3000`.
3. **The headers written by hand** on the `Response` (`access-control-allow-origin`, `access-control-allow-credentials`), for a program that knows the risk and takes it. A review sees it there.

**How an origin is compared.** An entry of `origins` is compared with the request's `origin` letter by letter, as browsers compare the answer. A browser sends the scheme and the host in lower case, a port only when it isn't the scheme's own, and no path and no slash at the end. So `http://localhost:3000` and `http://localhost:8080` are two origins, as are `http://` and `https://` of one host. An entry that no browser can send would never match, so it is refused in the same way: `https://app.example.com/`, `https://App.example.com`, `https://app.example.com:443`, `https://*.example.com` (there are no patterns) and `app.example.com`. A request whose `origin` differs in any letter comes from no browser's page of that site, and is not listed.

```kavach
const api = Cors(origins: ["https://app.example.com"], methods: ["GET", "POST"], headers: ["content-type"])

fn orders(r: Request) -> Response {
    if let answer = http.preflight(r, api) {
        return answer
    }
    http.with_cors(r, api, http.json_response(200, json.of([1, 2])))
}
```

Its open questions are listed with the [chapter's](README.md#open-questions).
