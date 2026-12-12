# std.audio.decode

`audio.decode(bytes) -> Sound ! AudioError` reads the sound in a WAV file's bytes (whole-number samples of 8, 16, 24 or 32 bits, or 32-bit floats) or an Ogg Vorbis file's, told apart by their first bytes. Bytes that aren't such a file are `BadSound`. Reading a sound needs no capability. Spec [14.27](../../../../docs/spec/14-standard-library/27-audio.md).

`std.audio` is experimental (spec 12.8): its items get `basic` cases only until it is stable.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-wav-made-in-the-program](basic-wav-made-in-the-program.kav) | basic | positive | a 52-byte WAV file built from numbers |
| n/a | forms, layout, inputs, types, nest, chain, places, mix, edges, misuse, fails, recipes, stages | | experimental (spec 12.8): basic cases only until it is stable |

Recording reaches the microphone, so no case records; the capabilities of playing and recording (`Audio`, `Microphone`) are checked in the conformance tests ([tests/conformance/14-standard-library](../../../conformance/14-standard-library/README.md)).
