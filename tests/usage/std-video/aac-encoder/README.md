# std.video.aac_encoder

`video.aac_encoder(rate, channels) -> AacEncoder ! VideoError` makes an encoder of sound at `rate` frames a second (44,100 or 48,000) with 1 or 2 `channels` into AAC-LC packets, for a clip's sound. `enc.encode(sound)` gives the packets of `sound` after the sound given before: each packet holds 1,024 frames, so the last few frames wait; `enc.finish()` gives the packets of the frames it still holds, the last filled out with silence. An AAC packet's `at` is its first frame's number, and every one is a key packet. Another `rate` or `channels`, or a sound of another rate or channels than the encoder's, breaks a `require`. It needs no capability. Spec [14.38](../../../../docs/spec/14-standard-library/38-video.md#sound-for-a-clip).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-a-clip-sound-in-packets](basic-a-clip-sound-in-packets.kav) | basic | positive, known bug | 1,500 frames give one packet, then one more at `finish` |
| n/a | forms, layout | | one form, with no named arguments; layout is made by the tool |
| [inputs-cd-rate-in-mono](inputs-cd-rate-in-mono.kav) | inputs | positive, known bug | 44,100 a second, one channel |
| n/a | types, nest, chain, places | | its packets are the encoder's `Packet` (see `encoder`), its one chain, `encode` then `finish`, is `basic`, and the spec's `clip_sound` is `recipes` |
| [mix-packet-times-in-a-loop](mix-packet-times-in-a-loop.kav) | mix | positive, known bug | each packet's time in milliseconds, in a `for` loop |
| [edges-exactly-one-packet](edges-exactly-one-packet.kav) | edges | positive, known bug | 1,024 frames: one packet, nothing left for `finish` |
| [misuse-rate-is-whole](misuse-rate-is-whole.kav) | misuse | negative, known bug | a `Float` rate |
| [fails-rate-worked-out](fails-rate-worked-out.kav) | fails | failure, known bug | 22,050 a second breaks the `require` |
| [fails-sound-of-another-rate](fails-sound-of-another-rate.kav) | fails | failure, known bug | a sound at 44,100 to an encoder at 48,000 |
| [stages-a-known-rate](stages-a-known-rate.kav) | stages | negative, known bug | 32,000 written in the code is a compile error |
| [recipes-clip-sound](recipes-clip-sound.kav) | recipes | positive, known bug | the spec's `clip_sound` on two seconds of stereo |
