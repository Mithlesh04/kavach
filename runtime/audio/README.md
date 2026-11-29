# runtime/audio/

Sound for `std.audio` (spec 14.27), through `cpal` (decision 0114) on Windows and macOS, and on Linux through ALSA's `libasound.so.2`, loaded the first time a program plays or records (decision 0151): sounds and voices by number, mixed on the sound device's real-time thread, and recordings from the microphone. Apart from `native/`, so a program without sound doesn't link `cpal` (decision 0024). Nothing links `libasound`, so `kavach` and native programs start without it; a machine without it gets `AudioError.Unavailable` from the call that needed sound.

| File | Job |
|---|---|
| `Cargo.toml` | The crate `kavach-runtime-audio`: `cpal` for the device (not on Linux), `libloading` for ALSA (Linux only), `lewton` for Ogg Vorbis |
| `src/lib.rs` | The program's side: sounds and voices by number, and the calls the interpreter and native code make: `sound`, `decode`, `info`, `drop_sound`, `play`, `stop`, `set_volume`, `set_pan`, `playing`, and for the microphone `listen`, `take`, `stop_listening`, `drop_recording`, `record` |
| `src/mixer.rs` | The mixer: every voice added into the device's buffer, with volume, pan, rate and looping, never allocating, locking or waiting |
| `src/stream.rs` | `audio.stream`: a WAV or Ogg Vorbis file read a piece at a time by a thread of its own into a ring the mixer's voice takes frames from, never waiting; and `audio.voice`, a ring the program fills itself about 50 ms ahead |
| `src/device.rs` | The default output, opened at the first `play` on a thread of its own, with the bounded channels that take voices to the mixer and back; on Linux that thread mixes and writes to ALSA a period at a time |
| `src/input.rs` | The default microphone, opened by each `listen` on a thread of its own; what it reads goes into a ring made before it starts, which `take` empties |
| `src/alsa.rs` | Linux only: `libasound.so.2` loaded on first use through `libloading`, and the default PCM device opened, set up, written and read, recovering from underruns; the crate's only `unsafe` code |
| `src/decode.rs` | WAV files, read here, and Ogg Vorbis files, through `lewton` |
| `src/tests.rs` | The mixer, the decoders and the microphone's ring with no sound device: nothing is heard or recorded |
| `src/tone.ogg` | A quarter second of a 440 Hz tone, an Ogg Vorbis file for the decoding test (made with `sox` and `oggenc`) |

Building Kavach on Linux needs no ALSA files: nothing links it, and `libasound.so.2` is needed only on the machine that plays sound.
