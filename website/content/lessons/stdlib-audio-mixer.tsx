import { CodeBlock } from "@/components/code-block";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import { Terminal } from "@/components/terminal";
import type { LessonDoc } from "@/lib/chapter";
import { loadProject } from "@/lib/samples";
import { Ex, H2, Note, P, SpecCode } from "./parts";
import { ModuleTable, Table } from "./spec-table";

// ---------- Sound › Sound at an exact time, and Sound devices and channels ----------
//
// Spec 14.27: the sound clock (audio.now, play(at:)), voice.ramp, the
// limiter and the resampler; then the outputs and inputs, use_output,
// and sounds of up to 8 channels. The site never plays sound and never
// lists the machine's own devices: playing is shown from the spec, and
// the device list runs on KAVACH_FAKE_SOUND_DEVICES, a list the spec
// gives for tests, so it prints made-up names only.

const FILE = "14-standard-library/27-audio.md";
const TESTS = "tests/conformance/14-standard-library";
const STD = "stdlib/audio/audio.kav";
const RT = "runtime/audio/src";
const list = "m-0 flex list-disc flex-col gap-1.5 pl-5";
const devices = loadProject("audio/devices", ["src/main.kav"]);

export const soundTimeDoc: LessonDoc = {
  lead: "audio.now() reads the sound clock, and audio.play(sound, at: frame) starts a voice on that frame, exact to the sample. voice.ramp(volume, seconds) fades a voice with no click.",
  simple: <>Music in a game must keep the beat. If each drum hit starts &quot;as soon as the program gets to it&quot;, the beats wobble. So Kavach counts the sound it makes, frame by frame, like a metronome, and a program says &quot;play this drum on frame 48,000&quot;. It lands there exactly.</>,
  minutes: 4,
  before: ["standard-library/sound"],
  body: (
    <>
      <P>
        Two drum beats half a second apart, and music that fades in under them. It plays sound, so it is shown here,
        not run. The compiler checks it:
      </P>
      <Ex name="audio/exact-time.shown" />
      <ul className={list}>
        <li><C>audio.now()</C> is the sound clock: the frame the mixer makes next, counted at 48,000 frames a second since the sound output opened. The first call opens it. Where nothing can play, it is 0.</li>
        <li><C>audio.play(sound, at: frame)</C> starts the voice so its first frame is heard on that frame, exact to the sample, however late in the program&apos;s frame it asked. <C>at: 0</C>, the default, starts it at once, and so does a frame the mixer has made already.</li>
        <li>Start a little ahead, as the sample does with 0.1 s: the voices need time to reach the mixer.</li>
      </ul>
      <P>
        The clock counts the frames the mixer makes, a little before the speaker plays them. So every voice is late by
        the same short time, and voices keep their places to each other.
      </P>
      <H2>Fading: ramp</H2>
      <P>
        <C>voice.ramp(volume, seconds)</C> moves a voice&apos;s volume in a straight line to <C>volume</C> over{" "}
        <C>seconds</C>, a small step every frame. So a fade in, a fade out, or a crossfade of two voices never clicks.
      </P>
      <ul className={list}>
        <li>The ramp starts from the volume the voice has at the next frame the mixer makes. For a voice not started yet, it starts from the voice&apos;s first frame.</li>
        <li>A new ramp, or <C>set_volume</C>, takes over from wherever the volume is.</li>
        <li><C>volume</C> goes from 0 to 4 and <C>seconds</C> from 0 to 3,600. A known number outside is a compile error:</li>
      </ul>
      <Ex name="audio/ramp-range.fails" />
      <P>
        The clock tells when sound plays, so reading it needs <C>Audio</C>, as every <C>Voice</C> method does:
      </P>
      <Ex name="audio/clock-needs-audio.fails" />
      <H2>How the mixer adds voices</H2>
      <ul className={list}>
        <li><strong className="text-ink">Any number of voices</strong> play at once. The mixer&apos;s list grows as more play, made on the program&apos;s side before it is needed, so the sound thread never waits. Each voice costs time on the sound thread, so a game with many keeps them short, or stops the quiet ones.</li>
        <li><strong className="text-ink">A soft limiter</strong> keeps the sum between -1 and 1 without the hard edge of clipping. A sample up to 0.9 is left as it is. One above it is bent toward 1 and never passes it: <C>0.9 + 0.1 * tanh((x - 0.9) / 0.1)</C>, and the same below 0. It looks at each sample alone, so it never makes the sound around a loud one quieter.</li>
        <li><strong className="text-ink">Other rates.</strong> A sound, a streamed file or a filled voice at another rate than the device&apos;s is played at the device&apos;s rate through a windowed-sinc filter: 16 frames around the place played, weighed by a Kaiser window (β 6), cut at 0.9 of half the sound&apos;s rate. At the device&apos;s own rate, frames play as they are. A sound of more than about 1.1 times the device&apos;s rate (96,000 on a 48,000 device) can fold some of its highest sound down where it is heard.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={`docs/spec/${FILE}`} label="spec 14.27 · sound at an exact time" />
        <SrcRef file={STD} line={151} symbol="pub fn now" />
        <SrcRef file={STD} line={142} symbol="pub fn play" />
        <SrcRef file={STD} line={57} symbol="pub fn ramp" />
        <SrcRef file={`${RT}/mixer.rs`} line={130} symbol="pub fn limit" label="the limiter" />
        <SrcRef file={`${RT}/resample.rs`} line={102} symbol="fn blend" label="the resampler" />
        <SrcRef file={`${TESTS}/reading-the-sound-clock-needs-audio.kav`} label="clock needs Audio, tested" />
        <SrcRef file={`${TESTS}/ramping-a-voice-needs-audio.kav`} label="ramp needs Audio, tested" />
      </div>
    </>
  ),
};

