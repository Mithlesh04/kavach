# 14.27 std.audio

Sound: effects that start the moment something happens, and music ([decision 0114](../../decisions/0114-sound-through-cpal.md); the file kinds, [decision 0193](../../decisions/0193-sound-files-through-symphonia.md)). A program loads or makes a `Sound` and plays it. The runtime mixes every playing sound on the sound device's own thread, so a slow frame or a pause in the program never makes the sound click.

Playing sound needs `Audio` (8.1), and recording what the microphone hears needs `Microphone`. Reading or making a sound needs nothing: a sound is data until it plays.

```kavach
use std.audio
use std.fs

fn main() ! Error uses Audio, Fs.read {
    const boom = try audio.decode(try fs.read_bytes("boom.ogg"))
    const music = try audio.decode(try fs.read_bytes("theme.wav"))
    const theme = try audio.play(music, volume: 0.6, looped: true)
    try audio.play(boom, pan: -0.5)
    theme.set_volume(0.3)
}
```

| Function or method | Gives |
|---|---|
| `audio.decode(bytes) -> Sound ! AudioError` | The sound in the bytes of a WAV file (whole-number samples of 8, 16, 24 or 32 bits, or 32-bit floats), an Ogg Vorbis file, an MP3 file, an AAC-LC file (ADTS, as `.aac`, or MP4, as `.m4a`) or a FLAC file, told apart by their first bytes |
| `audio.sound(samples, rate, channels) -> Sound` | A sound of `samples`, a `[Float32]` each from -1 to 1, at `rate` frames a second (1,000 to 384,000), with 1 or 2 `channels`; with two, left and right take turns |
| `sound.rate`, `sound.channels`, `sound.frames: Int` | Its frames a second, its channels, and how many frames (one sample of each channel) it has |
| `sound.seconds() -> Float` | How long it lasts |
| `audio.play(sound, volume: 1.0, pan: 0.0, looped: false) -> Voice ! AudioError` | Starts playing `sound` and gives at once: `volume` 0 is silent, 1 the sound as it is (up to 4); `pan` -1 is left, 1 right; `looped` plays it over and over. Needs `Audio` |
| `audio.stream(path, volume: 1.0, pan: 0.0, looped: false) -> Voice ! AudioError` | Plays the sound file at `path`, of any kind `decode` reads, as `play` plays a sound, reading it a piece at a time: for long music, which `decode` would hold whole in memory. A file that can't be read or isn't one of those is `BadSound`. Needs `Audio` and `Fs.read` |
| `audio.voice(volume: 1.0, pan: 0.0) -> Voice ! AudioError` | A voice the program fills with sound it makes, 48,000 frames a second: for synthesizers and sound made as a game runs. Needs `Audio` |
| `voice.fill(state, next) -> S` | For a voice from `audio.voice`: makes as many frames as it has room for, about 50 ms ahead, each by `next: fn(S) -> (S, Float32, Float32)` (the state after the frame, then its left and right), from `state`; gives the state after them. Needs `Audio` |
| `voice.stop()` | Stops it at once. Needs `Audio`, as do the three below |
| `voice.set_volume(volume)`, `voice.set_pan(pan)` | Changes it while it plays |
| `voice.is_playing() -> Bool` | Whether it still plays: `false` once it ended or was stopped |
| `voice.position_ms() -> Int` | Where it is, in milliseconds from its sound's start: from the start of this time through for a looped sound, how long it has played for a voice from `audio.voice`, and 0 once it has ended or was stopped |
| `voice.seek(ms)` | Moves a voice from `play` or `stream` to `ms` milliseconds from its sound's start (`ms` 0 or more); `position_ms()` gives `ms` at once. Past the end, a looped voice starts again from its start and another ends. Nothing for a voice from `audio.voice` |

**Where a voice is.** `voice.position_ms()` says how far a voice has played, and `voice.seek(ms)` moves it, for a music player's bar or a game's music that picks up where it left off. A streamed file is read from the new place: the frame asked for is the first heard, even inside a compressed file's frame.

```kavach
use std.audio

fn skip_ahead(song: Voice, seconds: Int) uses Audio {
    song.seek(song.position_ms() + seconds * 1000)   // past the end: it ends
}

fn main() ! Error uses Audio, Fs.read, Console {
    const song = try audio.stream("song.mp3")
    skip_ahead(song, 30)
    print(song.position_ms())                          // 30000
}
```

**Voices you fill.** `audio.voice()` gives a voice whose sound the program makes itself, a frame at a time: a synthesizer, an engine's hum that follows its speed. Each frame of the program's loop, `voice.fill(state, next)` calls `next` for every frame the voice has room for, about 50 ms ahead, and queues them. The state goes from one call to the next, so a function can keep a phase, a filter or an envelope. If the program stops calling `fill`, the voice goes quiet when its queue runs out, and starts again when called.

