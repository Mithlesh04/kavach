# 0301. A cookie jar without a list of public suffixes

- **Status:** Proposed
- **Date:** 2026-12-16
- **Changes:** spec [14.11.12](../spec/14-standard-library/11-http/12-kept-cookies.md) (new), [14.11.1](../spec/14-standard-library/11-http/01-client.md), [14.11.4](../spec/14-standard-library/11-http/04-http2.md) (repeated `cookie` and `set-cookie`); `stdlib/http/jar.kav` (new), `remembering.kav`, `http.kav`, `hpack.kav`, `message.kav`

## Context

A program that logs in to a site needs its cookies on the next request. `std.http` sent none: the program had to read `set-cookie` and write `cookie` by hand, where a mistake sends a login to the wrong server.

RFC 6265bis decides where a cookie goes but for one thing: a server at `evil.co.uk` may say `Domain=co.uk`, and nothing in the name shows that `co.uk` is nobody's site. Browsers carry the Public Suffix List (about 10,000 rules, changed several times a week). Go's `cookiejar` takes it as an argument and calls leaving it out insecure.

## Decision

1. **`http.cookie_jar()` makes a jar, given to a client or a session** (`jar:`). No client keeps cookies unless told to. Copies share it.
2. **RFC 6265bis's rules**, with browsers' limits: 400 days, 4,096 bytes, 50 cookies a host, 3,000 in all.
3. **The program lists the domains that may share cookies** (`share: ["example.org"]`). A cookie with a `Domain` not listed goes back to its own host alone, as if it had named none. So without a list, no cookie ever reaches another site; the worst case is a login that a second host of the same company doesn't see, until the program names the domain.
4. **Repeated headers.** HTTP/2 and HTTP/3 keep a name once, its values joined with `, `, which breaks cookies: `cookie`'s parts are joined with `; `, as RFC 9113 says, and `set-cookie`'s values with a line end, which no value can hold.

## Consequences

- No list to ship, update or fetch, and no site is ever guessed.
- A single sign-on across hosts needs `share`, one word the first time it is missed.
- A browser's login cookies over HTTP/2, which come in parts, are now read whole by `http.cookies`.

## Alternatives considered

- **Shipping the Public Suffix List**: 250 KB in each program that uses `std.http`, out of date from the day it is built, and a new outside dependency.
- **Following `Domain` without a list**, as Python's and many others' jars do with a rule of thumb (two dots): `github.io` and `co.uk` get through one rule or the other.
- **Refusing a cookie with an unlisted `Domain`**: simple sites that set it needlessly would never log in.
- **A jar in every `Client`**: state a program didn't ask for, and a service that calls for many users would mix their logins.
- **`cookies: true` instead of a value**: shorter, but a session couldn't share a client's cookies, and a token in a cookie couldn't be read.