const channelRows = [
  ["0", "front left", "the left, as it is"],
  ["1", "front right", "the right, as it is"],
  ["2", "centre", "both, at -3 dB (times 0.707)"],
  ["3", "low-frequency", "left out"],
  ["4", "back left", "the left, at -3 dB"],
  ["5", "back right", "the right, at -3 dB"],
  ["6", "side left", "the left, at -3 dB"],
  ["7", "side right", "the right, at -3 dB"],
];

export const soundDevicesDoc: LessonDoc = {
  lead: "audio.outputs() and audio.inputs() list the sound devices, the default first; audio.use_output(name) moves all sound to one. A sound has up to 8 channels, for 5.1 and 7.1 speakers.",
  simple: <>A computer may have speakers, headphones and a USB headset all at once. Sound goes to the one the system calls its default. A settings screen lets the person choose another, and the program remembers it by name.</>,
  minutes: 4,
  before: ["standard-library/sound"],
  body: (
    <>
      <P>
        A settings screen lists the outputs and moves the sound to the one saved last time. This is the spec&apos;s
        example. It reads the machine&apos;s own devices, so it is shown here, not run:
      </P>
      <SpecCode file={FILE} number="14.27" text={"fn choose_output"} name="settings.kav" />
      <ModuleTable file="27-audio.md" number="14.27" first="Function" />
      <P>
        <C>audio.listen(device: name)</C> and <C>audio.record(seconds, device: name)</C> record from one input. Without
        a name, or with <C>&quot;&quot;</C>, they use the system&apos;s default microphone.
      </P>
      <H2>When devices change</H2>
      <ul className={list}>
        <li>The program has one mix, played on one output. Moving keeps every voice, its place and its volume; the sound clock goes on counting and never goes back. The sound may stop for a moment while the new output opens.</li>
        <li>Without <C>use_output</C>, sound follows the system&apos;s default: plug in headphones the system makes its default, and the sound moves there.</li>
        <li>When the output in use goes away (headphones pulled out, a USB device unplugged), the sound moves to the system&apos;s default. With nothing left, voices go on and end on time, unheard, and the sound comes back when an output does. The program isn&apos;t told; <C>audio.outputs()</C> lists what is there now.</li>
        <li>Names are the system&apos;s own: the name Windows and macOS show, and ALSA&apos;s on Linux (<C>default</C>, <C>hw:CARD=PCH,DEV=0</C>). Of two devices with one name, the first listed is used.</li>
        <li>A device&apos;s channels are what the system&apos;s settings give it on Windows and macOS: 2 for stereo, 6 for 5.1, 8 for 7.1. On Linux, ALSA&apos;s surround devices have their own (<C>surround51</C> 6, <C>surround71</C> 8), and every other device 2.</li>
      </ul>
      <H2>A made-up list, for tests</H2>
      <P>
        <C>KAVACH_FAKE_SOUND_DEVICES</C> replaces the list with its own: entries split by <C>;</C>, each{" "}
        <C>output:channels:name</C> or <C>input:channels:name</C>. The name comes last, so it may hold <C>:</C>. An entry
        that doesn&apos;t read so is left out. This lists only made-up devices, so it runs:
      </P>
      <CodeBlock code={devices.files[0].code} file="src/main.kav" />
      <Terminal session={devices.output ?? ""} />
      <P>
        A fake entry with a real device&apos;s name opens that device with the entry&apos;s channels, so{" "}
        <C>output:6:null</C> plays 5.1 into ALSA&apos;s <C>null</C> device. Any other fake entry can&apos;t be opened.
      </P>
      <H2>More than two channels</H2>
      <P>
        <C>audio.sound</C> takes 1 to 8 channels, taking turns. A sound file of more than eight keeps its first eight.
        This 5.1 sound is heard only from the centre. Making it plays nothing, so it runs:
      </P>
      <Ex name="audio/surround" />
      <P>
        The channels come in the order WAV and FLAC files keep them, and every file kind is turned into it. 5.1 is the
        first six, 7.1 all eight. On an output that lacks a channel, it is folded into the front two:
      </P>
      <Table header={["Channel", "Speaker", "On a stereo output, goes into"]} rows={channelRows} />
      <ul className={list}>
        <li>On an output of 6 or 8 channels, each channel plays on that channel of the output, and a 7.1 sound&apos;s sides play on a 5.1 output&apos;s backs.</li>
        <li>A sound of 1 or 2 channels plays on the front two, as on stereo speakers.</li>
        <li><C>pan</C> moves only sounds of 1 or 2 channels; with more, each channel plays where it belongs.</li>
        <li>A file played with <C>audio.stream</C> is folded into two channels, as above, as it is read.</li>
      </ul>
      <Note>
        Not yet: choosing the microphone&apos;s rate, instead of its own.
      </Note>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={`docs/spec/${FILE}`} label="spec 14.27 · choosing the device" />
        <SrcRef file={STD} line={206} symbol="pub type SoundDevice" />
        <SrcRef file={STD} line={224} symbol="pub fn outputs" />
        <SrcRef file={STD} line={235} symbol="pub fn use_output" />
        <SrcRef file={`${RT}/devices.rs`} line={20} symbol="pub fn list" label="the list, or the fake one" />
        <SrcRef file={`${RT}/mixer.rs`} line={226} symbol="fn fold" label="folding channels" />
      </div>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={`${TESTS}/choosing-an-output-needs-audio.kav`} label="needs Audio, tested" />
        <SrcRef file={`${TESTS}/a-sound-has-one-to-eight-channels.kav`} label="1 to 8 channels, tested" />
        <SrcRef file={`${TESTS}/a-sound-file-keeps-up-to-eight-channels.kav`} label="files keep eight, tested" />
      </div>
    </>
  ),
};
