# std.net.Connection.accept_tls

`conn.accept_tls(cert, key, protocols: [String] = [], clients: String = "") -> Connection ! NetError` is the server's side of `start_tls`: TLS begun on a connection the server accepted, with the settings of `listen_tls`. `key` takes a secret. `.timeout(d)` sets its deadline. See [spec 14.10](../../../../docs/spec/14-standard-library/10-net.md).

An upgrade that succeeds needs a certificate and its key; the spec gives none a case could use, so the positive cases are not written.

| Case | Category | Check | About |
|---|---|---|---|
| n/a | basic | | needs a certificate and its key (see above) |
| n/a | forms | | needs an upgrade that succeeds (see above) |
| n/a | layout | | made by the tool from the other cases |
| n/a | inputs | | needs an upgrade that succeeds (see above) |
| n/a | types | | needs an upgrade that succeeds (see above) |
| n/a | nest | | needs an upgrade that succeeds (see above) |
| n/a | chain | | needs an upgrade that succeeds (see above) |
| n/a | places | | needs an upgrade that succeeds (see above) |
| n/a | mix | | needs an upgrade that succeeds (see above) |
| n/a | edges | | needs an upgrade that succeeds (see above) |
| [fails-empty-certificate-and-key](fails-empty-certificate-and-key.kav) | fails | failure | empty text for the certificate and the key |
| [conformance: tls-upgrades-that-fail-are-errors](../../../conformance/14-standard-library/tls-upgrades-that-fail-are-errors.kav) | fails | conformance | text that isn't a certificate |
| [misuse-key-left-out](misuse-key-left-out.kav) | misuse | negative | no key |
| [misuse-clients-as-a-list](misuse-clients-as-a-list.kav) | misuse | negative | a list for `clients` |
| n/a | recipes | | needs an upgrade that succeeds (see above) |
| [stages-secret-as-the-certificate](stages-secret-as-the-certificate.kav) | stages | negative | a secret as the certificate is refused at check |
