# 0210. Opus through libopus, built from its C source

- **Status:** Accepted (the way, libopus from its C source, a maintainer's choice, 2026-12-08; the two crates approved 2026-12-09; points for review in spec 14.27)
- **Date:** 2026-12-09
- **Changes:** `runtime/audio`, `std.audio` (spec 14.27); amends [decision 0193](0193-sound-files-through-symphonia.md) and, through it, [decision 0114](0114-sound-through-cpal.md)

## Context

A game's voice chat needs Opus both ways: Steam's own voice has no echo cancelling or noise removal, so the game sends its own (to-do, step 7 item 3, part 10). Opus is also what Ogg Opus files hold, which `audio.decode` refused (decision 0114 waited for "a decoder that needs no C library"). This is also part of ask 40 of the UI framework's list (step 7 item 2).

A maintainer settled the way (2026-12-08): Opus through `libopus`, the reference codec, built from its C source with every program that uses `std.audio`, in one record amending 0193. There is no full Opus encoder in Rust; a decoder alone would leave voice chat half done.

## Decision

- **libopus 1.6.1, built from its C source with CMake**, through two crates: `opusic-sys` 0.7.9 (BSD-3-Clause), which carries libopus's source unchanged apart from a small patch to its CMake file and builds it with the `cmake` crate (already used to build SDL3, decision 0124), and `opus` 0.4.0 (MIT or Apache-2.0), a safe Rust wrapper over it. So `runtime/audio` holds no `unsafe` for Opus, and `AGENTS.md` section 8 needs no new line. Only `opusic-sys`'s default `bundled` feature: no deep-learning features (DRED, OSCE), no system libopus. A build needs CMake, as SDL3's does.
- **`audio.opus_encoder(rate, channels)` and `enc.encode(samples) -> Bytes`**: one packet per call, 2.5 to 60 ms of sound, tuned for speech (libopus's VoIP setting) at libopus's own bit rate. **`audio.opus_decoder()` and `dec.decode(packet) -> Sound`**, at 48,000 frames a second; an empty packet stands for a lost one, and gives libopus's guess (packet-loss concealment). Both need no capability: they make data, as `audio.decode` does.
- **Ogg Opus files in `audio.decode` and `audio.stream`**: Symphonia's Ogg reader already finds Opus streams and their start and end trims; Kavach gives it an Opus decoder over libopus, so reading, streaming and exact seeking work as for Vorbis. A surround file keeps its up to 8 channels, turned from Vorbis's order to the one spec 14.27 gives every sound.

```kavach
use std.audio

fn round_trip(frame: [Float32]) -> Sound ! AudioError {
    const enc = audio.opus_encoder(48_000, 1)
    const dec = audio.opus_decoder()
    try dec.decode(enc.encode(frame))      // 960 samples: 20 ms of mono
}
```

## Consequences

- A game sends its players' voices in a few kilobytes a second, and hides a lost packet. Ogg Opus files play.
- libopus is C code built with every program that plays sound, which decision 0114 avoided for decoders. Opus is the exception a maintainer chose: its reference code is fuzzed and used by every browser and voice app.
- Building Kavach compiles libopus once (C, a few seconds), so the build machine needs CMake, as it already did for SDL3 (decision 0124). Checked 2026-12-09: the Windows development PC has CMake 3.30.2, and the Linux build server's image has CMake 3.22.1; libopus needs 3.16 or later.
- **A notice.** libopus's BSD licence asks that a program shipped in binary form repeat its copyright lines, conditions and disclaimer in its documentation. Kavach's release archives carry them in `NOTICE.txt` (`scripts/package-kavach.sh` and `.ps1`), and spec 14.27 says a shipped program that uses `std.audio` carries the same, as for Symphonia.

## Alternatives considered

- **`opusic-sys` alone, with Kavach's own calls into libopus:** one crate fewer, but `unsafe` code in `runtime/audio` (a new line in `AGENTS.md` section 8) for what `opus` already wraps.
- **libopus's source copied into the repository, built with the `cc` crate:** no crate between Kavach and libopus, but megabytes of third-party C kept up by hand, its build options written again, and a new vendored folder.
- **`audiopus_sys`:** libopus 1.3.1, not released since 2021.
- **`unsafe-libopus` or another Rust translation:** not built from the C source, which a maintainer chose; a machine translation lags libopus's fixes.
- **The system's codec** (Media Foundation has none for Opus encoding; Linux may lack libopus): not the same on every system.
