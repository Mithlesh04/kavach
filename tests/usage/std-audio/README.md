# std-audio

Usage tests for `std.audio` ([spec 14.27](../../../docs/spec/14-standard-library/27-audio.md)). Making and reading sounds, and Opus packets, which are data, needs nothing. Playing them needs a sound device: those cases say `Needs: audio`, and run only where a sound device is given to them, never on the host. No case records.

| Item | Covers | Cases |
|---|---|---|
| [sound](sound/README.md) | `audio.sound`, `Sound`'s fields | 2 |
| [decode](decode/README.md) | `audio.decode` | 1 |
| [play](play/README.md) | `audio.play` | 1 |
| [voice](voice/README.md) | `audio.voice`, `voice.fill`, the spec's `play_tone` | 1 |
| [is-playing](is-playing/README.md) | `voice.is_playing` | 1 |
| [position-ms](position-ms/README.md) | `voice.position_ms` | 1 |
| [seek](seek/README.md) | `voice.seek`, the spec's `skip_ahead` | 1 |
| [set-volume](set-volume/README.md) | `voice.set_volume` | 1 |
| [set-pan](set-pan/README.md) | `voice.set_pan` | 1 |
| [outputs](outputs/README.md) | `audio.outputs`, `SoundDevice` | 1 |
| [inputs](inputs/README.md) | `audio.inputs` | 1 |
| [use-output](use-output/README.md) | `audio.use_output` | 1 |
| [opus-encoder](opus-encoder/README.md) | `audio.opus_encoder`, `enc.encode` | 1 |
| [opus-decoder](opus-decoder/README.md) | `audio.opus_decoder`, `dec.decode` | 1 |
