# 14.10 std.net

TCP connections, UDP datagrams and Unix sockets ([below](#unix-sockets)), behind the `Net` capability (8.1). Addresses are text: `"127.0.0.1:8080"`, `"example.com:443"`; port `0` lets the system pick a free one. Text that is no address with a port (`"127.0.0.1"`, `"shop:99999"`) fails with `Failed(address, reason)`, in every call that takes one, `send` and `send_all` too. So does a `cert`, `key`, `roots` or `clients` that isn't PEM text, an empty one where one is needed included, before anything is sent.

| Function or method | Gives |
|---|---|
| `net.listen(address, reuse_port: Bool = false) -> Listener ! NetError` | Listens for connections at `address`; with `reuse_port`, other listeners may listen there too ([Socket options](#socket-options)) |
| `listener.address() -> String` | The address it listens at, with the port the system picked |
| `listener.accept() -> Connection ! NetError` | Waits for the next connection |
| `net.connect(address) -> Connection ! NetError` | A connection to `address` |
| `net.connect_tls(address, protocols: [String] = [], roots: String = "", cert: String = "", key: String = "") -> Connection ! NetError` | A connection encrypted with TLS (1.3, or 1.2 for servers without 1.3). The server's certificate must be valid for the host name in `address`, checked against root certificates built into Kavach ([decision 0021](../../decisions/0021-tls-through-rustls.md)) and the PEM certificates in `roots`, if any (a company's own certificate authority), or, with `roots: "system"`, against the system's certificate store instead ([The system's certificates](#the-systems-certificates)); there is no way to skip the check. `protocols` are offered to the server (ALPN), such as `["h2", "http/1.1"]`. With `cert` and `key` (PEM), the client proves who it is to a server that asks (mutual TLS) |
| `net.listen_tls(address, cert, key, protocols: [String] = [], clients: String = "") -> Listener ! NetError` | Listens for TLS connections, proving the server's identity with the certificate chain `cert` and private key `key` (PEM text, read with `fs.read_text` where they are files). `key` takes a secret (8.7), here and in `connect_tls`, so a key read with `env` or kept in a `secret` field needs no `reveal`. It chooses the first of `protocols` a client offers. With `clients` (PEM certificates), every client must present a certificate signed by one of them (mutual TLS); a client without one is refused while connecting |
| `conn.read() -> Bytes? ! NetError` | Waits for data: the bytes that came (at most 64 KB at a time), or `none` once the other side has closed |
| `conn.write(data) ! NetError` | Sends all of `data` (`Bytes`) |
| `conn.protocol() -> String?` | The protocol the two sides agreed on, from those `connect_tls` offered and `listen_tls` takes, or `none` |
| `conn.peer() -> String` | The other side's address: for a connection a listener accepted, whoever opened it (`203.0.113.7:51234`) |
| `conn.start_tls(host, protocols: [String] = [], roots: String = "", cert: String = "", key: String = "") -> Connection ! NetError` | TLS begun as a client on a connection that has spoken plain TCP so far, the way PostgreSQL's `SSLRequest` and SMTP's `STARTTLS` do it. The server's certificate is checked against `host`, and the other settings are those of `connect_tls`. It gives the encrypted connection; `conn` itself is closed from then on, also when TLS fails to start, so nothing is sent in the clear by mistake. `key` takes a secret, as in `connect_tls` |
| `conn.accept_tls(cert, key, protocols: [String] = [], clients: String = "") -> Connection ! NetError` | The server's side of the same: TLS begun on a connection the server accepted, with the settings of `listen_tls`; `key` takes a secret |
| `conn.peer_certificate() -> Bytes?` | The other side's TLS certificate as DER: the server's on a client connection, a client's (mutual TLS) on a server one, over TLS or QUIC; `none` without TLS. For channel binding, such as SCRAM's `tls-server-end-point`, which hashes it |
| `conn.client_cert() -> ClientCert?` | With mutual TLS (`clients:` on `listen_tls` or `listen_quic`), the names on the certificate the client showed: `ClientCert(common_name:, dns:, uris:)`, from its subject and its subject-alternative names (a SPIFFE id such as `spiffe://shop/orders` is a URI); `none` otherwise ([decision 0099](../../decisions/0099-client-certificate-names.md)) |
| `conn.close()` | Closes the connection (or stops listening). A connection or listener is also closed when its last holder lets it go (6.1), so one a function opens and doesn't return is closed when the function ends |
| `net.bind(address) -> UdpSocket ! NetError` | A UDP socket at `address` |
| `sock.send(data, to) ! NetError` | Sends `data` (`Bytes`) as one datagram to the address `to` |
| `sock.receive() -> Datagram ! NetError` | Waits for the next datagram: `Datagram(data: Bytes, from: String)`, with the sender's address |
| `sock.address()`, `sock.close()` | As for a listener |
| `sock.send_all(datagrams: [Datagram])`, `sock.receive_some() -> [Datagram]` | Many datagrams at a time ([below](#datagrams-in-batches)) |

Waiting is waiting in the sense of 9.7: while a task waits for the network, other tasks run, and a cancelled task stops there (9.6). Every wait except `accept`, `accept_stream`, `receive` and `receive_some` has a deadline, 30 seconds, so a server that stops answering can't hang the program: then the call fails with `TimedOut`. Copies of a `Listener`, `Connection` or `UdpSocket` share it, like `Shared` (6.2). So one task may read a connection while another writes to it: a write waiting for room doesn't hold up the read, nor the other way round. Using one needs `Net`, like `net.connect`.

A TLS listener's `accept` also runs the handshake, within the same deadline: a client that doesn't finish it is dropped, and `accept` waits for the next one. Handshakes go on side by side, so a slow or silent client holds up neither the other clients nor the program's other tasks.

`.timeout(d)` (9.6) sets a wait's deadline to `d` instead: on `accept`, `read`, `write`, `send`, `receive`, `send_all`, `receive_some`, `read_stream`, `write_stream`, `accept_stream`, `start_tls`, `accept_tls`, `net.connect`, `net.connect_tls` and `net.connect_quic`. When `d` passes, the call fails with `TimedOut`; a `write` may have sent part of its data by then.

```kavach
const data = try conn.read().timeout(5.seconds)
const reply = try sock.receive().timeout(200.ms)
```

```kavach
use std.net

fn echo_once(listener: Listener) ! NetError uses Net {
    const conn = try listener.accept()
    while true {
        const data = (try conn.read()) ?? break   // none: the client closed
        try conn.write(data)
    }
}
```

UDP carries each datagram on its own: it may get lost, come twice, or come out of order, and a large one may be cut down (at most 64 KB is read).

QUIC (RFC 9000) carries many streams in one encrypted connection over UDP, each delivered in order, with no stream waiting for another's lost packets. It is what HTTP/3 runs on (14.11). TLS 1.3 is part of it, checked like `connect_tls` ([decision 0022](../../decisions/0022-http2-and-http3.md)).

| Function or method | Gives |
|---|---|
| `net.connect_quic(address, protocols: [String], roots: String = "", cert: String = "", key: String = "") -> Connection ! NetError` | A QUIC connection to `address`, offering `protocols` (ALPN, such as `["h3"]`); `conn.protocol()` tells which one the server chose. The server's certificate is checked as `connect_tls` checks it, against the built-in roots and the PEM certificates in `roots`, or the system's store with `roots: "system"`. With `cert` and `key` (PEM; `key` takes a secret), the client proves who it is to a server that asks (mutual TLS), as with `connect_tls` |
| `net.listen_quic(address, cert, key, protocols: [String] = [], clients: String = "") -> Listener ! NetError` | Listens for QUIC connections on a UDP port, proving the server's identity with `cert` and `key` as `listen_tls` does (`key` takes a secret); it chooses the first of `protocols` a client offers. With `clients` (PEM certificates), every client must present a certificate signed by one of them (mutual TLS), as with `listen_tls`; a client without one fails its handshake and is never accepted. `listener.accept()` gives each connection once its handshake is done |
| `conn.open_stream(two_way: Bool) -> Int ! NetError` | Opens a stream, two-way or only for sending, and gives its number; waits while the other side allows no more |
| `conn.accept_stream() -> Int? ! NetError` | Waits for the next two-way stream the other side opens and gives its number, or `none` once the connection has ended |
| `conn.write_stream(stream, data, done: Bool) ! NetError` | Sends all of `data` on the stream; `done` ends the stream's sending side |
| `conn.read_stream(stream) -> Bytes? ! NetError` | Waits for data on a two-way stream: the bytes that came, or `none` once the other side has ended its side |

`read` and `write` fail on a QUIC connection, and the stream methods on a TCP one. Streams only for sending that the other side opens are not read. A stream ended on both sides is forgotten: a read on it after its `none` fails. A QUIC listener's connections share its UDP socket; closing the listener refuses new clients and leaves the accepted connections open.

```kavach
const conn = try net.connect_quic("cloudflare-quic.com:443", ["h3"])
const s = try conn.open_stream(true)
try conn.write_stream(s, request, true)
const reply = try conn.read_stream(s)

// The server's side.
const listener = try net.listen_quic("0.0.0.0:4433", cert, key, protocols: ["h3"])
const client = try listener.accept()
const stream = (try client.accept_stream()) ?? return
const request = try client.read_stream(stream)
```

A failed network operation returns a `NetError`, from `std.net`:

```kavach
pub type NetError = Refused(address: String) | TimedOut(address: String) | Failed(address: String, reason: String) | Denied(address: String)
```

**A name with several addresses.** `net.connect`, `net.connect_tls` and `net.connect_quic`, and an HTTP or gRPC call over them, try the addresses in the order the system gives them, and use the first that connects. When one fails, or hasn't answered within 250 ms, the next begins beside it (RFC 8305), so an address that is slow to refuse doesn't hold up one that works: on Windows `localhost` is `::1` and then `127.0.0.1`, and a server listening only on `127.0.0.1` is reached in about 250 ms.

**A port nobody listens on.** `net.connect` or `net.connect_tls` to such a port fails with `Refused(address)`, and so does an HTTP or gRPC call that connects there. On Linux and macOS the answer comes at once. On Windows it takes about 2 seconds: when the other side refuses, Windows tries twice more before it gives up, and Kavach waits for the system's answer. With a name of several addresses, the call fails when all of them have. With `.timeout(d)` shorter than that, the call fails with `TimedOut` instead of `Refused`.

```kavach
// Windows: about 2 s, then Refused. With 500 ms: TimedOut after 500 ms.
const conn = try net.connect("127.0.0.1:9000").timeout(500.ms)
```

`Denied` is an address that a `uses Net(host:, port:)` around the call doesn't allow (8.1); nothing was sent.

## Socket options

Four settings tune a socket ([decision 0167](../../decisions/0167-socket-options.md)). For everything else, the system's defaults hold.

| Function or method | Gives |
|---|---|
| `conn.set_no_delay(on: Bool)` | Whether each `write` goes out at once (`true`, the default) or a small one may wait to join the next |
| `net.set_keepalive(conn, idle: Duration, interval: Duration, count: Int) ! NetError` | TCP keepalive on `conn`: after `idle` with nothing received, the system sends a probe every `interval`, and drops the connection after `count` probes with no answer |
| `net.listen(address, reuse_port: true)` | A listener that shares its address with other listeners that asked for the same |
| `sock.join_multicast(group) ! NetError` | The UDP socket receives the datagrams sent to the multicast group `group` |
| `sock.leave_multicast(group) ! NetError` | It stops receiving them; for a group it isn't in, nothing happens |

**Each write goes out at once.** Every TCP connection starts with the system's delay for small writes (Nagle's algorithm) turned off, as in Go: those `net.connect` and `net.connect_tls` make, those a listener accepts, and so those `http.serve` answers on. A request or an answer is sent when it is written, not 40 ms later. A program that writes many tiny pieces and would rather send fewer packets turns the delay back on; `set_no_delay(true)` turns it off again. It does nothing on a QUIC connection or a Unix socket, which have no TCP under them, or on a closed one.

```kavach
const conn = try net.connect("127.0.0.1:9000")
conn.set_no_delay(false)    // the system may now join small writes
```

**One write at a time.** Several tasks may write on one connection. Each `write` goes out whole: one that starts while another waits for room goes after it, so their bytes never mix. A write that is cancelled, or times out, may have sent a part of its bytes, and the next one goes on from there.

```kavach
const first = spawn conn.write(big_frame)
try conn.write(small_frame)    // never inside big_frame
```

**Seeing a lost peer early.** A TCP connection whose other side is gone, such as a server that lost power or a NAT path a router forgot, looks idle, not broken: a pooled connection fails only when it is next used, and the system may wait hours before it gives up on its own. With keepalive on, the system checks the path itself. When nothing has come for `idle`, it sends a probe every `interval`; after `count` probes with no answer, it drops the connection, and its next `read` or `write` fails. A live peer answers the probes, and the program never sees them.

- `idle` and `interval` count in whole seconds, rounded up, from 1 second to 32,767 seconds (about 9 hours); `count` goes from 1 to 127. Other values fail with `Failed(address, reason)` before the system is asked (for a maintainer's review: these are Linux's limits, the narrowest of the three systems).
- It works on every TCP connection, made or accepted, plain or TLS. On a QUIC connection, which has keep-alive of its own, and on a closed one, it does nothing. On a Unix socket ([below](#unix-sockets)), which has no TCP under it, it fails with `Failed`.
- Keepalive is off until it is set, as is the system's default. Setting it again changes the three values; there is no call to turn it off again. It is a function of `std.net`, not a method of `Connection`, because it is written in Kavach, and a built-in type can't be given methods there yet (both for a maintainer's review).

```kavach
const conn = try net.connect("db.internal:5432")
try net.set_keepalive(conn, 30.seconds, 10.seconds, 3)   // silent for 60 s: dropped
```

**Sharing a port.** With `reuse_port: true`, several listeners, each asking for it, may listen at the same address. On Linux the system spreads new connections across them, so a server can give each core its own listener and its own `accept` loop. macOS lets them share the address but doesn't promise to spread the connections. On Windows, `listen` with `reuse_port: true` fails with `Failed(address, reason)`: Windows has no such option, and its nearest one lets a second listener take the port while one of them gets every connection, so a server would seem to run on every core and use one.

```kavach
const first = try net.listen("0.0.0.0:8080", reuse_port: true)
const second = try net.listen("0.0.0.0:8080", reuse_port: true)   // Linux, macOS
```

**Multicast groups.** `group` is an IPv4 multicast address (`224.0.0.0` to `239.255.255.255`) or an IPv6 one (`ff00::/8`), without a port; the group is joined on the system's default network interface. A text that is no such address fails with `Failed(address: group, reason: "not a multicast group")`, before the system is asked. An IPv4 group needs a socket bound to an IPv4 address, an IPv6 group an IPv6 one; another fails with `Failed`, whose reason says which address to bind (for a maintainer's review). A socket receives a group's datagrams sent to its own port, so bind it at that port on every address (`"0.0.0.0:5000"`). Sending to a group is a plain `send` to the group's address and port; datagrams sent from this machine come back to its own members too. Closing the socket leaves its groups.

```kavach
const sock = try net.bind("0.0.0.0:5000")
try sock.join_multicast("239.1.2.3")
const d = try sock.receive()            // sent to 239.1.2.3:5000
try sock.leave_multicast("239.1.2.3")
```

## The system's certificates

With `roots: "system"`, a client checks the server's certificate against the certificates the operating system trusts, instead of the roots built into Kavach ([decision 0180](../../decisions/0180-system-certificate-roots.md)). It works on `net.connect_tls`, `conn.start_tls` and `net.connect_quic`. A company that installs its own certificate authority on its machines, or a proxy that looks inside traffic, is then trusted without the program carrying its certificate.

```kavach
// Trusts what this machine trusts, such as the company's own authority.
const conn = try net.connect_tls("intranet.shop:443", roots: "system")
```

It is opt-in. Without it, a program checks certificates the same way on every machine, whatever the machine has installed.

- **Where the store is.** On Windows, the current user's trusted root certificates, which include the machine's. On macOS, the trust settings of the user, the administrator and the system. On Linux and other Unix systems, the file and folder of certificates that OpenSSL uses, such as `/etc/ssl/certs`.
- **`SSL_CERT_FILE` and `SSL_CERT_DIR`.** When either is set, the certificates come from that PEM file or those folders instead of the system's store, as with OpenSSL.
- **Read once.** The store is read the first time a connection asks for it, then kept for the rest of the program. A read that failed is tried again by the next connection.
- **A store that can't be used.** When the store can't be read, or holds no certificate TLS can use, the call fails with `Failed(address, reason)`, and `reason` starts with `roots:`; nothing is sent. Certificates in the store that can't be read are skipped.
- **The whole text.** `"system"` is the whole value of `roots`: the system's store and PEM certificates are not combined.

## IP addresses and networks

Nothing here needs `Net`: reading an address sends nothing. `IpAddress` holds an IPv4 or IPv6 address, and `Cidr` a network: an address, and how many of its first bits name the network (its prefix). They are what PostgreSQL's `inet` and `cidr` hold, and what a server checks a client's address against an allow-list with.

| Function or method | Gives |
|---|---|
| `net.parse_ip(text) -> IpAddress ! NetError` | The address `text` writes: IPv4 as four numbers (`192.0.2.7`), IPv6 as RFC 4291 writes it (`2001:db8::7`, `::ffff:192.0.2.7`) |
| `net.parse_cidr(text) -> Cidr ! NetError` | The network `text` writes: an address, `/`, and the prefix's length in bits (`10.0.0.0/8`, `2001:db8::/32`). An address alone is a network of that one address (`/32` or `/128`) |
| `network.contains(ip) -> Bool` | Whether the address `ip` is in `network`: its first `prefix` bits are the network's |
| `ip.display()`, `network.display()` | Its text, as `print` and templates write it |

- Text that is no address, or a prefix longer than its address (`/33` for IPv4), fails with `Failed(address: text, reason)`. Leading zeros in IPv4 (`010.0.0.1`), which some systems read as octal, and zones (`fe80::1%eth0`) are refused.
- Written back, IPv4 is four numbers, and IPv6 is RFC 5952's short form: lowercase, without leading zeros, with the longest run of zero groups as `::`. `2001:DB8:0:0::1` is written `2001:db8::1`.
- A network keeps its address as written, as PostgreSQL's `inet` does: `192.0.2.7/24` is that address, in the network `192.0.2.0/24`. `contains` compares only the first `prefix` bits.
- IPv4 and IPv6 are different families: an IPv4 network contains no IPv6 address, not even one that carries an IPv4 address (`::ffff:10.0.0.1`), as in Go (for a maintainer's review).
- `IpAddress` has the fields `version` (4 or 6) and `w0` to `w3`, the address's 128 bits, 32 at a time, the first in `w0` (IPv4 is in `w3`, the others 0). `Cidr` has the fields `address` and `prefix`. Two are equal when their fields are.
- In JSON (2.12) both are text, as `display` writes them (`"192.0.2.7"`, `"10.0.0.0/8"`), and decoding reads text as `parse_ip` and `parse_cidr` do; other text is a `Mismatch`.

```kavach
const allowed = [try net.parse_cidr("10.0.0.0/8"), try net.parse_cidr("2001:db8::/32")]
const client = try net.parse_ip("10.1.2.3")
print(allowed.any(n => n.contains(client)))       // true
print(try net.parse_ip("2001:0DB8:0000::0001"))     // 2001:db8::1
```

`std.net`'s own addresses, such as `conn.peer()` and `listener.address()`, stay text with a port (`203.0.113.7:51234`).

## Unix sockets

A Unix socket connects two programs on one machine, named by a path in the file system instead of a host and a port. PostgreSQL listens on one (`/var/run/postgresql/.s.PGSQL.5432`), and so does D-Bus. Its connections are `Connection`s, as TCP's are: `read`, `write`, `close`, `.timeout(d)` and `start_tls` work the same.

| Function or method | Gives |
|---|---|
| `net.connect_unix(path) -> Connection ! NetError` | A connection to the Unix socket at `path` |
| `net.listen_unix(path) -> Listener ! NetError` | Listens at `path`, making the socket file there; `accept` gives each connection |
| `conn.peer_user() -> Int?` | On Linux, the user id of the program on the other side of a Unix socket, as the system recorded it when they connected; `none` on other systems and on TCP |

- **Paths.** `path` is a file path, absolute or relative to the working folder, of at most about 100 bytes (the system's limit: 107 on Linux and Windows, 103 on macOS); a longer one fails with `Failed(address: path, reason)`. `listener.address()` and `conn.peer()` give the path, on both sides, as the program that connects has no path of its own (for a maintainer's review).
- **Nobody listening.** `connect_unix` fails with `Refused` when nobody listens at `path`, whether a socket file a program left behind is there or no file at all.
- **The socket file.** `listen_unix` fails with `Failed` when a file is already at `path`, even a socket file a program left behind when it stopped; remove it first (`fs.remove`, 14.3). Closing the listener, or its last holder letting it go (6.1), removes the socket file.
- **Who connected.** `peer_user` is what PostgreSQL's `peer` sign-in trusts: the system's word, which the program on the other side can't change ([decision 0188](../../decisions/0188-peer-credentials-through-rustix.md)). On macOS and Windows it is `none` for now (for a maintainer's review).
- **Windows.** Windows 10 and later has Unix sockets too: the same calls work there, and the socket file is removed the same way.
- **Capabilities.** Unix sockets need `Net`, as TCP does. A `uses Net(host:, port:)` names hosts and ports, which a Unix socket has none of: under one, both calls fail with `Denied`.
- Passing open files to the other program over a Unix socket (`SCM_RIGHTS`) isn't possible yet.

```kavach
const db = try net.connect_unix("/var/run/postgresql/.s.PGSQL.5432")

const listener = try net.listen_unix("app.sock")
const client = try listener.accept()
print(client.peer_user())   // 1000 on Linux, none elsewhere
```

## Datagrams in batches

A game server or a relay sends and receives thousands of datagrams a second. One system call for each costs more than the datagrams themselves. These two methods carry many at a time ([decision 0209](../../decisions/0209-udp-in-batches.md)).

| Method | Gives |
|---|---|
| `sock.send_all(datagrams: [Datagram]) ! NetError` | Sends each datagram, in order, as one datagram to the address in its `from` |
| `sock.receive_some() -> [Datagram] ! NetError` | Waits for at least one datagram, then gives every one already waiting, up to 64, in the order they came |

- **Where each goes.** For `send_all`, a `Datagram`'s `from` is the address it is sent to: one batch may go to many addresses (for a maintainer's review: the field keeps its name, so a datagram received can be answered by changing only its `data`).
- **Checked first.** Every address is checked against `uses Net(host:, port:)` (8.1) and looked up before any datagram is sent. One that isn't allowed fails with `Denied`, one that can't be found with `Failed`, and then nothing was sent.
- **Partly sent.** When the socket has no room for more, `send_all` waits, as `send` does. When it fails or times out on the way, the datagrams before the one that failed were sent.
- **Waiting.** `receive_some` waits like `receive`: for as long as it takes, unless `.timeout(d)` says otherwise. `send_all` has the usual 30-second deadline. An empty list sends nothing and doesn't wait.
- **The same datagrams.** A batch carries exactly what `send` and `receive` one at a time would: each datagram whole, with its own address, and the same losses, copies and reordering UDP always has. Only the number of system calls changes: where the system can carry several datagrams in one call, a batch uses it (decision 0209 says which, on each system).

```kavach
// A relay: everything that came, sent on to the other side.
const got = try sock.receive_some()
try sock.send_all(got.map(d => Datagram(data: d.data, from: peer_of(d.from))))
```
