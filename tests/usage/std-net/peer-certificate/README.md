# std.net.Connection.peer_certificate

`conn.peer_certificate() -> Bytes?` gives the other side's TLS certificate as DER: the server's on a client connection, a client's (mutual TLS) on a server one, over TLS or QUIC; `none` without TLS. It is for channel binding, such as SCRAM's `tls-server-end-point`. See [spec 14.10](../../../../docs/spec/14-standard-library/10-net.md).

A certificate needs a TLS server the client trusts, which the spec gives no case, so the cases are on plain TCP, where it is `none`.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-none-on-plain-tcp](basic-none-on-plain-tcp.kav) | basic | positive | `none` on a client's plain connection |
| n/a | forms | | one way to call it |
| n/a | layout | | made by the tool from the other cases |
| n/a | inputs | | it takes no arguments |
| n/a | types | | it gives `Bytes?`, shown in the misuse case |
| [nest-length-with-a-default](nest-length-with-a-default.kav) | nest | positive | `?? Bytes([])`, then `len` |
| n/a | chain | | a certificate to chain on needs TLS (see above) |
| [places-the-server-side](places-the-server-side.kav) | places | positive | on a connection a plain listener accepted |
| [mix-clients-in-tasks-waited-in-order.cases.toml](../mix-clients-in-tasks-waited-in-order.cases.toml) | mix | positive, 1 row | three clients in tasks, waited for in the order made, with `for`, `while` and `??`: row `std.net.Connection.peer_certificate` |
| n/a | edges | | the certificate's bytes need TLS (see above) |
| [conformance: net-plain-connections-have-no-tls-details](../../../conformance/14-standard-library/net-plain-connections-have-no-tls-details.kav) | edges | conformance | `none` on both sides of plain TCP |
| n/a | fails | | it never fails: it gives `none` instead |
| [misuse-an-optional-as-bytes](misuse-an-optional-as-bytes.kav) | misuse | negative | the `Bytes?` used as `Bytes` |
| [recipes-choose-channel-binding](recipes-choose-channel-binding.kav) | recipes | positive | SCRAM with channel binding only over TLS |
| [recipes-pin-the-servers-certificate](recipes-pin-the-servers-certificate.kav) | recipes | positive | no password sent without a certificate to pin |
| [recipes-both-sides-of-plain-tcp](recipes-both-sides-of-plain-tcp.kav) | recipes | positive | neither end of plain TCP has a certificate |
| n/a | stages | | no stage changes the result |
