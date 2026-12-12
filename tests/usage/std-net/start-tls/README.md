# std.net.Connection.start_tls

`conn.start_tls(host, protocols: [String] = [], roots: String = "", cert: String = "", key: String = "") -> Connection ! NetError` begins TLS as a client on a connection that has spoken plain TCP so far, as PostgreSQL's `SSLRequest` and SMTP's `STARTTLS` do. The server's certificate is checked against `host`; the other settings are those of `connect_tls`, and `key` takes a secret. It gives the encrypted connection, and `conn` itself is closed from then on. `.timeout(d)` sets its deadline. See [spec 14.10](../../../../docs/spec/14-standard-library/10-net.md).

An upgrade that succeeds needs a server with a certificate the client trusts; the spec gives none a case could use, so the positive cases are not written.

| Case | Category | Check | About |
|---|---|---|---|
| n/a | basic | | needs a TLS server with a certificate (see above) |
| n/a | forms | | needs an upgrade that succeeds (see above) |
| n/a | layout | | made by the tool from the other cases |
| n/a | inputs | | needs an upgrade that succeeds (see above) |
| n/a | types | | needs an upgrade that succeeds (see above) |
| n/a | nest | | needs an upgrade that succeeds (see above) |
| n/a | chain | | needs an upgrade that succeeds (see above) |
| n/a | places | | needs an upgrade that succeeds (see above) |
| n/a | mix | | needs an upgrade that succeeds (see above) |
| n/a | edges | | needs an upgrade that succeeds (see above) |
| [fails-a-server-that-speaks-plain-text](fails-a-server-that-speaks-plain-text.kav) | fails | failure | the server answers in plain text |
| [fails-a-silent-server-times-out](fails-a-silent-server-times-out.kav) | fails | failure | `TimedOut` after `.timeout(300.ms)` |
| [conformance: tls-upgrades-that-fail-are-errors](../../../conformance/14-standard-library/tls-upgrades-that-fail-are-errors.kav) | fails | conformance | a server whose own upgrade failed |
| [misuse-the-host-left-out](misuse-the-host-left-out.kav) | misuse | negative | no host to check the certificate against |
| [misuse-protocols-as-text](misuse-protocols-as-text.kav) | misuse | negative | one protocol as text instead of a list |
| n/a | recipes | | needs an upgrade that succeeds (see above) |
| [stages-secret-key-passes-check](stages-secret-key-passes-check.kav) | stages | positive | a key read with `env` needs no `reveal` |
