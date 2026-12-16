# 14.11.12 Cookies a client keeps

A `CookieJar` keeps the cookies servers set and sends them back, as a browser does, so a program that logs in stays logged in ([decision 0301](../../../decisions/0301-a-cookie-jar-without-a-suffix-list.md)). A client has none unless the program gives it one. `http.cookies` and `http.set_cookie` ([14.11.8](08-serving.md)) are a server's side of it.

| Written | Gives |
|---|---|
| `http.cookie_jar(share: [String] = []) -> CookieJar` | An empty jar; `share` names the domains whose hosts may share cookies (*Where a cookie goes*, below) |
| `http.new_client(limits:, roots:, proxy:, jar: jar)`, `http.open(url, limits:, roots:, jar: jar)` | A `Client` ([14.11.1](01-client.md)), or a session, that keeps its servers' cookies in `jar` and sends them back |
| `jar.cookies(url) -> {String: String} ! HttpError` | The cookies a request to `url` would carry now, by name: for a token a server sets in a cookie and wants back in a header, or for a test |

```kavach
const jar = http.cookie_jar()
const web = http.new_client(jar: jar)
const _ = try web.post("https://shop.example/login", "user=anna&password=…".bytes())
const orders = try web.get("https://shop.example/orders")      // with the cookie the login set
print((try jar.cookies("https://shop.example/")).keys())       // ["session"]
```

Each answer's `set-cookie` headers are read, a redirect's too, and each request, a redirect's next one too, carries the cookies of where it goes. Copies of a jar share what it holds, as copies of a `Client` do, so several clients and sessions may use one; a new jar is empty, and a jar is kept nowhere but in the program's memory. A request that names a `cookie` header itself sends that one, and none from the jar. A printed jar shows each cookie's value as `<secret>`, as a `Header` does (14.11.11).

**Where a cookie goes.** A jar follows RFC 6265bis, the rules browsers follow, and never sends a cookie to another site:

- **The host.** A cookie goes back to the host that set it, on any port. One that says `Domain=example.org` is meant for every host under it, and which names are one site's (`example.org`) and which are everybody's (`co.uk`, `github.io`) is written in no URL; browsers carry a list of them. A jar has the program's list instead: the cookie goes to the domain's other hosts only when `share` names the domain, `http.cookie_jar(share: ["example.org"])`, and else back to its own host alone. A `Domain` the host isn't under is refused, the cookie with it.
- **The path.** A cookie goes to the paths under its `Path`, or under the folder of the request that set it when it names none. The longest path is sent first.
- **`Secure`.** Such a cookie goes over `https://` only, and only `https://` may set it. This machine (`localhost`, `127.0.0.1`, `[::1]`) counts as safe, as browsers count it, so a handler's `http.set_cookie` defaults work in a test. An answer over `http://` never replaces or hides a secure cookie.
- **How long.** `Max-Age` (seconds), or else `Expires`, ends a cookie, and at most 400 days keep one; 0 or a past date deletes it. One with neither lasts as long as the jar.
- **Names that promise.** A cookie named `__Secure-…` must be `Secure`, and one named `__Host-…` must be `Secure`, name no `Domain` and have `Path=/`; otherwise it is refused. So is `SameSite=None` without `Secure`. `SameSite` changes nothing else: a program has no page whose site could be compared.

A `set-cookie` that isn't well formed is left out, and the answer is given all the same: one with no name or no `=`, with a control character, or of more than 4,096 bytes of name and value. A jar holds at most 50 cookies of one host or domain and 3,000 in all; past either, the oldest goes.

```kavach
const jar = http.cookie_jar(share: ["example.org"])
const web = http.new_client(jar: jar)
const _ = try web.get("https://login.example.org/")    // set-cookie: id=7; Domain=example.org; Secure
const _ = try web.get("https://app.example.org/")      // cookie: id=7
const _ = try web.get("https://example.net/")          // no cookie
```

Its open questions are listed with the [chapter's](README.md#open-questions).
