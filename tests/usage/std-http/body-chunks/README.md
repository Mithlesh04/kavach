# std.http.Request.body_chunks

`r.body_chunks() -> Stream<Bytes> ! NetError` gives the pieces of a request's body not read yet as a stream (2.22), and a body read whole as one piece. Streams and `body_chunks` are not built yet, so every case here says `Known-bug: not built (spec 14.11)`. See [spec 14.11](../../../../docs/spec/14-standard-library/11-http/README.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-a-small-body-is-one-piece](basic-a-small-body-is-one-piece.kav) | basic | positive | a small body: one piece |
| n/a | forms, inputs | | it takes no arguments: one way to call it |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| n/a | types | | it gives a `Stream<Bytes>`; it has no type parameter |
| [nest-count-in-a-template](nest-count-in-a-template.kav) | nest | positive | a stream's `count`, with `catch` |
| [chain-then-sum](chain-then-sum.kav) | chain | positive | `.sum` on the stream |
| [places-in-a-lambda-handler](places-in-a-lambda-handler.kav) | places | positive | a lambda handler reads it |
| [mix-match-on-the-size](mix-match-on-the-size.kav) | mix | positive | a `match` on the size the pieces add up to |
| n/a | edges | | an empty body: the spec doesn't say whether it is one empty piece or none (open question) |
| [misuse-kept-as-bytes](misuse-kept-as-bytes.kav) | misuse | negative | the stream kept as `Bytes` |
| n/a | fails | | a read fails when the client leaves while it sends; one program can't leave halfway through its own request |
| [recipes-refuse-a-large-upload](recipes-refuse-a-large-upload.kav) | recipes | positive | an upload refused once it passes a limit |
| [recipes-count-csv-rows-as-they-come](recipes-count-csv-rows-as-they-come.kav) | recipes | positive | a CSV upload read in pieces, its rows counted |
| [recipes-check-an-upload-arrived-whole](recipes-check-an-upload-arrived-whole.kav) | recipes | positive | an upload's SHA-256 sent back, so the client checks it came whole |
| n/a | stages | | 14.11 gives it no rule that differs by stage |
