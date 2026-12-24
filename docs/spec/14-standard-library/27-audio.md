# 14.27 std.audio

Sound: effects that start the moment something happens, and music ([decision 0114](../../decisions/0114-sound-through-cpal.md); the file kinds, [decision 0193](../../decisions/0193-sound-files-through-symphonia.md); Opus, [decision 0210](../../decisions/0210-opus-through-libopus.md)). A program loads or makes a `Sound` and plays it. The runtime mixes every playing sound on the sound device's own thread, so a slow frame or a pause in the program never makes the sound click.

Playing sound needs `Audio` (8.1), and recording what the microphone hears needs `Microphone`. Reading or making a sound needs nothing: a sound is data until it plays.

```kavach
use std.audio
use std.fs

fn main() ! Error uses Audio, Fs.read {
    const boom = try audio.decode(try fs.read_bytes("boom.ogg"))
    const music = try audio.decode(try fs.read_bytes("theme.wav"))
    const theme = try audio.play(music, volume: 0.6, looped: true)
    const _ = try audio.play(boom, pan: -0.5)
    theme.set_volume(0.3)
}
```

| Function or method | Gives |
|---|---|
| `audio.decode(bytes) -> Sound ! AudioError` | The sound in the bytes of a WAV file (whole-number samples of 8, 16, 24 or 32 bits, or 32-bit floats), an Ogg Vorbis or Ogg Opus file, an MP3 file, an AAC-LC file (ADTS, as `.aac`, or MP4, as `.m4a`) or a FLAC file, told apart by their first bytes |
| `audio.sound(samples, rate, channels) -> Sound` | A sound of `samples`, a `[Float32]` each from -1 to 1, at `rate` frames a second (1,000 to 384,000), with 1 to 8 `channels` taking turns: with two, left and right; with more, as **More than two channels** says |
| `sound.rate`, `sound.channels`, `sound.frames: Int` | Its frames a second, its channels, and how many frames (one sample of each channel) it has |
| `sound.seconds() -> Float` | How long it lasts |
| `sound.samples() -> [Float32]` | Its samples, a copy, `frames * channels` of them, the channels taking turns as `audio.sound` takes them: for a mixer, an effect or an encoder written in Kavach, from a decoded file, a recording's take or an Opus packet alike |
| `audio.play(sound, volume: 1.0, pan: 0.0, looped: false, at: 0) -> Voice ! AudioError` | Starts playing `sound` and gives at once: `volume` 0 is silent, 1 the sound as it is (up to 4); `pan` -1 is left, 1 right; `looped` plays it over and over; `at` is the frame of the sound clock its first frame is heard at, exact to the sample, where 0, or a frame the mixer has made already, starts it at once. Needs `Audio` |
| `audio.now() -> Int` | The sound clock: the frame the mixer makes next, counted at 48,000 frames a second since the sound output opened (the first call opens it); 0 where nothing can play. Needs `Audio` |
| `audio.stream(path, volume: 1.0, pan: 0.0, looped: false) -> Voice ! AudioError` | Plays the sound file at `path`, of any kind `decode` reads, as `play` plays a sound, reading it a piece at a time: for long music, which `decode` would hold whole in memory. A file that can't be read or isn't one of those is `BadSound`. Needs `Audio` and `Fs.read` |
| `audio.voice(volume: 1.0, pan: 0.0) -> Voice ! AudioError` | A voice the program fills with sound it makes, 48,000 frames a second: for synthesizers and sound made as a game runs. Needs `Audio` |
| `voice.fill(state, next) -> S` | For a voice from `audio.voice`: makes as many frames as it has room for, about 50 ms ahead, each by `next: fn(S) -> (S, Float32, Float32)` (the state after the frame, then its left and right), from `state`; gives the state after them. Needs `Audio` |
| `voice.room() -> Int` | For a voice from `audio.voice`: how many frames it takes now to be about 50 ms ahead, what `fill` would make; 0 for any other voice, or one stopped. Needs `Audio` |
| `voice.feed(samples)` | For a voice from `audio.voice`: queues `samples`, a `[Float32]` with left and right taking turns, at once, behind what it holds. It holds up to half a second (24,000 frames); samples past that are dropped. Nothing for any other voice. Needs `Audio` |
| `voice.stop()` | Stops it at once. Needs `Audio`, as do the three below |
| `voice.set_volume(volume)`, `voice.set_pan(pan)` | Changes it while it plays |
| `voice.ramp(volume, seconds)` | Moves its volume in a straight line to `volume` (0 to 4) over `seconds` (0 to 3,600), a step every frame: from the volume it has at the next frame the mixer makes, or from its first frame for a voice not started yet. A new ramp or `set_volume` takes over from where the volume is |
| `voice.is_playing() -> Bool` | Whether it still plays: `false` once it ended or was stopped |
| `voice.position_ms() -> Int` | Where it is, in milliseconds from its sound's start: from the start of this time through for a looped sound, how long it has played for a voice from `audio.voice`, and 0 once it has ended or was stopped |
| `voice.seek(ms)` | Moves a voice from `play` or `stream` to `ms` milliseconds from its sound's start (`ms` 0 or more); `position_ms()` gives `ms` at once. Past the end, a looped voice starts again from its start and another ends, at once too. Nothing for a voice from `audio.voice` |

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

