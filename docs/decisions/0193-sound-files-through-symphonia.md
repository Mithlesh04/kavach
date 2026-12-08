# 0193. Sound files through Symphonia: MP3, AAC, FLAC and Ogg Vorbis, with seeking

- **Status:** Accepted (a maintainer's choice, 2026-12-08: the Symphonia family under MPL-2.0, Ogg Vorbis moved from `lewton`)
- **Date:** 2026-12-08
- **Changes:** `runtime/audio`, `std.audio` (spec 14.27); amends [decision 0114](0114-sound-through-cpal.md), whose file kinds were WAV and Ogg Vorbis through `lewton`

## Context

`std.audio` read WAV and Ogg Vorbis files ([decision 0114](0114-sound-through-cpal.md)). Media apps and games also need what people's music is in: MP3, AAC (in `.m4a` files) and FLAC. A music player also needs to know how far a voice has played and to move it, which `Voice` couldn't do. This is ask 40 of the UI framework's list (to-do, step 7 item 2).

A maintainer settled the way (2026-12-08): sound files through pure-Rust decoders, the Symphonia family, and Opus through `libopus` built from its C source, in one record that amends 0114. Opus is not built here: it comes with the game work, and amends this record.

Decoders read files from anywhere, so they meet hostile input. A decoder written in Rust can't overrun memory, as [decision 0117](0117-images-png-and-jpeg.md) chose for images.

## Decision

- **Symphonia 0.6.1**, the crate `symphonia` with its default features off and the features `ogg`, `vorbis`, `mp3`, `aac`, `isomp4`, `flac` and `id3v2`, in `runtime/audio`. That brings `symphonia-core`, `symphonia-common`, `symphonia-metadata`, `symphonia-format-ogg`, `symphonia-codec-vorbis`, `symphonia-bundle-mp3`, `symphonia-codec-aac`, `symphonia-format-isomp4` and `symphonia-bundle-flac`, all 0.6.1 and MPL-2.0, and the small crates they use: `lazy_static`, `log`, `bitflags`, `bytemuck`, `num-complex`, `smallvec` and `regex-lite`, each MIT, Apache-2.0 or Zlib. No SIMD feature, so no `rustfft`.
- **`audio.decode` and `audio.stream` read MP3, AAC-LC (in ADTS or MP4), FLAC and Ogg Vorbis** through it, told apart by their first bytes, as before. WAV stays Kavach's own reader.
- **Ogg Vorbis moves from `lewton` to Symphonia.** One family of decoders reads every compressed kind, seeks in each to the exact frame (`lewton` seeks only to an Ogg page), and the same Ogg reader will carry Opus. A maintainer accepted this (2026-12-08).
- **A file cut short is `BadSound`.** One that ends inside a frame is caught by the reader. One with fewer frames than it says it has is caught by counting: FLAC says so in its header, and MP3 in an encoder's tag (LAME's, also written by FFmpeg). Other counts Symphonia has are estimates, from the file's size, so they aren't used: an MP3 or ADTS file with no tag, cut between frames, plays what it has. A damaged frame is `BadSound` too, not skipped. (for a maintainer's review)
- **`decode` holds at most 2<sup>28</sup> samples** (1 GiB), as a few compressed bytes can claim a long sound; a longer file plays with `audio.stream`. (for a maintainer's review)
- **`voice.position_ms()` and `voice.seek(ms)`** (spec 14.27). The mixer keeps each voice's place as an atomic it writes after each buffer, so asking never waits on the sound thread. A seek is an atomic the program sets: for a sound in memory the mixer moves at its next buffer; for a stream, the decoder thread seeks the file (Symphonia's accurate seek, then the frames before the one asked for are dropped as they are decoded) and marks where in the ring the new place starts, and the mixer drops what came before the mark. Nothing on the sound thread allocates, locks or waits.
- **Opus comes later**, through `libopus` built from its C source with the game work, amending this record. Its `unsafe` calls then need their line in `AGENTS.md` section 8.

```kavach
use std.audio
use std.fs

fn main() ! Error uses Audio, Fs.read, Console {
    const clip = try audio.decode(try fs.read_bytes("hit.flac"))   // whole, in memory
    try audio.play(clip)
    const song = try audio.stream("song.m4a")                      // read as it plays
    song.seek(90_000)                                              // a minute and a half in
    print(song.position_ms())                                      // 90000
}
```

## The MPL-2.0 licence, and what it means for Kavach

Kavach is Apache-2.0 or MIT ([decision 0011](0011-license-apache-or-mit.md)); Symphonia is MPL-2.0. Checked against the licence's text (2026-12-08):

- **MPL-2.0 is a copyleft by file.** It covers Symphonia's own files, not the code they are put together with. Section 3.3 lets them be part of a "Larger Work" under other terms. So Kavach's code stays Apache-2.0 or MIT, and so does a program written in Kavach: nothing of theirs becomes MPL.
- **Kavach uses Symphonia's files unchanged, as a dependency.** If we ever change them (a patch or a fork), the changed files stay MPL-2.0 and their source must be offered with what we ship.
- **The one duty: a notice.** Whoever gives others an executable holding Symphonia (Kavach's own release archives, and any program built with `std.audio`) must tell them where Symphonia's source is (section 3.2), at no more than the cost of sending it. Its source is public (crates.io and GitHub), so a notice naming the crates, their version and where to get them does it. The licence notices must stay, and no terms may be added that take away the receivers' rights to those files.
- **Not a problem for Kavach's licence**, and no new rule for programs: the same notice duty as any MPL library. [Decision 0068](0068-serial-ports-through-serial2.md) left out the MPL-2.0 `serialport` crate when that licence wasn't approved; a maintainer chose Symphonia knowing its licence.

## Consequences

- Programs read the files people have: music in MP3, AAC or FLAC, and seek in them exactly.
- Every program with sound links Symphonia's decoders, as it linked `lewton`; a program without `std.audio` links none of it (decision 0024).
- Kavach's release archives carry the notice in `NOTICE.txt`, written by `scripts/package-kavach.sh` and `.ps1`, and spec 14.27 says a shipped program that uses `std.audio` carries the same notice. `kavach build` doesn't write it for a program.
- Tests use tiny files written byte by byte (`tests/conformance/14-standard-library/sounds/`), so no encoder is needed to build or test Kavach.

## Alternatives considered

- **One crate per kind:** `claxon` for FLAC and `puremp3` or `minimp3` for MP3. No pure-Rust AAC decoder of note exists apart from Symphonia's, `minimp3` is C, and several small crates are more to keep up than one family.
- **The system's decoders** (Media Foundation, AudioToolbox, GStreamer): no licence question and hardware help, but different on each system, missing on a bare Linux, and a game's files would decode differently on each. Video goes that way, sound files don't.
- **C decoders** (`dr_mp3`, `dr_flac`, miniaudio): small and fast, but C code built with every program that plays sound, which decision 0114 turned down.
- **Keeping `lewton` for Ogg Vorbis:** two decoders for one kind's family, and no exact seek in Ogg.
