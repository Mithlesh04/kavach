import Link from "next/link";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import type { LessonDoc } from "@/lib/chapter";
import { Ex, Note, P } from "./parts";
import { ModuleTable } from "./spec-table";

// ---------- GPU Screens › Present modes ----------
//
// Spec 14.24.2: gpu.screen(win, present: ...) chooses how a screen's frames
// reach the screen. The sample opens a real window, so it is .shown.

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
        <li>Under <C>kavach test</C>, a screen on a fake window takes any mode and draws nowhere.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={`docs/spec/${FILE}`} label="spec 14.24.2 · present modes" />
        <SrcRef file="docs/decisions/0157-drawing-without-a-usable-gpu.md" label="decision 0157" />
        <SrcRef file="stdlib/gpu/gpu.kav" line={115} symbol="Present" />
        <SrcRef file="stdlib/gpu/gpu.kav" line={120} symbol="screen" />
        <SrcRef file="runtime/gpu/src/present.rs" line={31} symbol="present_mode" label="the fall backs" />
      </div>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={`${TESTS}/gpu-screen-takes-a-present-mode.kav`} label="tested" />
        <SrcRef file={`${TESTS}/gpu-present-mode-is-a-present.kav`} label="only a Present, tested" />
        <SrcRef file={`${TESTS}/gpu-fake-screen-takes-any-present-mode.kav`} label="under kavach test, tested" />
      </div>
    </>
  ),
};