**Sound at an exact time.** A game's sounds that must line up (the beats of its music, a footstep on its frame, a sound that follows another with no gap) start at a frame of the sound clock: `audio.now()` says where the mixer is, and `play(at:)` starts a voice on that frame, exact to the sample, however late in the frame the program asked. `voice.ramp` fades a voice in or out, or crossfades two, with no click: its volume changes a little every frame instead of at once.

```kavach
use std.audio

// Two beats of a drum at 120 a minute, the music faded in under them.
fn start_level(drum: Sound, music: Sound) ! AudioError uses Audio {
    const beat = 24_000                                  // half a second, at 48,000 a second
    const first = audio.now() + 4_800                    // 0.1 s ahead: time to hand the voices over
    const _ = try audio.play(drum, at: first)
    const _ = try audio.play(drum, at: first + beat)
    const theme = try audio.play(music, volume: 0.0, looped: true, at: first)
    theme.ramp(0.8, 2.0)                                 // from silence to 0.8 over two seconds
}
```

The clock counts the frames the mixer makes, a little before the speaker plays them: every voice is late by the same short time, so voices keep their places to each other. A voice started `at` a frame the mixer has already made starts on the next frame it makes. (for a maintainer's review)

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

**Voices fed a block at a time.** A mixer written in Kavach makes its sound a block of frames at a time, not a frame a call. Each frame of the program's loop, it asks `voice.room()` how many frames the voice needs to be about 50 ms ahead, and hands blocks over with `voice.feed(samples)` while there is room. Neither waits: the mixer keeps ahead of the speaker without holding up the frame. `fill` is the same two steps, with a frame from each call of `next`.

```kavach
use std.audio

// The program's own mixer: 480 frames (10 ms) of left and right a block.
fn mix_block() -> [Float32] {
    let block: [Float32] = []
    for _ in 0..480 * 2 {
        block.push(Float32(0.0))
    }
    block
}

fn keep_ahead(out: Voice) uses Audio {
    while out.room() > 0 {
        out.feed(mix_block())                            // up to 480 frames past 50 ms: they fit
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
| `audio.listen(device: "") -> Recording ! AudioError` | Starts recording what the input named `device` hears (`""`, the system's default microphone), at its own rate and with its first two channels, and gives at once. Needs `Microphone` |
| `rec.take() -> Sound` | What it heard since the last take, or since it started, as a sound; an empty one when nothing new. Between takes it keeps up to 60 seconds; past that, what it hears is dropped until the next take. Needs `Microphone`, as `stop` does |
| `rec.stop()` | Stops recording; a take after it gives what was left. Letting a `Recording` go stops it too |
| `audio.record(seconds, device: "") -> Sound ! AudioError` | Records for `seconds` (more than 0, at most 3,600) from the input named `device`, waiting meanwhile, and gives the sound. Needs `Microphone` |

**Choosing the device.** Sound plays on the system's default output, and follows it: when headphones are plugged in and the system makes them its default, the sound moves there. A settings screen lists the outputs with `audio.outputs()` and the microphones with `audio.inputs()`. `audio.use_output(name)` moves all of the program's sound to one output, and `audio.listen(device: name)` records from one input. The program keeps the name in its settings, so the same device is chosen next time.

```kavach
use std.audio

fn choose_output(saved: String) uses Audio, Console {
    for d in audio.outputs() {
        print(`{d.name}: {d.channels} channels`)       // the system's default first
    }
    audio.use_output(saved) catch e => {
        print(e)                                       // not there today: the default plays on
    }
}
```

| Function | Gives |
|---|---|
| `audio.outputs() -> [SoundDevice]` | The sound outputs the system has, its default first, each a `SoundDevice(name:, channels:)`: the name `use_output` takes, and how many channels it plays. None where the system has none. Needs `Audio` |
| `audio.inputs() -> [SoundDevice]` | The microphones and other inputs, the default first, as `outputs` gives them. Needs `Microphone` |
| `audio.use_output(name) ! AudioError` | Plays all sound, from now on, on the output named `name`, with every voice that plays now; `""` goes back to the system's default. A name the system doesn't list, or an output that can't be opened, is `Unavailable`, and the sound stays where it was. Needs `Audio` |

- The program has one mix, played on one output: every voice plays where `use_output` said. Moving keeps every voice, its place and its volume, and the sound clock goes on counting, never back; the sound may stop for a moment while the new output opens. (for a maintainer's review)
- When the output in use goes away (headphones pulled out, a USB device unplugged), the sound moves to the system's default, and the voices play on there. With nothing left to play on, the voices go on and end on time, unheard, and the sound comes back when an output does. The program isn't told; `audio.outputs()` lists what is there now. (for a maintainer's review)
- Names are the system's own: on Windows and macOS the name it shows (`Speakers (Realtek(R) Audio)`), on Linux ALSA's (`default`, `hw:CARD=PCH,DEV=0`, `surround51:CARD=PCH,DEV=0`). Of two devices with one name, the first listed is used. (for a maintainer's review)
- A device's channels are what the system's settings give it on Windows and macOS: 2 for stereo, 6 for 5.1, 8 for 7.1. On Linux they are ALSA's surround devices' own (`surround51` 6, `surround71` 8, and so on) and 2 for every other device, as `default` mixes to what the speakers have. (for a maintainer's review)
- For tests, `KAVACH_FAKE_SOUND_DEVICES` replaces the list with its own: entries split by `;`, each `output:channels:name` or `input:channels:name`, the name last, so it may hold `:`. They are listed in the order written, the first of each kind as the default. An entry that doesn't read so is left out. A fake entry with a real device's name opens that device with the entry's channels, so `"output:6:null"` plays 5.1 into ALSA's `null` device; another can't be opened.

**More than two channels.** A sound has up to 8 channels, in the order WAV and FLAC files keep them, and every file kind Kavach reads is turned into: front left, front right, centre, low-frequency, back left, back right, side left, side right. 5.1 is the first six, 7.1 all eight. On an output of 6 or 8 channels, each channel of the sound plays on that channel of the output, and a 7.1 sound's sides play on a 5.1 output's backs. On any other output, a channel it doesn't have is folded into the front two: the centre into both at -3 dB (times 0.707), the low-frequency channel left out, and the rest into the left (front left, back left, side left) or the right at -3 dB. A sound of 1 or 2 channels plays on the front two, as on stereo speakers. (for a maintainer's review)

```kavach
use std.audio

// A 5.1 sound, 0.01 s of it, heard only from the centre.
fn centre_click() -> Sound {
    let samples: [Float32] = []
    for i in 0..480 {
        for ch in 0..6 {
            samples.push(if ch == 2 and i < 48 { Float32(0.5) } else { Float32(0.0) })
        }
    }
    audio.sound(samples, 48_000, 6)
}
```

`pan` moves only sounds of 1 or 2 channels; one of more channels plays with each channel where it belongs. A file streamed with `audio.stream` is folded into two channels as above as it is read. (for a maintainer's review)

**Opus, for voice chat.** Opus is the codec voice chat sends: a few dozen bytes for 20 ms of speech, and a lost packet hidden by a guess that flows with the sound around it. An `OpusEncoder` turns samples into packets, one call per packet; an `OpusDecoder` turns each packet back into a `Sound`. Sending the packets is the program's own (UDP, 14.10). Both run in the program's own thread and need no capability: a packet is data until it plays.

```kavach
use std.audio

// The talking side: 20 ms of mono speech at 48,000 a second is 960 samples.
fn send_frame(enc: OpusEncoder, frame: [Float32]) -> Bytes {
    enc.encode(frame)                              // one packet, often under 100 bytes
}

// The listening side: `none` when the packet never came.
fn heard(dec: OpusDecoder, packet: Bytes?) -> Sound ! AudioError {
    try dec.decode(packet ?? Bytes([]))            // empty: a guess for the lost 20 ms
}

fn main() ! AudioError uses Audio {
    const enc = audio.opus_encoder(48_000, 1)
    const dec = audio.opus_decoder()
    let quiet: [Float32] = []
    for _ in 0..960 {
        quiet.push(Float32(0.0))
    }
    const _ = try audio.play(try heard(dec, send_frame(enc, quiet)))
    const _ = try audio.play(try heard(dec, none)) // the next packet was lost
}
```

| Function or method | Gives |
|---|---|
| `audio.opus_encoder(rate, channels) -> OpusEncoder` | An encoder for sound at `rate` frames a second (8,000, 12,000, 16,000, 24,000 or 48,000) with 1 or 2 `channels`, tuned for speech |
| `enc.rate`, `enc.channels` | The rate and channels it was made with |
| `enc.encode(samples) -> Bytes` | One packet of `samples`, a `[Float32]` as `audio.sound` takes, each from -1 to 1, interleaved when there are two channels. They hold 2.5, 5, 10, 20, 40 or 60 ms of sound at the encoder's rate: at 48,000 in stereo, 20 ms is 960 frames, 1,920 samples |
| `audio.opus_decoder() -> OpusDecoder` | A decoder for packets from any Opus encoder, of any rate, made at 48,000 frames a second |
| `dec.decode(packet) -> Sound ! AudioError` | The sound in `packet`, at 48,000 frames a second, with the packet's channels. An empty packet stands for one that was lost: it gives the decoder's guess, as long as the packet before it (20 ms before any), with that packet's channels (1 before any). Bytes that aren't an Opus packet are `BadSound` |

- An encoder and a decoder each keep state from one packet to the next: each packet is made, and read, knowing the ones before it. So a stream has one encoder at its sender and one decoder at each listener, packets are decoded in the order they were made, and a lost one is decoded as an empty packet in its place. A program that reorders late packets (a jitter buffer) is the program's or a package's.
- The encoder is tuned for speech (libopus's VoIP setting) at libopus's own bit rate for its rate and channels (about 51 kb/s for 20 ms packets of mono at 48,000); it can't be set yet. (for a maintainer's review)
- An empty packet stands for a lost one, with no method of its own. A mono packet decodes to a sound of 1 channel and a stereo one to 2. A lost packet's guess is as long as the packet before it, 20 ms before any. (for a maintainer's review)
- An Ogg Opus file of 3 to 8 channels (surround) keeps them all, turned from the Vorbis order Ogg Opus keeps them in to the order of **More than two channels**. A file whose channels are in no order Ogg Opus names (mapping family 255) keeps the order it has. (for a maintainer's review)
- A packet's frame count must be one of the six lengths, and whole frames: `samples.len()` other than `rate * channels` times 0.0025, 0.005, 0.01, 0.02, 0.04 or 0.06 breaks `encode`'s `require`, so it panics, as a `rate` or `channels` outside those above breaks `opus_encoder`'s.

**AAC packets, for video players.** A video file keeps its sound as AAC packets next to its pictures: an MP4 file holds each packet raw, with no header, and says once, for the whole stream, what the packets are (its AudioSpecificConfig, 2 bytes for AAC-LC). An `AacDecoder` is made from those bytes and turns each packet into a `Sound`, so a player decodes the sound as it reads the file, a packet at a time. Reading the packets out of the file is a package's (14.38). It needs no capability: a packet is data until it plays.

```kavach
use std.audio

fn main() ! AudioError {
    // AAC-LC, 48,000 frames a second, mono: as an MP4 file's `esds` box says it.
    const dec = try audio.aac_decoder(Bytes([0x11, 0x88]))
    const heard = try dec.decode(Bytes([0x01, 0x40, 0x20, 0x07]))   // one packet of silence
    print(`{heard.rate} {heard.channels} {heard.frames}`)            // 48000 1 1024
}
```

| Function or method | Gives |
|---|---|
| `audio.aac_decoder(config) -> AacDecoder ! AudioError` | A decoder for the AAC-LC stream whose AudioSpecificConfig (ISO/IEC 14496-3, the bytes an MP4 file's `esds` box ends with) is `config` |
| `dec.rate`, `dec.channels` | The stream's rate and channels, from `config` |
| `dec.decode(packet) -> Sound ! AudioError` | The sound in one raw AAC packet of the stream: 1,024 frames at the stream's rate, with its channels |

- A decoder keeps state from one packet to the next: each packet's sound overlaps the one before it. So packets are decoded in order, one decoder for each stream. A new decoder's first sound is only half right, as nothing came before it: after a seek, a player makes a new decoder, starts one packet early and drops that packet's sound.
- The sound starts late by the encoder's delay (its priming, often 1,024 or 2,112 frames), and the last packet is filled out to 1,024 frames. An MP4 file says how many frames to drop at the start and the end (its edit list); dropping them is the player's or the package's. (for a maintainer's review)
- Only AAC-LC with 1 or 2 channels is read, as `decode` reads AAC files: a `config` for another kind (HE-AAC), for more channels, or of fewer than 2 bytes is `BadSound`. A packet the decoder can't read, an empty one too, is `BadSound`; an AAC packet carries no check of its own, so other bytes may decode to noise. A packet starts with its first element: an ADTS frame's 7-byte header (9 with a checksum) is cut off first, and an MP4 file's packets have none.
- AAC is encoded in `std.video` (`video.aac_encoder`, 14.38), through the system's encoder, and decoded here, through Symphonia, as AAC files are, on every system. (for a maintainer's review)

- `AudioError` is `Unavailable(reason: String)`, when nothing can play or record (the machine has no sound device or microphone, as a server, or, on Linux, no ALSA library, `libasound.so.2`, which Kavach loads only when a program first plays or records sound; or the output took no new voice for two seconds; or no device has the name asked for), or `BadSound(reason: String)`, when the bytes aren't a sound file Kavach reads.
- A file of more than eight channels keeps its first eight. AAC is read in its low-complexity profile (AAC-LC), as nearly all music is; HE-AAC isn't read yet, and is `BadSound`. An Ogg Opus file is read at 48,000 frames a second, as Opus decodes, whatever rate it says its sound first had.
- A voice that has ended gives `position_ms()` 0, not its length, and a seek past the end of a looped voice starts it again from its start, not at that time into its next time through. A streamed AAC file, or an MP3 file without its encoder's tag, doesn't say its length exactly: past its end, its voice ends or starts again when the file's reader finds the end, moments later. (for a maintainer's review)
- A file that is cut short is `BadSound`: one that ends inside a frame, and one with fewer frames than it says it has (FLAC says so in its header, an MP3 file in its encoder's tag, as LAME and FFmpeg write). An MP3 or ADTS file cut between two frames, with no such tag, can't be told from a shorter file. (for a maintainer's review)
- `decode` holds at most 2<sup>28</sup> samples (1 GiB; about 46 minutes of stereo at 48,000 frames a second): a longer file is `BadSound`, and plays with `audio.stream`. (for a maintainer's review)
- A program that uses `std.audio` holds the Symphonia decoders (MPL-2.0, [decision 0193](../../decisions/0193-sound-files-through-symphonia.md)), so a shipped one carries the notice Kavach's own archives carry in `NOTICE.txt`: Symphonia 0.6.1 is inside, unchanged, under MPL-2.0, and its source is at https://crates.io/crates/symphonia; and libopus 1.6.1 is inside, under its BSD licence, whose copyright lines and text it repeats. A sound at another rate than the device's, and a streamed file or a voice the program fills at another, is played at the device's rate through a windowed-sinc filter: 16 frames around the place played, weighed by a Kaiser window (β 6), cut at 0.9 of half the sound's rate. At the device's own rate its frames are played as they are. A sound of more than about 1.1 times the device's rate (96,000 frames a second on a 48,000 device) can fold some of its highest sound down where it is heard. (for a maintainer's review)
- Any number of voices play at once. The mixer's list of voices grows as more play, made on the program's side before it is needed, so the sound thread never waits or makes one; each voice costs time on the sound thread, so a game with many keeps them short or stops the quiet ones itself.
- Voices add up. A soft limiter keeps their sum between -1 and 1 without the hard edge of clipping: a sample up to 0.9 is as it is, and one above it is bent toward 1 and never reaches past it, `0.9 + 0.1 * tanh((x - 0.9) / 0.1)` (the same below 0). The limiter looks at each sample alone, so it never lowers the sound around a loud one. (for a maintainer's review)
- A number outside its range breaks the function's `require` (chapter 7), so it panics: a `volume` outside 0 to 4 or a `pan` outside -1 to 1 (`play`, `stream`, `voice`, `set_volume`, `set_pan`, `ramp`), an `at` below 0 (`play`), `seconds` below 0 or above 3,600 (`ramp`); `seconds` not above 0 or above 3,600 (`record`); in `sound`, a `rate` outside 1,000 to 384,000, `channels` outside 1 to 8, or samples that don't make whole frames (`samples.len() % channels != 0`); and in `feed`, samples that aren't whole frames of two (`samples.len() % 2 != 0`):

  ```kavach
  const odd = audio.sound(samples, 48_000, 2)      // panics when `samples`, read while running, has 3: 2 channels
  ```

  Samples written out are known, so a call that breaks it is a compile error (7.7): `audio.sound([0.5, 0.5, 0.5], 48_000, 2)`, 3 samples for 2 channels.
- Letting a `Voice` go doesn't stop it, so `const _ = try audio.play(boom)` plays the whole sound. Letting a `Sound` go while it plays plays it to its end.
- Generated tests (11.5) skip functions that use `Audio` or `Microphone`, so a test run plays and records nothing.
- For a maintainer's review (`sound.samples()`, `voice.room()` and `voice.feed`, 2026-12-10): `samples()` gives a copy, so a program that changes it changes no sound, and needs no capability, as a sound is data; `feed` drops what doesn't fit in the voice's half a second rather than failing or waiting, so a program that keeps to `room()` never loses any; `room()` is the frames to 50 ms ahead, not the frames queued.

## Open questions

- Choosing the microphone's rate, instead of its own.
- A voice whose samples a Kavach function makes on the sound device's own thread, with no time ahead: it needs a calling rule that never allocates, which the compiler doesn't have yet.
- Setting an Opus encoder's bit rate, its forward error correction (a packet carrying a lower-quality copy of the one before) and its silence detection (DTX), and decoding that copy in place of a lost packet.
- Encoding what the microphone hears: a recording's `Sound` gives its samples (`samples()`), but its rate may not be one Opus takes.
