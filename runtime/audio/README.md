# runtime/audio/

Sound for `std.audio` (spec 14.27), through `cpal` (decision 0114) on Windows and macOS, and on Linux through ALSA's `libasound.so.2`, loaded the first time a program plays or records (decision 0151): sounds and voices by number, mixed on the sound device's real-time thread, and recordings from the microphone. Apart from `native/`, so a program without sound doesn't link `cpal` (decision 0024). Nothing links `libasound`, so `kavach` and native programs start without it; a machine without it gets `AudioError.Unavailable` from the call that needed sound.

| File | Job |
|---|---|
| `Cargo.toml` | The crate `kavach-runtime-audio`: `cpal` for the device (not on Linux), `libloading` for ALSA (Linux only), `symphonia` for Ogg Vorbis, MP3, AAC and FLAC (decision 0193), `opus` over `opusic-sys` for Opus, libopus built from its C source with CMake (decision 0210) |
| `src/lib.rs` | The program's side: sounds and voices by number, and the calls the interpreter and native code make: `sound`, `decode`, `info`, `drop_sound`, `play`, `now`, `stop`, `set_volume`, `ramp`, `set_pan`, `seek`, `position_ms`, `playing`, `devices`, `use_output`, and for the microphone `listen`, `take`, `stop_listening`, `drop_recording`, `record`; Opus's calls come from `opus.rs` |
| `src/mixer.rs` | The mixer: every voice added into the device's buffer from the frame of the clock it starts at, with volume, pan, rate, looping and seeking, keeping each voice's place, a sound of more than two channels on the output's own or folded into two, then the soft limiter; never allocating, locking or waiting |
| `src/controls.rs` | A voice's controls, atomics the program sets and the mixer reads, and its volume as the mixer plays it, moving frame by frame on a ramp |
| `src/resample.rs` | The resampler: a windowed sinc of 16 frames, its weights a table made before the mixer's first period |
| `src/stream.rs` | `audio.stream`: a sound file read a piece at a time by a thread of its own into a ring the mixer's voice takes frames from, never waiting, and seeked by that thread, which marks where the new place starts in the ring; and `audio.voice`, a ring the program fills itself about 50 ms ahead |
| `src/device.rs` | The program's one output, opened at the first `play` on a thread of its own, with the bounded channels that take voices, and longer lists for them, to the mixer and back, the mixer's clock, kept across a move to another output, and the asks to move |
| `src/out_alsa.rs` | Linux: the output thread, which mixes and writes to ALSA a period at a time, moves when asked, and to the default when the output in use goes away |
| `src/out_cpal.rs` | Windows and macOS: the output thread, which keeps the `cpal` stream holding the mixer, takes the mixer back from a stream let go, and opens another when asked, when the default changes or when the output in use goes away |
| `src/devices.rs` | The outputs and inputs the system has, the default first, with their channels; `KAVACH_FAKE_SOUND_DEVICES` in their place for tests |
| `src/input.rs` | The default microphone, or one named, opened by each `listen` on a thread of its own; what it reads goes into a ring made before it starts, which `take` empties |
| `src/alsa.rs` | Linux only: `libasound.so.2` loaded on first use through `libloading`, its PCM devices listed, and one opened by name, set up, written and read, recovering from underruns; the crate's only `unsafe` code |
| `src/decode.rs` | WAV files, read here, and the other kinds handed to `coded.rs`, told apart by their first bytes |
| `src/coded.rs` | Ogg Vorbis, MP3, AAC-LC and FLAC through Symphonia (decision 0193), and Ogg Opus through Symphonia's Ogg reader and `opus.rs`: whole, or a piece at a time with seeking to an exact frame; a cut file refused |
| `src/opus.rs` | Opus (decision 0210): encoders and decoders by number for `opus_encoder`, `opus_encode`, `opus_decoder`, `opus_decode` and `drop_opus`, a lost packet guessed, and the decoder an Ogg Opus file's header asks for |
| `src/aac.rs` | Single AAC packets: decoders by number for `aac_decoder`, `aac_decode` and `drop_aac`, each Symphonia's AAC-LC decoder made from a stream's AudioSpecificConfig; its tests, a packet of silence and refused configurations and packets |
| `src/tests.rs` | The mixer, the decoders and the microphone's ring with no sound device: nothing is heard or recorded |
| `src/tests_mixer.rs` | The mixer for games on rendered buffers: a voice started on its frame, ramps, the limiter's curve, a thousand voices, the clock, and the resampler's error |
| `src/tests_channels.rs` | Sounds of 5.1 and 7.1 mixed into outputs of 8, 6, 2 and 1 channels, files of many channels, the fake device list, and the clock kept across a move to another rate |
| `src/tests_coded.rs` | MP3, AAC and FLAC files decoded and refused when cut, and seeking in sounds and streams, with the conformance tests' files (`tests/conformance/14-standard-library/sounds/`) |
| `src/tests_opus.rs` | Opus packets encoded and decoded back to a tone, stereo packets, a lost packet's guess, refused bytes, and Ogg Opus files written page by page, read whole, seeked in and refused when cut |
| `src/tone.ogg` | A quarter second of a 440 Hz tone, an Ogg Vorbis file for the decoding test (made with `sox` and `oggenc`) |

Building Kavach on Linux needs no ALSA files: nothing links it, and `libasound.so.2` is needed only on the machine that plays sound.
