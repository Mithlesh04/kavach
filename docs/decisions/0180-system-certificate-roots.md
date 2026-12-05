# 0180. TLS can trust the system's certificate store, when asked

- **Status:** Accepted (a maintainer chose 2026-12-06)
- **Date:** 2026-12-06
- **Changes:** spec [14.10](../spec/14-standard-library/10-net.md#the-systems-certificates); adds to [0021](0021-tls-through-rustls.md), which kept this as a later option

## Context

A TLS client in Kavach checks the server's certificate against Mozilla's root certificates, built in from `webpki-roots` ([decision 0021](0021-tls-through-rustls.md)), and against PEM certificates the program passes in `roots`. A program checks the same way on every machine.

Some machines trust more than Mozilla's list:

- A company runs its own certificate authority for internal services, and installs it on every company machine.
- A company proxy looks inside HTTPS traffic, with a certificate the company's machines trust.
- An administrator removes a root they no longer trust.

Today such a program must carry the company's certificate itself and pass it in `roots`. Other tools on the same machine (browsers, `curl`, Go programs) just follow the machine's settings. Decision 0021 kept "the operating system's root certificates" as a later option. A maintainer chose (2026-12-06) to add it now, opt-in.

## Decision

1. **`roots: "system"`** on `net.connect_tls`, `conn.start_tls` and `net.connect_quic` checks the server against the system's certificate store **instead of** the built-in roots (spec 14.10). It reuses the existing `roots` parameter, so there is no new parameter or type. PEM text always starts with `-----BEGIN`, so the word `"system"` can't be mistaken for certificates.
2. **Opt-in.** Without it, nothing changes: the built-in roots, the same on every machine.
3. **Through the `rustls-native-certs` crate** (0.8), from the rustls project. It reads the store and gives the certificates to rustls, which checks them as it checks the built-in ones:
   - **Windows:** the current user's `ROOT` store, through `schannel`; it includes the machine's roots. Only certificates allowed for server authentication, and not expired, are taken.
   - **macOS:** the trust settings of the user, the administrator and the system, through `security-framework`.
   - **Linux and other Unix systems:** the bundle file and the folder OpenSSL would use, found by `openssl-probe` (such as `/etc/ssl/certs/ca-certificates.crt` and `/etc/ssl/certs`).
   - **Everywhere:** when `SSL_CERT_FILE` or `SSL_CERT_DIR` is set, the certificates come from there instead, as OpenSSL does. Tests use this to stand in for the store.
4. **Read once.** The store is read the first time a program asks for it and kept for the rest of the run. A failed read is tried again next time.
5. **Errors.** A store that can't be read, or holds no certificate rustls can use, fails the call with `NetError.Failed`, the reason starting with `roots:`. Certificates that can't be read are skipped, as long as one is left.
6. **Licence.** `rustls-native-certs` is `Apache-2.0 OR ISC OR MIT`; what it uses is `MIT OR Apache-2.0` (`openssl-probe`, `security-framework`, `rustls-pki-types`) or `MIT` (`schannel`). All fit Kavach's `Apache-2.0 OR MIT`. It is a dependency of `runtime/net` only, under the `sockets` feature, so the browser playground (decision 0170) doesn't carry it.

## Consequences

- A program inside a company, or behind a proxy, trusts what its machine trusts, with one word.
- A program that uses it checks differently on each machine. That is the point, and why it is opt-in.
- A container without certificates installed fails with a clear `roots:` reason, instead of trusting nothing in silence.
- Reading the store reads files on Linux, but needs no `Fs` capability: it is part of setting up the connection, which `Net` already allows.
- Executables grow a little (the store readers). Each system's reader is built only for that system.
- Revocation is not checked, as with the built-in roots.

## Alternatives considered

- **The system's store added to the built-in roots:** a root an administrator removed would still be trusted. Rejected: following the machine means following it fully.
- **`roots: "system"` combined with PEM certificates:** needs a list or a second parameter. Rejected until someone needs it; the company's certificate can be installed in the store, or passed alone in `roots`.
- **`rustls-platform-verifier`:** asks the system's own verifier (SChannel, Secure Transport, Android's), which also checks revocation and enterprise policy. But the check then runs differently on each system, outside rustls, and on Linux it falls back to the same files. Possible later, behind the same `"system"`.
- **A separate parameter (`system_roots: Bool`) or a new type for `roots`:** more to learn and to keep in sync across `connect_tls`, `start_tls` and `connect_quic`. Rejected for the smallest form.
- **Reading the store on every connection:** costs a few milliseconds each time on some systems. Rejected; reading once is enough for a program's run.
