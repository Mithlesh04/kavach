import Link from "next/link";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import type { LessonDoc } from "@/lib/chapter";
import { Ex, H2, Note, P } from "./parts";
import { ModuleTable } from "./spec-table";

// ---------- GPU Screens › Present modes ----------
//
// Spec 14.24.2: gpu.screen(win, present: ...) chooses how a screen's frames
// reach the screen, latency: how many wait, hdr: brighter than white, and
// the screen says the mode and format it got. The samples open a real window, so they are .shown.

const FILE = "14-standard-library/24-gpu.md";
const TESTS = "tests/conformance/14-standard-library";
const list = "m-0 flex list-disc flex-col gap-1.5 pl-5";

export const presentModesDoc: LessonDoc = {
  lead: "By default a screen shows its frames at the screen's rate. A game that measures its own speed, or a tool that wants its newest picture at once, chooses another present mode when it makes the screen.",
  simple: <>A screen shows a new picture many times a second, like a flip book with a fixed speed. Normally your program waits its turn for each page. A present mode says what to do instead: skip pictures nobody would see, or show each one the moment it is ready.</>,
  minutes: 3,
  before: ["standard-library/gpu-screens"],
  body: (
    <>
      <P>
        <C>present:</C> is a named argument of <C>gpu.screen</C>, and <C>Present</C> is a union from <C>std.gpu</C>:
      </P>
      <Ex name="gpu/present-mode.shown" />
      <Note>This program opens a real window, so this site doesn&apos;t run it. The compiler checks it.</Note>
      <ModuleTable file={FILE} number="14.24.2" first="`Present`" />
      <ul className={list}>
        <li>A mode the GPU lacks falls back as the table says, with no error. So a program asking for <C>Mailbox</C> runs everywhere, at the screen&apos;s rate where it must.</li>
        <li>A loop that doesn&apos;t wait draws as fast as the GPU can, and spends power on pictures nobody sees. A user interface that draws only when something changed (<C>Redraw</C>) keeps <C>Vsync</C>.</li>
        <li>A <Link href="/docs/standard-library/gpu-screens/drawing-for-user-interfaces/">canvas</Link> has no present mode: its frames never wait.</li>
        <li>Under <C>kavach test</C>, a screen on a fake window takes any mode and draws nowhere. It takes any latency too, and reports the mode it asked for and the format <C>&quot;Bgra8UnormSrgb&quot;</C>. It has no HDR: <C>screen.hdr</C> is <C>false</C>.</li>
      </ul>
      <H2>The mode and format a screen got</H2>
      <P>
        <C>screen.present_mode</C> is the mode the screen got: the one asked for, or the one it fell back to.{" "}
        <C>screen.format</C> is the colour format of its pictures, as <C>wgpu</C> names it. A screen takes an sRGB
        format where the GPU offers one, so colours look as they should: <C>&quot;Bgra8UnormSrgb&quot;</C> on most
        systems. Both stay the same while the screen lives, even as the window changes size.
      </P>
      <H2>Frames waiting to be shown</H2>
      <P>
        While the GPU draws one picture, the ones before it may wait to be shown. <C>latency:</C> is how many may wait
        at most: 1 to 3, and 2 when left out. Another number is a panic.
      </P>
      <ul className={list}>
        <li>With 1, a picture is drawn only once the one before it is shown. What the player does shows a refresh sooner, and the GPU sometimes waits: for a fighting game.</li>
        <li>With 3, the GPU waits least, and each picture shows later.</li>
        <li>The system takes it as the most it should keep waiting. Some keep one picture more, and the window system may add its own. A screen doesn&apos;t read back what it got.</li>
        <li>A canvas has no latency: its frames are drawn when they are shown.</li>
      </ul>
      <Ex name="gpu/screen-got.shown" />
      <Note>This program opens a real window, so this site doesn&apos;t run it, and never prints what a machine&apos;s screen got. The compiler checks it.</Note>
      <H2>HDR screens</H2>
      <P>
        An ordinary screen shows colours up to white, 1.0. A monitor in HDR shows brighter ones: the sun, a spark, a
        lamp at night. <C>hdr: true</C> asks for a screen whose pictures keep colours past 1.0, and{" "}
        <C>screen.hdr</C> says whether it got one:
      </P>
      <Ex name="gpu/hdr.shown" />
      <Note>This program opens a real window, so this site doesn&apos;t run it. The compiler checks it.</Note>
      <ul className={list}>
        <li>An HDR screen&apos;s pictures are 16-bit floats, linear, in sRGB&apos;s colours (scRGB): <C>screen.format</C> is <C>&quot;Rgba16Float&quot;</C>. A colour of 1.0 is the white an ordinary screen shows, and 4.0 is four times as bright, as far as the monitor goes. So a picture drawn for an ordinary screen looks the same on an HDR one.</li>
        <li>Fitting a scene&apos;s colours to what the monitor shows (tone mapping) is the program&apos;s job: a game draws its lit scene into a <Link href="/docs/standard-library/gpu-screens/drawing-for-user-interfaces/#canvases-of-floats">canvas of floats</Link>, then into the screen through a fragment fn of its own.</li>
        <li>A screen gets HDR only when the system shows the window&apos;s monitor in HDR now (on Windows, with <strong className="text-ink">Use HDR</strong> on in the display settings) and the GPU offers scRGB for the window. Anywhere else it falls back, with no error, to an ordinary screen: <C>screen.hdr</C> is <C>false</C>, and a colour past 1.0 shows as white. A program never turns a monitor&apos;s HDR on.</li>
        <li>Windows and macOS say whether a monitor is in HDR. Linux&apos;s window systems don&apos;t say yet, so a screen there gets no HDR.</li>
        <li><C>screen.hdr</C> stays as it is while the screen lives. When the window moves to another monitor, or HDR is turned off, the system shows the pictures as well as that monitor can; a new screen asks again.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={`docs/spec/${FILE}`} label="spec 14.24.2 · present modes" />
        <SrcRef file="docs/decisions/0157-drawing-without-a-usable-gpu.md" label="decision 0157" />
        <SrcRef file="stdlib/gpu/gpu.kav" line={115} symbol="Present" />
        <SrcRef file="stdlib/gpu/gpu.kav" line={120} symbol="screen" />
        <SrcRef file="runtime/gpu/src/present.rs" line={32} symbol="present_mode" label="the fall backs" />
        <SrcRef file="stdlib/gpu/gpu.kav" line={30} symbol="present_mode" label="what it got" />
        <SrcRef file="stdlib/gpu/gpu.kav" line={39} symbol="hdr" label="screen.hdr" />
        <SrcRef file="runtime/gpu/src/present.rs" line={34} label="present.rs · HDR or not" />
      </div>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={`${TESTS}/gpu-screen-takes-a-present-mode.kav`} label="tested" />
        <SrcRef file={`${TESTS}/gpu-present-mode-is-a-present.kav`} label="only a Present, tested" />
        <SrcRef file={`${TESTS}/gpu-fake-screen-takes-any-present-mode.kav`} label="under kavach test, tested" />
        <SrcRef file={`${TESTS}/gpu-screen-latency-is-1-to-3.kav`} label="latency, tested" />
        <SrcRef file={`${TESTS}/gpu-screen-reports-its-present-mode-and-format.kav`} label="mode and format, tested" />
        <SrcRef file={`${TESTS}/gpu-hdr-screen-falls-back-to-sdr.kav`} label="HDR falls back, tested" />
        <SrcRef file={`${TESTS}/gpu-fake-screen-has-no-hdr.kav`} label="no HDR under test, tested" />
      </div>
    </>
  ),
};
