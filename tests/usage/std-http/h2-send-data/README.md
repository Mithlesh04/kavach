# std.http.h2.send_data

`h2.send_data(link, stream, data, end) -> Link ! H2Error` sends `data` (`Bytes`) on `stream`; `end: Bool` ends this side of the stream. A server sends a response's body with it after `h2.send_headers`; flow control is handled, so a large piece waits for the other side's window. It gives the `Link` to use next. See [spec 14.11](../../../../docs/spec/14-standard-library/11-http/README.md).

Each case runs its own HTTP/2 server without TLS on `127.0.0.1:0` and asks it with `h2.request`. A client's `send_data` after `h2.begin` is left out: the spec doesn't say which stream `begin` opens, nor what `pull` gives.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-the-body-in-two-pieces](basic-the-body-in-two-pieces.kav) | basic | positive | two pieces, the last with `end: true` |
| n/a | forms | | one way to call it |
| n/a | layout | | made by the tool from the other cases |
| [inputs-lines-from-a-list](inputs-lines-from-a-list.kav) | inputs | positive | pieces and `end` worked out in a loop |
| n/a | types | | it takes `Bytes` and a `Bool`; text is a misuse case |
| n/a | nest | | it gives the next `Link`, which every case keeps |
| n/a | chain | | each `Link` it gives goes to the next call, in every case |
| n/a | places | | the same as `h2.respond`, in a server loop |
| n/a | mix | | the inputs case uses it in a `for` loop with `if` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | an empty last or first piece, a piece past the first window, Unicode text |
| n/a | fails | | the spec doesn't say what it does on a stream already ended or after the client left |
| [misuse-end-left-out](misuse-end-left-out.kav) | misuse | negative | no `end` |
| [misuse-text-for-the-data](misuse-text-for-the-data.kav) | misuse | negative | text where `Bytes` go |
| [h2-send-headers: recipes-a-csv-export](../h2-send-headers/recipes-a-csv-export.kav) | recipes | positive | rows of a CSV file sent as they are made |
| [recipes-a-json-array-in-pieces](recipes-a-json-array-in-pieces.kav) | recipes | positive | a JSON array sent a reading at a time |
| [recipes-a-file-in-fixed-pieces](recipes-a-file-in-fixed-pieces.kav) | recipes | positive | a payload sent in slices of 8 bytes, the last ending the stream |
| n/a | stages | | no stage changes the result |
