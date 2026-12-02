import Link from "next/link";
import { CodeBlock } from "@/components/code-block";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import type { LessonDoc } from "@/lib/chapter";
import { specBlock } from "@/lib/spec-tables";
import { Files, H2, P } from "./parts";

// ---------- GPU Screens › Drawing without a usable GPU ----------
//
// Spec 14.24.3: drawing falls back to a software GPU, KAVACH_GPU=software
// chooses one, and low-power chooses the integrated GPU. The sample draws on
// a canvas, which opens no window, and prints only pixels: never a GPU's name.

const FILE = "14-standard-library/24-gpu.md";
const list = "m-0 flex list-disc flex-col gap-1.5 pl-5";

export const softwareGpuDoc: LessonDoc = {
  lead: "Many machines have no GPU a program can draw with: servers, virtual machines, remote desktops. Most still have a software GPU, and Kavach's drawing falls back to it by itself.",
  simple: <>A GPU is a fast painter on its own chip. Some computers don&apos;t have one you can use. A software GPU is the processor pretending to be that painter: much slower, but the picture comes out the same, so your program still works.</>,
  minutes: 4,
  before: ["standard-library/gpu-screens"],
  body: (
    <>
      <P>
        A software GPU draws on the processor, through the same interfaces as a real GPU. Windows 10 and later have
        WARP, through DirectX 12. Linux has Mesa&apos;s llvmpipe (OpenGL) or lavapipe (Vulkan) where they are
        installed. macOS has none.
      </P>
      <H2>It falls back by itself</H2>
      <P>
        When no other GPU opens, screens, canvases, textures and pipelines use a software GPU. No code changes:
      </P>
      <ul className={list}>
        <li>It draws by the same rules as any GPU. As between two real GPUs, a colour where triangles blend may differ by one step.</li>
        <li>It is slower, as the processor draws every pixel. That suits a user interface or a test, and is too slow for most games.</li>
        <li>A screen on it shows in its window as any screen does, so a remote desktop shows it too.</li>
        <li>GPU <C>map</C>s don&apos;t go to it: they run on the CPU, which runs Kavach&apos;s own code faster.</li>
        <li>With no software GPU either, drawing fails with <C>GpuError.Unavailable</C>, saying <C>this machine has no GPU, not even a software one</C>.</li>
        <li><C>KAVACH_PAR_LOG=1</C> prints a line to standard error when drawing falls back, naming the GPU it uses.</li>
        <li><Link href="/docs/standard-library/the-machine/">system.gpus()</Link> lists a software GPU with the kind <C>GpuKind.Software</C>.</li>
      </ul>
      <H2>Choosing it</H2>
      <P>
        <C>[run] gpu = &quot;software&quot;</C> in <C>kavach.toml</C>, or <C>KAVACH_GPU=software</C> for one run, makes the
        first software GPU the program&apos;s GPU, even where a real one is there. Use it to see how a program runs on a
        machine with no GPU, or to draw the same pixels on every test machine:
      </P>
      <Files name="gpu/software" first={["kavach.toml", "src/main.kav"]} />
      <ul className={list}>
        <li>GPU <C>map</C>s go to it too, as to any device a setting names.</li>
        <li>On a machine with no software GPU, the program stops at its start, as for any device a setting names that isn&apos;t there.</li>
      </ul>
      <H2>The low-power GPU</H2>
      <P>
        Many laptops have two GPUs: one inside the processor, which uses less power, and a faster one on its own card.
        Drawing uses the faster one by default. An app that doesn&apos;t need its speed, such as an editor or a chat
        program, saves the battery by asking for the other:
      </P>
      <CodeBlock code={specBlock(FILE, "14.24.3", 1)} file="kavach.toml" lang="toml" />
      <ul className={list}>
        <li><C>low-power</C>, or <C>KAVACH_GPU=low-power</C> for one run, makes the best integrated GPU the program&apos;s GPU. On a machine with none, the system chooses, so <C>low-power</C> is never missing.</li>
        <li>It is a setting of the program, not of one screen: a program&apos;s screens, canvases, textures and pipelines all live on one GPU, and a texture made on one GPU can&apos;t be drawn on another.</li>
        <li>Every value <C>[run] gpu</C> takes is in <Link href="/docs/speed/gpu/choosing-a-gpu/">Choosing a GPU</Link>.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={`docs/spec/${FILE}`} label="spec 14.24.3 · drawing without a usable GPU" />
        <SrcRef file="docs/decisions/0157-drawing-without-a-usable-gpu.md" label="decision 0157" />
        <SrcRef file="runtime/gpu/src/devices.rs" line={272} symbol="gpu" label="the fall back" />
        <SrcRef file="runtime/gpu/src/draw.rs" line={85} label="no GPU at all" />
        <SrcRef file="runtime/gpu/src/choice.rs" line={113} label="low-power" />
        <SrcRef file="tools/cli/tests/gpu_choice.rs" line={105} label="software, tested" />
      </div>
    </>
  ),
};
