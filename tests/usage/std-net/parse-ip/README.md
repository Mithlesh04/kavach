# std.net.parse_ip

`net.parse_ip(text) -> IpAddress ! NetError` reads an IPv4 address (`192.0.2.7`) or an IPv6 one (`2001:db8::7`), and prints it back as four numbers or in RFC 5952's short form. Text that is no address fails with `Failed(address: text, reason)`. See [spec 14.10](../../../../docs/spec/14-standard-library/10-net.md#ip-addresses-and-networks).

No case needs the network: an address is only text read into a value.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-an-ipv4-address](basic-an-ipv4-address.kav) | basic | positive | read and print an IPv4 address |
| n/a | forms | | one way to call it |
| n/a | layout | | made by the tool from the other cases |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 3 rows | the text as a variable, a peer's host and a template |
| [types-fields-of-an-address.cases.toml](types-fields-of-an-address.cases.toml) | types | positive, 4 rows | `version` and `w0` to `w3` for IPv4, IPv6 and a mapped address |
| [nest-compared-inside-an-if](nest-compared-inside-an-if.kav) | nest | positive | two parsed addresses compared in a condition |
| [chain-short-form-then-upper](chain-short-form-then-upper.kav) | chain | positive | `display`, then `upper` |
| [places-a-helper-that-passes-the-error-on](places-a-helper-that-passes-the-error-on.kav) | places | positive | in a helper that passes its error on |
| [mix-kind-by-version](mix-kind-by-version.kav) | mix | positive | with `match` on `version` |
| [edges-short-forms.cases.toml](edges-short-forms.cases.toml) | edges | positive, 8 rows | all zeros, all ones, runs of zero groups, capitals |
| [conformance: net-ip-addresses-and-networks](../../../conformance/14-standard-library/net-ip-addresses-and-networks.kav) | edges | conformance | short forms, leading zeros and zones refused |
| [fails-not-an-address.cases.toml](fails-not-an-address.cases.toml) | fails | failure, 8 rows | text that is no address fails with `Failed` naming it |
| [misuse-without-try](misuse-without-try.kav) | misuse | negative | the error left unhandled |
| [misuse-a-number-for-the-text](misuse-a-number-for-the-text.kav) | misuse | negative | an `Int` where the text goes |
| [recipes-check-clients-against-an-allow-list](recipes-check-clients-against-an-allow-list.kav) | recipes | positive | clients checked against allowed networks |
| [recipes-count-distinct-clients](recipes-count-distinct-clients.kav) | recipes | positive | one IPv6 address written three ways counted once |
| [recipes-sort-addresses-by-number](recipes-sort-addresses-by-number.kav) | recipes | positive | IPv4 addresses sorted by `w3`, a leading zero skipped |
| [conformance: net-addresses-are-text-in-json](../../../conformance/14-standard-library/net-addresses-are-text-in-json.kav) | mix | conformance | an `IpAddress` in JSON |
| n/a | stages | | no stage changes the result: the text is read while the program runs, written in the code or not |
