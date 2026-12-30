import Link from "next/link";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import type { LessonDoc } from "@/lib/chapter";
import { specTables } from "@/lib/spec-tables";
import { Ex, Files, H2, Note, P, SpecCode } from "./parts";
import { Table } from "./spec-table";

// ---------- Sound ----------
//
// Spec 14.27. The site's checks must never make a sound or listen to the
// room, so playing and recording are shown (from the spec, or as .shown
// samples); making and reading sounds needs nothing, so those samples
// run, and the compile errors are checked. The spec's tables start
// "Function or method", so each is picked by its place and checked by
// its first row. The clock, devices and Opus have pages of their own.

const FILE = "14-standard-library/27-audio.md";
const TESTS = "tests/conformance/14-standard-library";

function AudioTable({ n, first }: { n: number; first: string }) {
  const t = specTables(FILE, "14.27")[n];
  if (!t || !t.rows[0][0].includes(first)) throw new Error(`spec 14.27: table ${n} no longer starts with ${first}`);
  return <Table header={t.header} rows={t.rows} wrapFirst />;
}

export const soundDoc: LessonDoc = {
  lead: "std.audio plays sound, effects and music, and records what the microphone hears. A sound is data until it plays, so loading or making one needs nothing; playing needs Audio, and recording needs Microphone.",
  simple: <>A sound is a long list of numbers: how far a speaker moves, many thousand times a second. Kavach lets a program read those numbers from a file, or make its own, and play them. The program goes on while the sound plays.</>,
  minutes: 5,
  before: ["agents/capabilities", "standard-library/files"],
  body: (
    <>
      <P>
        Load two sounds, play music on a loop, and an effect on the left. It makes a sound, so it is shown here, not
        run. The compiler checks it:
      </P>
      <Ex name="audio/play.shown" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>audio.decode(bytes)</C> reads a WAV, Ogg Vorbis, Ogg Opus, MP3, AAC or FLAC file, told apart by their first bytes.</li>
        <li><C>audio.play</C> starts the sound and gives a <C>Voice</C> at once: the program doesn&apos;t wait.</li>
        <li><C>volume</C> 0 is silent and 1 the sound as it is; <C>pan</C> -1 is left and 1 right; <C>looped</C> plays it over and over.</li>
        <li>The <C>Voice</C> changes the sound while it plays: <C>set_volume</C>, <C>set_pan</C>, <C>stop</C>.</li>
      </ul>
      <Note>
        The runtime mixes every playing sound on the sound device&apos;s own thread. So a slow frame, or a pause in the
        program, never makes the sound click.
      </Note>
      <P>
        Three pages go further: starting sounds on an exact frame and fading them, in{" "}
        <Link href="/docs/standard-library/sound/sound-at-an-exact-time/">Sound at an exact time</Link>; choosing the
        speakers or microphone, and sounds of up to 8 channels, in{" "}
        <Link href="/docs/standard-library/sound/sound-devices-and-channels/">Sound devices and channels</Link>; and
        packets for voice chat, in <Link href="/docs/standard-library/sound/opus-for-voice-chat/">Opus for voice chat</Link>.
      </P>
      <H2>Sound files</H2>
      <P>
        <C>audio.decode</C> reads the sound files people have: WAV (whole-number samples of 8, 16, 24 or 32 bits, or
        32-bit floats), Ogg Vorbis, Ogg Opus, MP3, AAC (on its own as <C>.aac</C>, or in an MP4 file as <C>.m4a</C>) and FLAC.
        Reading a sound plays nothing, so this runs. The files are tiny, and the program takes them in with{" "}
        <Link href="/docs/tools/embedded-files/">embed</Link>:
      </P>
      <Files name="audio/kinds" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>A file that is cut short is <C>BadSound</C>: one that ends inside a frame, and one with fewer frames than it says it has. FLAC says so in its header, and an MP3 file in its encoder&apos;s tag, as LAME and FFmpeg write.</li>
        <li>An MP3 or AAC file cut between two frames, with no such tag, can&apos;t be told from a shorter file.</li>
        <li>AAC is read in its low-complexity profile, AAC-LC, as nearly all music is. HE-AAC isn&apos;t read yet: it is <C>BadSound</C>.</li>
        <li>A file of more than eight channels keeps its first eight. See <Link href="/docs/standard-library/sound/sound-devices-and-channels/">Sound devices and channels</Link>.</li>
        <li><C>decode</C> holds at most 2<sup>28</sup> samples (1 GiB, about 46 minutes of stereo at 48,000 frames a second). A longer file is <C>BadSound</C>: play it with <C>audio.stream</C>.</li>
      </ul>
      <P>
        The decoders are Symphonia&apos;s, under the MPL-2.0 licence. So a program that uses <C>std.audio</C>, shipped,
        carries the notice Kavach&apos;s own archives carry in <C>NOTICE.txt</C>: Symphonia 0.6.1 is inside, unchanged,
        and its source is at crates.io. It holds libopus 1.6.1 too, under its BSD licence, whose copyright lines and
        text it repeats.
      </P>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/decisions/0193-sound-files-through-symphonia.md" label="decision 0193 · sound files through Symphonia" />
        <SrcRef file={`${TESTS}/mp3-aac-and-flac-files-decode.kav`} label="MP3, AAC and FLAC, tested" />
        <SrcRef file={`${TESTS}/a-cut-mp3-aac-or-flac-file-is-bad-sound.kav`} label="cut files, tested" />
      </div>
      <H2>Long music: streaming</H2>
      <P>
        <C>audio.decode</C> holds the whole sound in memory, which is right for short effects. For long music,{" "}
        <C>audio.stream(path)</C> plays a sound file of any kind <C>decode</C> reads, while reading it a piece at a time. It takes{" "}
        <C>volume</C>, <C>pan</C> and <C>looped</C> as <C>play</C> does, and gives a <C>Voice</C> the same way. It reads
        a file, so it needs <C>Fs.read</C> as well as <C>Audio</C>.
      </P>
      <P>
        It opens the file before anything plays, so a file that is missing, or isn&apos;t a sound, is{" "}
        <C>BadSound</C>, even on a machine with no sound device:
      </P>
      <Ex name="audio/stream-missing" />
      <H2>Where a voice is</H2>
      <P>
        <C>voice.position_ms()</C> says how far a voice has played, in milliseconds from its sound&apos;s start.{" "}
        <C>voice.seek(ms)</C> moves it there: for a music player&apos;s bar, or a game&apos;s music that picks up where
        it left off. This plays a song, so it is shown here, not run:
      </P>
      <SpecCode file={FILE} number="14.27" text={"fn skip_ahead"} name="main.kav" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>After <C>seek(ms)</C>, <C>position_ms()</C> gives <C>ms</C> at once. A streamed file is read from the new place, and the frame asked for is the first heard, even inside a compressed file&apos;s frame.</li>
        <li>Past the end, a looped voice starts again from its start, and any other voice ends at once.</li>
        <li>For a looped voice, the position counts from the start of this time through. For a voice from <C>audio.voice</C>, it is how long the voice has played, and <C>seek</C> does nothing.</li>
        <li>A voice that has ended, or was stopped, gives 0, not its length.</li>
        <li>Both need <C>Audio</C>, as every <C>Voice</C> method does.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="stdlib/audio/audio.kav" line={78} symbol="pub fn position_ms" />
        <SrcRef file="stdlib/audio/audio.kav" line={85} symbol="pub fn seek" />
        <SrcRef file={`${TESTS}/seeking-a-voice-needs-audio.kav`} label="seeking needs Audio, tested" />
      </div>
      <H2>Voices you fill</H2>
      <P>
        <C>audio.voice()</C> gives a voice whose sound the program makes itself, a frame at a time: a synthesizer, or an
        engine&apos;s hum that follows its speed. Each frame of the program&apos;s loop, <C>voice.fill(state, next)</C>{" "}
        calls <C>next</C> for every sound frame the voice has room for, about 50 ms ahead. This plays a tone, so it is
        shown here, not run:
      </P>
      <SpecCode file={FILE} number="14.27" text={"audio.voice()"} name="tone.kav" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>next</C> takes the state and gives the state after the frame, then its left and right, as <C>Float32</C>s.</li>
        <li>The state goes from one call to the next, so a function can keep a phase, a filter or an envelope.</li>
        <li>The voice plays 48,000 frames a second. If the program stops calling <C>fill</C>, it goes quiet when its queue runs out, and starts again when called.</li>
      </ul>
      <H2>Voices fed a block at a time</H2>
      <P>
        A mixer written in Kavach makes its sound a block of frames at a time, not a frame a call. Each frame of the
        program&apos;s loop, <C>voice.room()</C> says how many frames the voice needs to be about 50 ms ahead, and{" "}
        <C>voice.feed(samples)</C> hands a block over, left and right taking turns. Neither waits, so the mixer keeps
        ahead of the speaker without holding up the frame. <C>fill</C> is the same two steps, a frame from each call of{" "}
        <C>next</C>. This plays sound, so it is shown here, not run:
      </P>
      <Ex name="audio/feed.shown" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>Both work on a voice from <C>audio.voice()</C>. For any other voice, or one stopped, <C>room()</C> is 0 and <C>feed</C> does nothing. Both need <C>Audio</C>.</li>
        <li>A voice holds up to half a second (24,000 frames). Samples past that are dropped, so a program that keeps to <C>room()</C> never loses any.</li>
        <li>Samples that aren&apos;t whole frames of two (an odd count) break <C>feed</C>&apos;s contract: a panic.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="stdlib/audio/audio.kav" line={116} symbol="pub fn room" />
        <SrcRef file="stdlib/audio/audio.kav" line={123} symbol="pub fn feed" />
        <SrcRef file="runtime/audio/src/lib.rs" line={394} symbol="pub fn voice_feed" />
        <SrcRef file={`${TESTS}/feeding-a-voice-needs-audio.kav`} label="needs Audio, tested" />
      </div>
      <H2>A sound made from numbers</H2>
      <P>
        <C>audio.sound(samples, rate, channels)</C> makes a sound from a list of <C>Float32</C>s, each from -1 to 1.
        This one is a beep of 440 Hz, the A that orchestras tune to, as a square wave: up for half of each wave, down
        for the other half. Making it plays nothing, so it runs:
      </P>
      <Ex name="audio/tone" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>rate</C> is frames a second, 1,000 to 384,000. A frame is one sample of each channel.</li>
        <li><C>channels</C> is 1 to 8, taking turns. With 2, left and right: left, right, left, right.</li>
        <li><C>frames</C>, <C>rate</C> and <C>channels</C> are fields; <C>seconds()</C> is how long it lasts.</li>
      </ul>
      <P>
        <C>sound.samples()</C> gives the samples back, <C>frames * channels</C> of them, the channels taking turns as{" "}
        <C>audio.sound</C> takes them. It works on any sound, a decoded file or a recording&apos;s take alike, so a
        mixer, an effect or an encoder can be written in Kavach. It is a copy, and a sound is data, so it needs no
        capability:
      </P>
      <Ex name="audio/sound-samples" />
      <SrcRef file={`${TESTS}/sound-samples-are-its-frames-channels-taking-turns.kav`} label="samples(), tested" />
      <P>
        So a stereo sound needs an even number of samples. Three can&apos;t be stereo, and when the compiler knows
        the samples, as here, that is a compile error:
      </P>
      <Ex name="audio/odd-stereo.fails" />
      <P>
        Every number with a range is checked the same way, by a{" "}
        <Link href="/docs/errors/contracts/require/">require</Link>, so a wrong one panics before any sound plays:
      </P>
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>volume</C> from 0 to 4 and <C>pan</C> from -1 to 1, in <C>play</C>, <C>stream</C>, <C>voice</C>, <C>set_volume</C>, <C>set_pan</C> and <C>ramp</C>.</li>
        <li><C>at</C> 0 or more, in <C>play</C>; <C>seconds</C> from 0 to 3,600, in <C>ramp</C>.</li>
        <li><C>seconds</C> above 0 and at most 3,600, in <C>record</C>.</li>
        <li>In <C>sound</C>: <C>rate</C> from 1,000 to 384,000, <C>channels</C> 1 to 8, and samples that make whole frames.</li>
        <li>In <C>feed</C>: samples that make whole frames of two.</li>
      </ul>
      <SrcRef file="stdlib/audio/audio.kav" line={133} symbol="pub fn voice" label="the requires, in audio.kav" />
      <H2>When it fails</H2>
      <P>
        <C>AudioError</C> has two cases. <C>BadSound(reason)</C>: the bytes aren&apos;t a sound file Kavach reads.{" "}
        <C>Unavailable(reason)</C>: nothing can play, as on a server with no sound device; or the output took no new
        voice for two seconds; or no device has the name asked for.
      </P>
      <P>
        On Linux, Kavach opens ALSA&apos;s library, <C>libasound.so.2</C>, only when a program first plays or records
        sound. So <C>kavach</C> and every program without sound start on a machine without it, and on such a machine
        the first sound call fails with <C>Unavailable</C>, its reason saying ALSA&apos;s sound library can&apos;t be loaded. Desktop Linux has it;
        PulseAudio and PipeWire play through it as before.
      </P>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/decisions/0151-alsa-loaded-on-first-use.md" label="decision 0151 · ALSA loaded on first use" />
        <SrcRef file="runtime/audio/src/alsa.rs" line={117} symbol="can't be loaded" label="where ALSA is opened" />
        <SrcRef file="runtime/audio/Cargo.toml" label="ALSA on Linux, cpal elsewhere" />
      </div>
      <Ex name="audio/not-a-sound" />
      <H2>Playing needs Audio</H2>
      <P>
        Sound reaches the people near the machine, so playing it is a capability. A <C>pub</C> function that plays
        must say <C>uses Audio</C>:
      </P>
      <Ex name="audio/needs-audio.fails" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>Letting a <C>Voice</C> go doesn&apos;t stop it, so <C>const _ = try audio.play(boom)</C> plays the whole sound.</li>
        <li>Letting a <C>Sound</C> go while it plays plays it to its end.</li>
        <li>Voices add up. A soft limiter keeps the sum between -1 and 1: see <Link href="/docs/standard-library/sound/sound-at-an-exact-time/#how-the-mixer-adds-voices">how the mixer adds voices</Link>.</li>
        <li>Generated tests skip functions that use <C>Audio</C> or <C>Microphone</C>, so a test run plays and records nothing.</li>
      </ul>
      <H2>Recording</H2>
      <P>
        <C>audio.record(seconds)</C> records a clip and waits for it. <C>audio.listen()</C> starts recording and gives
        a <C>Recording</C> at once; each <C>take()</C> gives what was heard since the one before, so a loop can show a
        level meter or send the voice on. It records the room, so it is shown here, not run:
      </P>
      <SpecCode file={FILE} number="14.27" text={"audio.listen("} name="main.kav" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>It records the system&apos;s default microphone, or the input named by <C>device:</C>, at its own rate and with its first two channels.</li>
        <li>What it hears is a <C>Sound</C>, like any other: play it, or read its samples.</li>
        <li>Between takes it keeps up to 60 seconds; past that, what it hears is dropped until the next take.</li>
        <li><C>rec.stop()</C> stops it, and letting a <C>Recording</C> go stops it too.</li>
      </ul>
      <AudioTable n={1} first="audio.listen(" />
      <P>
        What is said near the machine is private, so recording is a capability of its own. A <C>pub</C> function that
        records must say <C>uses Microphone</C>:
      </P>
      <Ex name="audio/needs-microphone.fails" />
      <H2>AAC packet by packet</H2>
      <P>
        A video file&apos;s sound comes as AAC packets. <C>audio.aac_decoder(config)</C> makes a decoder for one stream,
        from the bytes the file says its sound is, and <C>decode</C> gives each packet&apos;s sound. It needs no
        capability and no sound device:
      </P>
      <Ex name="audio/aac-decoder" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>Each packet gives 1,024 frames at the stream&apos;s rate, with its channels.</li>
        <li>A decoder keeps state from one packet to the next, so decode a stream&apos;s packets in order, with one decoder. After a seek, make a new one.</li>
        <li>Only AAC-LC with 1 or 2 channels is read; another kind is <C>BadSound</C>.</li>
      </ul>
      <H2>Every function and method</H2>
      <AudioTable n={0} first="audio.decode" />
      <H2>Not yet</H2>
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>Choosing the microphone&apos;s rate, instead of its own.</li>
        <li>A voice whose sound a Kavach function makes on the sound device&apos;s own thread, with no time ahead.</li>
        <li>HE-AAC files.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={`docs/spec/${FILE}`} label="spec 14.27 · std.audio" />
        <SrcRef file={`${TESTS}/sounds-are-data-until-played.kav`} label="sounds as data, tested" />
        <SrcRef file={`${TESTS}/playing-sound-needs-audio.kav`} label="Audio, tested" />
        <SrcRef file={`${TESTS}/recording-needs-microphone.kav`} label="Microphone, tested" />
        <SrcRef file={`${TESTS}/streaming-sound-reads-its-file.kav`} label="streaming, tested" />
        <SrcRef file={`${TESTS}/a-missing-stream-is-bad-sound.kav`} label="a missing stream, tested" />
        <SrcRef file="stdlib/audio/audio.kav" label="audio.kav" />
        <SrcRef file="runtime/audio/src/mixer.rs" label="the mixer" />
        <SrcRef file="docs/decisions/0114-sound-through-cpal.md" label="decision 0114" />
      </div>
    </>
  ),
};
