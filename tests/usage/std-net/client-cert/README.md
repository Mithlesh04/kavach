# std.net.Connection.client_cert

`conn.client_cert() -> ClientCert?` gives, with mutual TLS (`clients:` on `listen_tls` or `listen_quic`), the names on the certificate the client showed: `ClientCert(common_name:, dns:, uris:)`, from its subject and its subject-alternative names (a SPIFFE id is a URI); `none` otherwise. See [spec 14.10](../../../../docs/spec/14-standard-library/10-net.md) and [decision 0099](../../../../docs/decisions/0099-client-certificate-names.md).

Mutual TLS needs certificates, which the spec gives no case, so the cases are on plain TCP, where it is `none`.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-none-without-mutual-tls](basic-none-without-mutual-tls.kav) | basic | positive | `none` on a connection a plain listener accepted |
| [forms-read-through-with-a-default](forms-read-through-with-a-default.kav) | forms | positive | `?.common_name ?? "guest"` |
| n/a | layout | | made by the tool from the other cases |
| n/a | inputs | | it takes no arguments |
| n/a | types | | it gives `ClientCert?`, shown in the misuse case |
| n/a | nest | | shown in the forms case, inside `??` |
| n/a | chain | | names to chain on need mutual TLS (see above) |
| [places-the-client-side](places-the-client-side.kav) | places | positive | `none` on the client's own connection |
| [mix-clients-in-tasks-waited-in-order.cases.toml](../mix-clients-in-tasks-waited-in-order.cases.toml) | mix | positive, 1 row | three clients in tasks, waited for in the order made, with `for`, `while` and `??`: row `std.net.Connection.client_cert` |
| n/a | edges | | the names need mutual TLS (see above) |
| [conformance: net-plain-connections-have-no-tls-details](../../../conformance/14-standard-library/net-plain-connections-have-no-tls-details.kav) | edges | conformance | `none` on both sides of plain TCP |
| n/a | fails | | it never fails: it gives `none` instead |
| [misuse-an-optional-as-names](misuse-an-optional-as-names.kav) | misuse | negative | the `ClientCert?` used as a `ClientCert` |
| [recipes-allow-callers-by-spiffe-id](recipes-allow-callers-by-spiffe-id.kav) | recipes | positive | callers let in by SPIFFE id; a plain connection turned away |
| [recipes-label-each-connection](recipes-label-each-connection.kav) | recipes | positive | each connection labelled with its common name, or anonymous |
| [recipes-an-audit-record-per-caller](recipes-an-audit-record-per-caller.kav) | recipes | positive | an audit record with the ids on the certificate, empty on TCP |
| n/a | stages | | no stage changes the result |
