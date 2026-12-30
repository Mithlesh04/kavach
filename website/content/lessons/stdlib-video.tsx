import Link from "next/link";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import type { LessonDoc } from "@/lib/chapter";
import { Ex, H2, Note, P, SpecCode } from "./parts";
import { ModuleTable } from "./spec-table";

// ---------- Video ----------
//
// Spec 14.38 and decisions 0214 and 0331: std.video, through Media
// Foundation on Windows and VA-API on Linux. Encoding a canvas draws on the GPU, so that sample is .shown.
// The AAC encoder, a decoder fed bytes that aren't a packet, and the
// encoder's size contract touch no window, camera or screen, so they run.

const FILE = "38-video.md";
const SPEC = `docs/spec/14-standard-library/${FILE}`;
const TESTS = "tests/conformance/14-standard-library";
const list = "m-0 flex list-disc flex-col gap-1.5 pl-5";

export const videoDoc: LessonDoc = {
  lead: "std.video turns pictures drawn into a canvas into compressed video packets, sound into AAC packets, and packets back into pictures to draw, through the system's own video framework. It is built on Windows, and H.264 on Linux.",
  simple: <>A video is a long row of pictures, squeezed so it fits in a small file. <C>std.video</C> hands the squeezing and unsqueezing to the system, which often has a chip in the graphics card made just for it, so Kavach carries no video code of its own.</>,
  minutes: 6,
  before: ["standard-library/gpu-screens", "standard-library/sound"],
  body: (
    <>
      <P>
        An <strong className="text-ink">encoder</strong> takes pictures drawn into a canvas and gives compressed{" "}
        <strong className="text-ink">packets</strong>. Here a game records ten seconds of a replay as H.264. It draws
        on the GPU, so it is shown here, not run:
      </P>
      <Ex name="video/clip.shown" />
      <ModuleTable file={FILE} number="14.38" first="Function or method" heading="Encoding" />
      <ul className={list}>
        <li>A <C>Packet</C> holds the compressed bytes of one picture, the number of that picture from 0 (<C>at</C>), and whether it is a key packet, one a player can start from.</li>
        <li>H.264 plays everywhere, so it is the default. <C>VideoCodec.AV1</C> makes smaller files, where the GPU has an AV1 encoder.</li>
        <li>A key packet comes every 2 seconds, and the first packet is one. The bit rate comes from the size; neither can be set yet.</li>
        <li>The packets come in the order the pictures went in. Putting them into an MP4 or WebM file is a package&apos;s work, not <C>std.video</C>&apos;s.</li>
      </ul>
      <P>
        Width and height are even numbers from 64 to 4,096, and <C>fps</C> is 1 to 240. Another number breaks the
        encoder&apos;s <Link href="/docs/errors/contracts/require/">require</Link>, so known numbers are refused when
        the program is built:
      </P>
      <Ex name="video/odd-size.fails" />
      <H2>Sound for a clip</H2>
      <P>
        A clip&apos;s sound goes next to its pictures as AAC, which every phone and video site plays.{" "}
        <C>video.aac_encoder(rate, channels)</C> turns a <Link href="/docs/standard-library/sound/">Sound</Link> into
        AAC packets of 1,024 frames each:
      </P>
      <Ex name="video/aac" />
      <ul className={list}>
        <li>Half a second at 48,000 frames a second is 24,000 frames: 24 packets, the last one filled out with silence by <C>finish</C>.</li>
        <li>A packet&apos;s <C>at</C> is its first frame&apos;s number, and every AAC packet is a key packet.</li>
        <li>The rate is 44,100 or 48,000, with 1 or 2 channels; another breaks a <C>require</C>.</li>
      </ul>
      <ModuleTable file={FILE} number="14.38" first="Function or method" heading="Sound for a clip" />
      <H2>Decoding</H2>
      <P>
        A <strong className="text-ink">decoder</strong> takes packets in the order a file keeps them and gives each
        picture as a texture to draw, with the <C>at</C> of its packet:
      </P>
      <SpecCode file={`14-standard-library/${FILE}`} number="14.38" text="fn play(" name="main.kav" />
      <ModuleTable file={FILE} number="14.38" first="Function or method" heading="Decoding" />
      <P>Bytes that aren&apos;t a packet of the codec are <C>BadVideo</C>:</P>
      <Ex name="video/bad-packet" />
      <ul className={list}>
        <li>A picture&apos;s texture is read only by the GPU: the program draws it, and <C>sample</C> on it breaks its <C>require</C>.</li>
        <li>Pictures of 8 bits a colour are decoded. A 10-bit stream, such as an HDR video, can be <C>BadVideo</C>.</li>
        <li>To seek, call <C>finish</C>, drop what it gives, and go on from the key packet before the place you want.</li>
      </ul>
      <H2>Where it works</H2>
      <ul className={list}>
        <li><strong className="text-ink">Windows:</strong> Media Foundation, with the GPU&apos;s video hardware when it has some, and Microsoft&apos;s own software encoders when not. Decoding runs on the CPU for now. AV1 decoding needs Microsoft&apos;s AV1 Video Extension. Windows N and KN editions need the Media Feature Pack.</li>
        <li>
          <strong className="text-ink">Linux:</strong> H.264 encoding and decoding through VA-API, the GPU makers&apos;
          video drivers (Intel&apos;s, and Mesa&apos;s for AMD and others). <strong className="text-ink">It has not
          been run on a real driver yet</strong>, only checked by tests without one, so expect rough edges, and please
          tell us how it goes on yours. A call is <C>Unavailable</C> where <C>libva</C> isn&apos;t installed, there is no
          GPU Kavach can open, or the driver has no H.264 encoder or decoder. AV1, and AAC encoding, are{" "}
          <C>Unavailable</C> on Linux for now.
        </li>
        <li><strong className="text-ink">macOS, phones:</strong> later. Until then every <C>encoder</C>, <C>aac_encoder</C> and <C>decoder</C> is <C>Unavailable</C>.</li>
        <li>Encoders and decoders need no capability: they turn data into data. Reading a canvas and making a texture need <C>Window</C>, as all drawing does.</li>
        <li><C>VideoError</C> is <C>Unavailable(reason)</C>, when the system has no encoder or decoder for what was asked, or <C>BadVideo(reason)</C>, when a packet can&apos;t be decoded.</li>
      </ul>
      <Note>Not yet: setting the bit rate or key packet spacing, reading the screen back for a clip of live play, and decoding a file&apos;s AAC sound.</Note>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={SPEC} label="spec 14.38 · std.video" />
        <SrcRef file="docs/decisions/0214-video-through-the-systems-frameworks.md" label="decision 0214" />
        <SrcRef file="docs/decisions/0331-video-through-va-api-on-linux.md" label="decision 0331 · Linux" />
        <SrcRef file="stdlib/video/video.kav" line={101} symbol="pub fn encoder" />
        <SrcRef file="stdlib/video/video.kav" line={138} symbol="pub fn aac_encoder" />
        <SrcRef file="stdlib/video/video.kav" line={197} symbol="pub fn decoder" />
        <SrcRef file={`${TESTS}/a-video-encoder-takes-even-sizes-from-64.kav`} label="sizes, tested" />
        <SrcRef file={`${TESTS}/a-packet-that-isnt-one-is-bad-video.kav`} label="BadVideo, tested" />
        <SrcRef file={`${TESTS}/video-encoders-need-no-capability.kav`} label="no capability, tested" />
      </div>
    </>
  ),
};
