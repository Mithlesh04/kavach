import Link from "next/link";
import { CodeBlock } from "@/components/code-block";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import { Terminal } from "@/components/terminal";
import type { LessonDoc } from "@/lib/chapter";
import { loadProject } from "@/lib/samples";
import { H2, P, SpecCode } from "./parts";

// ---------- GPU Screens › A lost GPU ----------
//
// Spec 14.24.6: a GPU can stop working while a program draws; its next
// frame says GpuError.Lost, and the program makes its screens, canvases
// and textures again. A screen opens a window, so the spec's example is
// shown; the story loses the GPU on purpose (KAVACH_FAKE_GPU_LOSS) while
// drawing into a canvas, which opens none.

const FILE = "14-standard-library/24-gpu.md";
const lost = loadProject("gpu/lost", ["src/main.kav"]);
const list = "m-0 flex list-disc flex-col gap-1.5 pl-5";

export const gpuLostDoc: LessonDoc = {
  lead: "A GPU can stop working while a program draws: a driver reset, an unplugged card, a laptop switching GPUs. The program doesn't crash or hang: its next frame is GpuError.Lost, and it makes what it draws with again.",
  simple: <>Imagine the painter suddenly leaves and a new one takes over, with empty hands. Your program is told so at the next picture, hands the new painter fresh canvases and pictures, and goes on.</>,
  minutes: 4,
  before: ["standard-library/gpu-screens"],
  body: (
    <>
      <P>
        Everything the program had in the GPU&apos;s memory is gone with it. A window program handles the loss where it
        asks for a frame. It opens a window, so it is shown here, not run:
      </P>
      <SpecCode file={FILE} number="14.24.6" text={"fn run(win: AppWindow)"} />
      <H2>Losing the GPU on purpose</H2>
      <P>
        For tests, <C>KAVACH_FAKE_GPU_LOSS=n</C> loses the GPU as the program asks for its <C>n</C>th frame, counting
        the frames of every screen and canvas from 1, as a driver reset would. This program draws into a canvas, which
        opens no window, and loses the GPU at its second frame:
      </P>
      <CodeBlock code={lost.files[0].code} file="src/main.kav" />
      <Terminal session={lost.output ?? ""} />
      <H2>What happens</H2>
      <ul className={list}>
        <li><strong className="text-ink">What gives <C>Lost</C>:</strong> <C>frame()</C> of a screen or canvas made on the lost GPU, at once and every time after. <C>canvas.pixels()</C> of one panics with the same reason, as it has no error to give.</li>
        <li><strong className="text-ink">Nothing crashes in between.</strong> A frame had before the loss takes its draws and <C>show()</C> as usual, and none of it reaches the screen. <C>gpu.update</C> of a texture made on the lost GPU changes nothing.</li>
        <li><strong className="text-ink">Made again:</strong> a screen, canvas or texture made after the loss is on the GPU opened again: the same one after a driver reset, or else the next one, as <Link href="/docs/speed/gpu/choosing-a-gpu/">Choosing a GPU</Link> ranks them. Drawing with a texture made before the loss is a panic that says to make it again.</li>
        <li><strong className="text-ink">Pipelines need nothing:</strong> a pipeline is the program&apos;s shaders, not the GPU&apos;s, so it is compiled again for the new GPU at its next draw.</li>
        <li><strong className="text-ink">The program keeps its source data:</strong> pictures, meshes and other lists it draws, as a game keeps its textures&apos; files. A list it holds is sent again from the CPU&apos;s copy; a list whose items were only on the lost GPU can&apos;t be read (<Link href="/docs/speed/gpu/choosing-a-gpu/#a-lost-device-s-memory-is-gone">a lost device&apos;s memory</Link>).</li>
        <li><C>KAVACH_PAR_LOG=1</C> notes the loss and the GPU opened again.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={`docs/spec/${FILE}`} label="spec 14.24.6 · a lost GPU" />
        <SrcRef file="stdlib/gpu/gpu.kav" line={21} symbol="Lost" />
        <SrcRef file="runtime/gpu/src/lost.rs" line={41} symbol="KAVACH_FAKE_GPU_LOSS" label="lost.rs · losing it on purpose" />
        <SrcRef file="tests/conformance/14-standard-library/gpu-a-lost-gpu-is-an-error-to-handle.kav" label="tested" />
      </div>
    </>
  ),
};
