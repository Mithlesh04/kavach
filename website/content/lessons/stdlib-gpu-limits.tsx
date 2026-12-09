import Link from "next/link";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import type { LessonDoc } from "@/lib/chapter";
import { Ex, Note, P } from "./parts";
import { ModuleTable } from "./spec-table";

// ---------- GPU Screens › What the GPU can do ----------
//
// Spec 14.24.5: gpu.limits() says what the GPU that draws can do. Its
// values differ from machine to machine, so the sample prints only
// booleans, never a limit or a GPU's name.

const FILE = "14-standard-library/24-gpu.md";
const TESTS = "tests/conformance/14-standard-library";
const list = "m-0 flex list-disc flex-col gap-1.5 pl-5";

export const gpuLimitsDoc: LessonDoc = {
  lead: "GPUs differ in how much they can do. gpu.limits() says it for the GPU that draws, and which GPU that is, so a program chooses what to draw before it draws.",
  simple: <>Before you paint, you check how big your canvas and brushes are. A program asks the GPU the same: how big a picture it takes, how many pictures one pixel may read, and whether it is a real GPU or a slow stand-in.</>,
  minutes: 3,
  before: ["standard-library/gpu-screens"],
  body: (
    <>
      <P>
        Here a program picks the size of a shadow map: small on a software GPU, which draws on the processor, and as
        big as the GPU takes, up to 4096, elsewhere. The sample prints only <C>true</C> or <C>false</C>, so it shows
        nothing of the machine that ran it:
      </P>
      <Ex name="gpu/limits" />
      <ModuleTable file={FILE} number="14.24.5" first="`GpuLimits` field" />
      <ul className={list}>
        <li>These are the GPU&apos;s own limits. Kavach&apos;s own rules still hold where they are smaller: a texture or canvas is at most 8192 pixels each way, and a vertex&apos;s fields are counted as <Link href="/docs/speed/gpu/drawing-triangles/">Drawing triangles</Link> says.</li>
        <li>With no GPU, not even a software one, it is <C>Unavailable</C>, as drawing is.</li>
        <li>It opens the GPU that draws, as a canvas does, so it needs <C>Window</C>. Under <C>kavach test</C>, it is the real GPU&apos;s, as a canvas is.</li>
        <li><C>gpu.devices()[l.device]</C> gives that GPU&apos;s name and kind; listing them needs <C>Gpu</C> (see <Link href="/docs/speed/gpu/choosing-a-gpu/">Choosing a GPU</Link>).</li>
      </ul>
      <Note>
        A GPU&apos;s memory is not among them: the GPU interface Kavach uses doesn&apos;t report it, and reading it
        needs each system&apos;s own calls. It is an open question in the spec.
      </Note>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={`docs/spec/${FILE}`} label="spec 14.24.5 · what the GPU can do" />
        <SrcRef file="stdlib/gpu/devices.kav" line={15} symbol="GpuLimits" />
        <SrcRef file="stdlib/gpu/devices.kav" line={44} symbol="limits" />
        <SrcRef file={`${TESTS}/gpu-limits-say-what-the-gpu-has.kav`} label="tested" />
        <SrcRef file={`${TESTS}/gpu-limits-needs-window.kav`} label="needs Window, tested" />
      </div>
    </>
  ),
};
