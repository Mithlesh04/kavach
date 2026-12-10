import Link from "next/link";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import type { LessonDoc } from "@/lib/chapter";
import { specTables } from "@/lib/spec-tables";
import { Ex, H2, Note, P } from "./parts";
import { Table } from "./spec-table";

// ---------- Sound › Opus for voice chat ----------
//
// Spec 14.27's Opus part: an OpusEncoder turns samples into packets, an
// OpusDecoder turns packets back into sounds, and Ogg Opus files decode.
// Encoding and decoding touch no device, so the samples run. The table
// is the spec's fourth "Function or method" table, checked by its first
// row.

const FILE = "14-standard-library/27-audio.md";
const TESTS = "tests/conformance/14-standard-library";
const STD = "stdlib/audio/audio.kav";
const list = "m-0 flex list-disc flex-col gap-1.5 pl-5";

function OpusTable() {
  const t = specTables(FILE, "14.27")[3];
  if (!t || !t.rows[0][0].includes("audio.opus_encoder")) throw new Error("spec 14.27: the Opus table moved");
  return <Table header={t.header} rows={t.rows} wrapFirst />;
}

export const opusDoc: LessonDoc = {
  lead: "Opus is the codec voice chat sends. audio.opus_encoder turns 20 ms of speech into a packet of a few dozen bytes, and audio.opus_decoder turns each packet back into a Sound, with a guess for a packet that was lost.",
  simple: <>Speech is too big to send as raw numbers many times a second. Opus squeezes each short slice of it into a tiny packet. On the other side, the packet is opened back into sound. If a packet gets lost on the way, Opus makes up a smooth guess so the listener hears no gap.</>,
  minutes: 4,
  before: ["standard-library/sound"],
  body: (
    <>
      <P>
        One packet of 20 ms of mono sound, encoded and decoded back, then a packet that never came, then bytes that
        aren&apos;t a packet. Nothing plays, so this runs:
      </P>
      <Ex name="audio/opus" />
      <ul className={list}>
        <li>An encoder takes sound at one rate and channel count, and gives one packet per call.</li>
        <li>A decoder gives each packet back as a <C>Sound</C> at 48,000 frames a second, with the packet&apos;s channels: a mono packet gives 1 channel, a stereo one 2.</li>
        <li><strong className="text-ink">A lost packet</strong> is an empty one: <C>dec.decode(Bytes([]))</C> gives the decoder&apos;s guess, as long as the packet before it (20 ms before any), with that packet&apos;s channels (1 before any).</li>
        <li>Bytes that aren&apos;t an Opus packet are <C>BadSound</C>.</li>
        <li>Both run in the program&apos;s own thread and need no capability: a packet is data until it plays. Sending the packets is the program&apos;s own, over <Link href="/docs/networks/sockets/udp/">UDP</Link> for example.</li>
      </ul>
      <OpusTable />
      <H2>One encoder and one decoder per stream</H2>
      <P>
        An encoder and a decoder each keep state from one packet to the next: each packet is made, and read, knowing the
        ones before it. So a stream has one encoder at its sender and one decoder at each listener. Packets are decoded
        in the order they were made, and a lost one is decoded as an empty packet in its place. Putting late packets back
        in order (a jitter buffer) is the program&apos;s job, or a package&apos;s.
      </P>
      <ul className={list}>
        <li>The encoder is tuned for speech (libopus&apos;s VoIP setting), at libopus&apos;s own bit rate for its rate and channels: about 51 kb/s for 20 ms packets of mono at 48,000. It can&apos;t be set yet.</li>
        <li>The rate is 8,000, 12,000, 16,000, 24,000 or 48,000, and the channels 1 or 2. Anything else breaks <C>opus_encoder</C>&apos;s contract.</li>
      </ul>
      <H2>Packet lengths</H2>
      <P>
        A packet holds 2.5, 5, 10, 20, 40 or 60 ms of sound, in whole frames: at 48,000 in stereo, 20 ms is 960 frames,
        1,920 samples. Any other number of samples breaks <C>encode</C>&apos;s contract, so it panics:
      </P>
      <Ex name="audio/opus-length.panics" />
      <H2>Ogg Opus files</H2>
      <ul className={list}>
        <li><C>audio.decode</C> and <C>audio.stream</C> read Ogg Opus files, as they read the other kinds, told apart by their first bytes.</li>
        <li>An Ogg Opus file is read at 48,000 frames a second, as Opus decodes, whatever rate it says its sound first had.</li>
        <li>A file of 3 to 8 channels (surround) keeps them all, turned into Kavach&apos;s <Link href="/docs/standard-library/sound/sound-devices-and-channels/">channel order</Link>. A file whose channels are in no order Ogg Opus names (mapping family 255) keeps the order it has.</li>
      </ul>
      <P>
        A program that uses <C>std.audio</C> holds libopus 1.6.1, under its BSD licence, so a shipped one repeats its
        copyright lines and text, as it does Symphonia&apos;s notice.
      </P>
      <Note>
        Not yet: setting an encoder&apos;s bit rate, its forward error correction and its silence detection. A
        recording&apos;s sound gives its samples (<C>sound.samples()</C>), but its rate may not be one Opus takes.
      </Note>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={`docs/spec/${FILE}`} label="spec 14.27 · Opus" />
        <SrcRef file="docs/decisions/0210-opus-through-libopus.md" label="decision 0210" />
        <SrcRef file={STD} line={241} symbol="pub type OpusEncoder" />
        <SrcRef file={STD} line={271} symbol="pub fn opus_encoder" />
        <SrcRef file={STD} line={279} symbol="pub type OpusDecoder" />
        <SrcRef file="runtime/audio/src/opus.rs" line={170} symbol="pub fn encode" label="libopus, called" />
      </div>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={`${TESTS}/opus-packets-are-data.kav`} label="packets are data, tested" />
        <SrcRef file={`${TESTS}/an-opus-encoder-takes-five-rates.kav`} label="five rates, tested" />
        <SrcRef file={`${TESTS}/an-opus-packet-of-another-length-panics.kav`} label="packet lengths, tested" />
        <SrcRef file={`${TESTS}/bytes-that-are-not-an-opus-packet-are-bad-sound.kav`} label="not a packet, tested" />
      </div>
    </>
  ),
};
