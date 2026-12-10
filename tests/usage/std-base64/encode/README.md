# std.base64.encode

`base64.encode(data: Bytes, url: Bool = false, pad: Bool = true) -> String`: `data` as base64 text (RFC 4648), URL-safe when `url`, with `=` padding when `pad`. Spec [14.20](../../../../docs/spec/14-standard-library/20-base64.md).

Conformance: [base64-encodes-and-decodes](../../../conformance/14-standard-library/base64-encodes-and-decodes.kav), [base64-round-trips-every-byte](../../../conformance/14-standard-library/base64-round-trips-every-byte.kav).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-padded](basic-padded.kav) | basic | positive | encode writes bytes as base64 text, padded with =. |
| [forms-named-arguments](forms-named-arguments.kav) | forms | positive | encode gives the same text with its defaults left out and with every argument written by name. |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs-parameter-flags](inputs-parameter-flags.kav) | inputs | positive | encode takes url and pad from a parameter: the URL-safe alphabet uses - and _. |
| [types-fixed-length-bytes](types-fixed-length-bytes.kav) | types | positive | encode takes a Bytes<len: n> where Bytes are expected. |
| [nest-in-a-template](nest-in-a-template.kav) | nest | positive | encode is called inside a template, to make a Basic sign-in header. |
| [chain-then-decode](chain-then-decode.kav) | chain | positive | decode reads back what encode wrote. |
| [places-in-a-lambda](places-in-a-lambda.kav) | places | positive | encode runs inside a map's lambda. |
| [mix-in-a-record](mix-in-a-record.kav) | mix | positive | A record's field holds the text encode gives, and prints quoted inside the record. |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 7 rows | one row per case; each row says what it shows |
| [misuse-text-argument](misuse-text-argument.kav) | misuse | negative | encode takes Bytes: text is turned into bytes first. |
| n/a | fails | | can't fail: every `Bytes` value has a base64 text (14.20) |
| [recipes-data-url](recipes-data-url.kav) | recipes | positive | Make a data URL that carries a short text inside a link. |
| [recipes-basic-auth-header](recipes-basic-auth-header.kav) | recipes | positive | a Basic Authorization header, read back by the server |
| [recipes-a-compressed-cart-cookie](recipes-a-compressed-cart-cookie.kav) | recipes | positive | a cart as JSON, gzip and URL-safe base64 in a cookie |
| n/a | stages | | 14.20 doesn't say literal text is checked while compiling, so literal text and text from outside fail the same way, as a `Base64Error` value (open question) |