```kavach
use std.audio
use std.math
use std.time

fn tone(phase: Float) -> (Float, Float32, Float32) {
    const s = Float32(math.sin(phase) * 0.2)
    (phase + 2.0 * math.pi * 440.0 / 48_000.0, s, s)      // A 440 Hz sine, both sides
}

fn play_tone(seconds: Int) ! AudioError uses Audio, Clock {
    const synth = try audio.voice()
    let phase = 0.0
    for _ in 0..seconds * 60 {
        phase = synth.fill(phase, tone)
        time.sleep(16.ms)                                 // a game's frame
    }
}
```

**Recording.** `audio.listen()` starts recording and gives a `Recording` at once; each `take()` gives what was heard since the one before, so a loop can show a level meter or send the voice on. `audio.record(seconds)` records a clip and waits for it.

```kavach
use std.audio
use std.time

fn main() ! Error uses Microphone, Audio {
    const clip = try audio.record(3.0)          // three seconds
    const _ = try audio.play(clip)
    const rec = try audio.listen()
    for _ in 0..10 {
        time.sleep(100.ms)
        const heard = rec.take()                // about 0.1 seconds
        print(heard.frames)
    }
    rec.stop()
}
```

| Function or method | Gives |
|---|---|
| `audio.listen() -> Recording ! AudioError` | Starts recording what the system's default microphone hears, at its own rate and with its first two channels, and gives at once. Needs `Microphone` |
| `rec.take() -> Sound` | What it heard since the last take, or since it started, as a sound; an empty one when nothing new. Between takes it keeps up to 60 seconds; past that, what it hears is dropped until the next take. Needs `Microphone`, as `stop` does |
| `rec.stop()` | Stops recording; a take after it gives what was left. Letting a `Recording` go stops it too |
| `audio.record(seconds) -> Sound ! AudioError` | Records for `seconds` (more than 0, at most 3,600), waiting meanwhile, and gives the sound. Needs `Microphone` |

- `AudioError` is `Unavailable(reason: String)`, when nothing can play or record (the machine has no sound device or microphone, as a server, or, on Linux, no ALSA library, `libasound.so.2`, which Kavach loads only when a program first plays or records sound; or 256 voices play already), or `BadSound(reason: String)`, when the bytes aren't a sound file Kavach reads.
- A file of more than two channels keeps its first two. AAC is read in its low-complexity profile (AAC-LC), as nearly all music is; HE-AAC and Opus aren't read yet, and are `BadSound`.
- A voice that has ended gives `position_ms()` 0, not its length, and a seek past the end of a looped voice starts it again from its start, not at that time into its next time through. (for a maintainer's review)
- A file that is cut short is `BadSound`: one that ends inside a frame, and one with fewer frames than it says it has (FLAC says so in its header, an MP3 file in its encoder's tag, as LAME and FFmpeg write). An MP3 or ADTS file cut between two frames, with no such tag, can't be told from a shorter file. (for a maintainer's review)
- `decode` holds at most 2<sup>28</sup> samples (1 GiB; about 46 minutes of stereo at 48,000 frames a second): a longer file is `BadSound`, and plays with `audio.stream`. (for a maintainer's review)
- A program that uses `std.audio` holds the Symphonia decoders (MPL-2.0, [decision 0193](../../decisions/0193-sound-files-through-symphonia.md)), so a shipped one carries the notice Kavach's own archives carry in `NOTICE.txt`: Symphonia 0.6.1 is inside, unchanged, under MPL-2.0, and its source is at https://crates.io/crates/symphonia. A sound at another rate than the device's is played at the device's rate, blended between its frames.
- Voices add up. Where they add past 1, the sound is held at 1.
- A number outside its range breaks the function's `require` (chapter 7), so it panics: a `volume` outside 0 to 4 or a `pan` outside -1 to 1 (`play`, `stream`, `voice`, `set_volume`, `set_pan`); `seconds` not above 0 or above 3,600 (`record`); and in `sound`, a `rate` outside 1,000 to 384,000, `channels` other than 1 or 2, or samples that don't make whole frames (`samples.len() % channels != 0`):

  ```kavach
  const odd = audio.sound([Float32(0.5), Float32(0.5), Float32(0.5)], 48_000, 2)   // panics: 3 samples, 2 channels
  ```
- Letting a `Voice` go doesn't stop it, so `audio.play(boom)` alone plays the whole sound. Letting a `Sound` go while it plays plays it to its end.
- Generated tests (11.5) skip functions that use `Audio` or `Microphone`, so a test run plays and records nothing.

## Open questions

- Choosing the microphone, and its rate, instead of the system's default.
- A voice whose samples a Kavach function makes on the sound device's own thread, with no time ahead: it needs a calling rule that never allocates, which the compiler doesn't have yet.
- Choosing the output device, and what playing voices do when it changes (headphones pulled out).
