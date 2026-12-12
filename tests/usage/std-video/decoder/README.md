# std.video.decoder

`video.decoder(codec) -> VideoDecoder ! VideoError` makes a decoder of `codec`'s packets. `dec.decode(packet) -> [VideoPicture] ! VideoError` gives the pictures ready after `packet`, in the order they are shown; bytes that aren't a packet of the codec are `BadVideo`, and a packet before any key packet gives none. `dec.finish()` gives the pictures it still holds, then takes packets again from a key packet. A `VideoPicture` is `texture` and `at`. Decoding needs `Window`. Spec [14.38](../../../../docs/spec/14-standard-library/38-video.md#decoding).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-round-trip-of-three-pictures](basic-round-trip-of-three-pictures.kav) | basic | positive, known bug | an encoder's three packets decoded into three pictures |
| n/a | forms, layout, inputs, types, nest, chain, places, stages | | one form, a codec alone; a picture's fields are read in `basic`; no value written in the code breaks its contracts |
| [mix-pictures-in-a-match](mix-pictures-in-a-match.kav) | mix | positive, known bug | each packet's result matched, a bad one counted |
| [edges-a-packet-before-any-key](edges-a-packet-before-any-key.kav) | edges | positive, known bug | a packet that isn't a key, first, gives no pictures |
| [misuse-decode-needs-window](misuse-decode-needs-window.kav) | misuse | negative, known bug | a `pub` function without `uses Window` |
| [fails-bytes-that-are-not-a-packet](fails-bytes-that-are-not-a-packet.kav) | fails | failure, known bug | bytes that aren't H.264 are `BadVideo` |
| [recipes-seek-back-to-the-start](recipes-seek-back-to-the-start.kav) | recipes | positive, known bug | `finish` dropped, then decoded again from the key packet |
