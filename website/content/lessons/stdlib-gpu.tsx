import Link from "next/link";
import { Explainer } from "@/components/explain/explainer";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import type { LessonDoc } from "@/lib/chapter";
import { Ex, H2, Note, P, SpecCode } from "./parts";
import { ModuleTable } from "./spec-table";

// ---------- GPU Screens ----------
//
// Its programs open windows and draw with the GPU, so this site shows
// them from the spec and doesn't run them; the opacity sample draws into
// a canvas, which opens no window, so it runs. Drawing triangles with
// pipelines (spec 15.3) has its own page under GPU.

const FILE = "14-standard-library/24-gpu.md";

export const gpuScreenDoc: LessonDoc = {
  lead: "std.gpu draws into a window with the GPU: a screen for the window, a frame for each picture, cleared and shown at the screen's rate, with triangles drawn by gpu fns written in Kavach.",
  simple: <>A window is a frame on the screen; the GPU is the fast painter that fills it. Each picture is painted on a fresh canvas and then shown, many times a second, which is how games and animations move.</>,
  minutes: 4,
  before: ["standard-library/windows"],
  body: (
    <>
      <SpecCode file={FILE} number="14.24" text={"gpu.screen(win)"} name="main.kav" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>gpu.screen(win)</C> gives what draws into the window, using the program&apos;s GPU.</li>
        <li><C>screen.frame()</C> gives the next picture, as big as the window is now. By default it waits for the screen&apos;s next refresh when the last picture isn&apos;t shown yet (vsync), so the loop runs at the screen&apos;s rate. <Link href="/docs/standard-library/gpu-screens/present-modes/">Present modes</Link> change that. In every present mode it is a <Link href="/docs/concurrency/taking-turns/">wait</Link>: the other tasks that are ready take their turn first.</li>
        <li><C>frame.clear(r, g, b)</C> fills it with one color, each part from 0 to 1, and <C>frame.show()</C> puts it on the screen. A frame never shown is thrown away.</li>
        <li><C>frame.clear(r, g, b, a)</C> also gives the opacity <C>a</C>, from 0 to 1. Left out, it is 1: fully opaque.</li>
        <li>Drawing changes the program&apos;s own windows, so it needs <C>Window</C>.</li>
        <li>With no GPU, drawing uses a <Link href="/docs/standard-library/gpu-screens/drawing-without-a-usable-gpu/">software GPU</Link>. Where there is not even one, or the window can&apos;t be drawn into, it fails with <C>GpuError.Unavailable(reason)</C>. So does a frame of a minimized window; the next <C>frame()</C> tries again. A KTX2 file that can&apos;t be read is <C>GpuError.BadTexture(reason)</C>. A GPU that stops working while the program draws is <C>GpuError.Lost(reason)</C>: see <Link href="/docs/standard-library/gpu-screens/a-lost-gpu/">A lost GPU</Link>.</li>
        <li><C>gpu.limits()</C> says what the GPU that draws can do: see <Link href="/docs/standard-library/gpu-screens/what-the-gpu-can-do/">What the GPU can do</Link>.</li>
      </ul>
      <P>
        A private function may leave its <C>uses</C> out, and the compiler works it out. A <C>pub</C> one must say it, so
        a function that draws for other modules names <C>Window</C>:
      </P>
      <Ex name="gpu/screen-needs-window.fails" />
      <H2>Every function and method</H2>
      <ModuleTable file="24-gpu.md" number="14.24" first="Function or method" />
      <H2>Clearing with an opacity</H2>
      <P>
        Below 1, what is behind shows through a{" "}
        <Link href="/docs/standard-library/windows/windows-for-applications/#transparency">transparent window</Link>, and a
        canvas keeps the opacity in its pixels. Colors are taken as already multiplied by their opacity, so a
        half-transparent red is <C>(0.5, 0.0, 0.0, 0.5)</C>. A canvas opens no window, so this one runs on the GPU of the
        machine that builds this site, and reads its one pixel back:
      </P>
      <Ex name="gpu/clear-opacity" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>The four bytes are red, green, blue and opacity, from 0 to 255. Opacity 0.5 is 127. The colors are in sRGB, as <C>canvas.pixels()</C> always gives them, so red&apos;s 0.5 reads as 188, not 127: sRGB spends more of its numbers on dark shades, where eyes tell more apart.</li>
        <li>A part below 0 or above 1 is a contract failure.</li>
        <li>A clear of opacity 0, <C>frame.clear(0.0, 0.0, 0.0, 0.0)</C>, leaves every pixel see-through: a rounded panel or a shadow is drawn over it.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="stdlib/gpu/gpu.kav" line={85} symbol="clear" />
        <SrcRef file="runtime/gpu/src/draw.rs" line={335} symbol="clear" />
        <SrcRef file="tests/conformance/14-standard-library/gpu-clear-takes-an-opacity.kav" label="opacity, tested" />
      </div>
      <H2>Drawing triangles</H2>
      <P>
        Triangles are drawn by two kinds of <C>gpu fn</C>: a <C>gpu vertex fn</C> works out where each corner goes on
        the screen, and a <C>gpu fragment fn</C> gives the color of each pixel inside. <C>gpu.pipeline</C> joins them,
        and <C>frame.draw</C> draws with it. See{" "}
        <Link href="/docs/speed/gpu/drawing-triangles/">Drawing triangles</Link>.
      </P>
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>A draw paints over what the frame already holds, blending by opacity.</li>
        <li>
          Without <C>indices:</C>, each three vertices make a triangle. With <C>indices: corners</C>, a{" "}
          <C>[UInt32]</C>, each three numbers name a triangle&apos;s vertices by their place in the list. So a corner
          two triangles share is one vertex: a square is four vertices and six indices, not six vertices.
        </li>
        <li>An index past the last vertex is a panic, before anything is drawn.</li>
        <li>A draw without the <C>instances:</C> or <C>shared:</C> value its vertex fn takes is a compile error.</li>
        <li>A list a GPU <C>map</C> made is drawn from GPU memory, with nothing copied.</li>
        <li>A pipeline is compiled for the GPU when it is made, or when a screen opens, never in the middle of a frame.</li>
        <li>A pipeline made with <C>shape:</C> draws lines or points, and one made with <C>blend:</C> adds or multiplies its colours: see <Link href="/docs/speed/gpu/drawing-triangles/#lines-and-points">Drawing triangles</Link>.</li>
      </ul>
      <H2>Shaders checked when the program is built</H2>
      <P>
        <C>kavach build</C> (and <C>kavach run --native</C>) reads every shader the compiler writes, each
        pipeline&apos;s and each GPU <C>map</C>&apos;s kernel, and checks it as the GPU will. A shader the GPU would
        refuse is a build error at the Kavach line that made it, not a failure while the program draws. Such a shader
        is a bug in Kavach, never in your program, and the error says so.
      </P>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/decisions/0216-shaders-checked-at-build.md" label="decision 0216" />
        <SrcRef file="compiler/backend/wgsl/src/validate.rs" line={31} symbol="pub fn check" />
      </div>
      <H2>Loading in another task</H2>
      <P>
        <C>gpu.texture</C>, <C>gpu.compressed_texture</C>, <C>gpu.update</C> and canvases work in any task, so a game
        loads its pictures between its frames. A <C>Texture</C> crosses tasks as any value does, here through a{" "}
        <Link href="/docs/concurrency/channels/">channel</Link>:
      </P>
      <Ex name="gpu/load-task.shown" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>A texture&apos;s pixels go to the GPU from the task that makes it, at once. A frame that draws it later doesn&apos;t wait for them.</li>
        <li>The copies are one texture, let go of when the last holder&apos;s block ends.</li>
        <li>Tasks take turns, and <C>screen.frame()</C> is a wait: the loading task runs there, while the frame loop only draws.</li>
        <li>A list a loading task drew stays in GPU memory in the task that gets it: see <Link href="/docs/speed/gpu/lists-kept-on-the-gpu/">Lists kept on the GPU</Link>.</li>
      </ul>
      <Note>This program opens a real window, so this site doesn&apos;t run it. The compiler checks it.</Note>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="tests/conformance/14-standard-library/gpu-texture-made-in-another-task.kav" label="in another task, tested" />
        <SrcRef file="tests/conformance/09-concurrency/screen-frame-is-a-wait.kav" label="frame() waits, tested" />
        <SrcRef file="runtime/gpu/src/texture.rs" line={273} label="texture.rs · no draw waits" />
      </div>
      <H2>For user interfaces</H2>
      <P>
        Clipping, masks, smooth edges, canvases drawn off the screen, and textures that change in part are on their
        own page: <Link href="/docs/standard-library/gpu-screens/drawing-for-user-interfaces/">Drawing for user interfaces</Link>.
      </P>
      <H2>What the machine does</H2>
      <P>
        Step through one frame of a window program that draws two squares. It opens a window, so it is shown here,
        not run; the compiler checked it:
      </P>
      <Explainer id="gpu-draw" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="compiler/backend/wgsl/src/render.rs" line={5} label="render.rs · the pipeline's WGSL" />
        <SrcRef file="runtime/gpu/src/pipelines.rs" line={166} symbol="ready_for" />
        <SrcRef file="runtime/gpu/src/render.rs" line={82} symbol="draw_into" />
        <SrcRef file="runtime/gpu/src/draw.rs" line={90} label="draw.rs:90 · Fifo, 2 frames" />
      </div>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={`docs/spec/${FILE}`} label="spec 14.24 · std.gpu" />
        <SrcRef file="docs/spec/15-gpu/03-drawing.md" label="spec 15.3 · drawing" />
        <SrcRef file="tests/conformance/14-standard-library/screens-draw-or-say-why.kav" label="screens, tested" />
        <SrcRef file="compiler/backend/wgsl/src/tests_draw.rs" symbol="indices_name_the_vertices_of_each_triangle" label="indices, tested" />
        <SrcRef file="stdlib/gpu/gpu.kav" label="gpu.kav" />
        <SrcRef file="docs/decisions/0106-drawing-on-the-gpu.md" label="decision 0106" />
      </div>
    </>
  ),
};
