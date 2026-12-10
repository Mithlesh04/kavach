# std.net.parse_cidr

`net.parse_cidr(text) -> Cidr ! NetError` reads a network: an address, `/`, and the prefix's length in bits (`10.0.0.0/8`, `2001:db8::/32`). An address alone is a network of that one address. `network.contains(ip)` says whether `ip`'s first `prefix` bits are the network's; IPv4 and IPv6 never match each other. Text that is no network fails with `Failed(address: text, reason)`. See [spec 14.10](../../../../docs/spec/14-standard-library/10-net.md#ip-addresses-and-networks).

No case needs the network.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-a-network-contains-an-address](basic-a-network-contains-an-address.kav) | basic | positive | an office network and one of its addresses |
| n/a | forms | | one way to call it |
| n/a | layout | | made by the tool from the other cases |
| n/a | inputs | | the text is taken as `parse_ip` takes it, shown in [parse-ip](../parse-ip/README.md) |
| [types-address-and-prefix](types-address-and-prefix.kav) | types | positive | the fields `address` and `prefix` |
| [nest-contains-in-one-expression](nest-contains-in-one-expression.kav) | nest | positive | a network made in place and asked at once |
| [chain-address-then-display](chain-address-then-display.kav) | chain | positive | the `address` field, then `display` |
| n/a | places | | the same as any call that can fail, shown in [parse-ip](../parse-ip/README.md) |
| [mix-with-other-features.cases.toml](mix-with-other-features.cases.toml) | mix | positive, 5 rows | a module constant made with `catch`, records found with `if let`, the keys of a dict of counts, a frozen list with `any`, a union variant matched with a guard |
| [edges-prefix-bounds.cases.toml](edges-prefix-bounds.cases.toml) | edges | positive, 9 rows | `/0`, `/32`, `/128`, the last address and one past it, the other family |
| [edges-shown-as-written.cases.toml](edges-shown-as-written.cases.toml) | edges | positive, 4 rows | how a network prints |
| [fails-not-a-network.cases.toml](fails-not-a-network.cases.toml) | fails | failure, 7 rows | text that is no network fails with `Failed` naming it |
| [conformance: net-ip-addresses-and-networks](../../../conformance/14-standard-library/net-ip-addresses-and-networks.kav) | fails | conformance | `/33` and a missing prefix |
| [misuse-without-try](misuse-without-try.kav) | misuse | negative | the error left unhandled |
| [misuse-contains-takes-an-address](misuse-contains-takes-an-address.kav) | misuse | negative | text given to `contains` |
| [recipes-first-matching-firewall-rule](recipes-first-matching-firewall-rule.kav) | recipes | positive | the first rule that holds a client |
| [recipes-count-clients-by-network](recipes-count-clients-by-network.kav) | recipes | positive | clients counted per network in a dict |
| [recipes-an-allow-list-from-json](recipes-an-allow-list-from-json.kav) | recipes | positive | networks read from JSON; a bad one refuses the list |
| n/a | stages | | no stage changes the result: the text is read while the program runs, written in the code or not |
