# std.base64.decode

`base64.decode(text: String, url: Bool = false) -> Bytes ! Base64Error`: the bytes `text` encodes, read strictly: padding may be left out, but when it is there it must be right. Spec [14.20](../../../../docs/spec/14-standard-library/20-base64.md).

Conformance: [base64-encodes-and-decodes](../../../conformance/14-standard-library/base64-encodes-and-decodes.kav), [base64-round-trips-every-byte](../../../conformance/14-standard-library/base64-round-trips-every-byte.kav), [base64-padding-may-be-left-out](../../../conformance/14-standard-library/base64-padding-may-be-left-out.kav), [base64-lengths-no-encoding-gives-are-refused](../../../conformance/14-standard-library/base64-lengths-no-encoding-gives-are-refused.kav), [base64-alphabets-are-not-mixed](../../../conformance/14-standard-library/base64-alphabets-are-not-mixed.kav): every `Base64Error` variant.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-padded](basic-padded.kav) | basic | positive | decode reads base64 text back into bytes. |
| [forms-named-arguments](forms-named-arguments.kav) | forms | positive | decode gives the same bytes with its text passed by position and by name. |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs-parameters](inputs-parameters.kav) | inputs | positive | decode takes the text and the alphabet from parameters. |
| n/a | types | | takes a `String` and gives `Bytes` (14.20); it has no type parameter |
| [nest-in-if-let](nest-in-if-let.kav) | nest | positive | decode, with catch, is nested in the expression an if let takes apart. |
| [chain-then-to-list](chain-then-to-list.kav) | chain | positive | to_list works on what decode gives. |
| [places-in-a-lambda](places-in-a-lambda.kav) | places | positive | decode, with catch, runs inside a map's lambda. |
| [mix-in-a-record](mix-in-a-record.kav) | mix | positive | A record's Bytes field holds what decode gives, and prints as hexadecimal inside the record. |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | one row per case; each row says what it shows |
| [misuse-without-try](misuse-without-try.kav) | misuse | negative | decode can fail, so its error is handled with try, catch or match. |
| [fails-reasons-by-error](fails-reasons-by-error.kav) | fails | failure | Each Base64Error is matched to give the reason a token was refused. |
| [fails-several-faults.cases.toml](fails-several-faults.cases.toml) | fails | failure, 3 rows | Text with several faults gives the first error in the spec's order. |
| [recipes-read-a-token](recipes-read-a-token.kav) | recipes | positive | Read the middle part of a JWT-like token, URL-safe base64 without padding. |
| [recipes-a-signed-cookie](recipes-a-signed-cookie.kav) | recipes | positive | a cookie's HMAC decoded and compared; a bad character named |
| [recipes-a-pem-block](recipes-a-pem-block.kav) | recipes | positive | the body of a PEM-style block, marker lines dropped |
| n/a | stages | | 14.20 doesn't say literal text is checked while compiling, so literal text and text from outside fail the same way, as a `Base64Error` value (open question) |
