import Link from "next/link";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import type { LessonDoc } from "@/lib/chapter";
import { Ex, H2, Note, P, SpecCode } from "./parts";
import { ModuleTable } from "./spec-table";

// ---------- GPU › Lists kept on the GPU ----------
//
// Spec 15.7 (decision 0172): a list stays in GPU memory while the program
// holds it; a `gpu kernel fn` run by gpu.run writes lists, with atomics.
// The samples that only compute and print run: in the interpreter a
// kernel runs on the CPU, the numbers in order, with the same results.
// The ones that draw (commands, texture stores) are shown.

const FILE = "15-gpu/07-lists-kept-on-the-gpu.md";
const TESTS = "tests/conformance/15-gpu";
const list = "m-0 flex list-disc flex-col gap-1.5 pl-5";

export const gpuKernelsDoc: LessonDoc = {
  lead: "A list a GPU call used stays in GPU memory while the program holds it. A gpu kernel fn, run by gpu.run once for each number, writes such lists in place, atomics let many numbers add to one item at once, and a kernel can choose what a draw draws or set a texture's pixels.",
  simple: <>A map makes a new list. Sometimes you want many helpers to work on the same list at once, each changing its own item, or all adding to a few shared counters. A kernel is that job, and the list stays with the GPU between jobs, so nothing is carried back and forth.</>,
  minutes: 9,
  before: ["speed/gpu/map-on-the-gpu", "speed/gpu/gpu-fn"],
  body: (
    <>
      <P>
        A game keeps data on the GPU for its whole run: meshes drawn every frame, a swarm moved every frame, counters
        that many GPU threads add to. In Kavach this data is lists, as everywhere else. There is no buffer type, and
        no call that keeps a list:
      </P>
      <SpecCode file={FILE} number="15.7" text={"gpu kernel fn move("} />
      <H2>A list stays while the program holds it</H2>
      <ul className={list}>
        <li>A list any GPU call used (a <C>map</C>, <C>filter</C> or slice, a <C>gpu.run</C>, a draw&apos;s vertices, instances, indices or commands, or a list its shared value holds) stays in GPU memory until its last holder ends. Its type stays <C>[T]</C>.</li>
        <li>It is copied back once, at the first CPU read of its items after a GPU call changed it. <C>xs.len()</C> reads no items, so it copies nothing.</li>
        <li>Setting items, <C>xs[i] = v</C> or <C>xs[a:b] = ys</C>, sends only those items. A change of length (<C>push</C>, <C>insert</C>, <C>pop</C>, <C>remove</C>) copies it back first if it must, and the next GPU use sends it whole.</li>
        <li>When GPU memory runs out, the list used longest ago leaves it, copied back first if the CPU has no copy.</li>
        <li>Keeping GPU memory needs no capability, as a <C>map</C> needs none.</li>
        <li>A list one task kept stays kept in the task that gets it, as a task&apos;s value or through a channel. So a task that loads a level draws each mesh once, into a small canvas, and the frames that draw it then send nothing. Not built yet in an LLVM build&apos;s tasks that run at once on several cores, which get copies: there a copy is sent again at its first draw.</li>
      </ul>
      <H2>Kernels</H2>
      <P>
        A <C>gpu kernel fn</C> writes lists. <C>gpu.run(f, n, …)</C> runs it once for each number from 0 to{" "}
        <C>n - 1</C>, all at once, with the other arguments given to every run:
      </P>
      <Ex name="gpu/kernel" />
      <ul className={list}>
        <li>It takes the item&apos;s number (<C>Int32</C>) first, then up to 6 lists and any values a <C>gpu fn</C> takes. It gives nothing.</li>
        <li>Its body follows the <Link href="/docs/speed/gpu/gpu-fn/">gpu fn</Link> rules, and may also read any list it takes by index, and set items of its <C>inout</C> lists. Its other lists it only reads.</li>
        <li>An <C>inout</C> argument is a <C>let</C> list or a field of one, and one list can&apos;t be given twice when one is <C>inout</C>. So no two names reach one list.</li>
        <li>GPU calls happen in the order the program makes them: each sees what the calls before it wrote. Inside one <C>gpu.run</C>, the numbers run in no fixed order.</li>
        <li><C>gpu.run</C> doesn&apos;t wait for the GPU, and needs no capability. It runs where its lists are. With no GPU, with <C>KAVACH_GPU=off</C>, or when its lists don&apos;t fit, it runs on the CPU, the numbers in order from 0.</li>
        <li>When none of its lists is in GPU memory yet, it goes there only when the work is big enough, as a <C>map</C> does; <C>KAVACH_GPU=on</C> sends it there anyway. It also runs on the CPU when a list it sets is held elsewhere too, such as in another variable. <C>KAVACH_PAR_LOG=1</C> notes each list a run sends and each list copied back.</li>
        <li><C>kernel</C> is a word only between <C>gpu</C> and <C>fn</C>.</li>
      </ul>
      <P>
        Called directly, a kernel runs one number on the CPU, as an ordinary function. An <C>n</C> below 0 or past the
        largest <C>Int32</C> is a panic, and a compile error where the compiler knows the number, as here:
      </P>
      <Ex name="gpu/kernel-n.fails" />
      <P>The sample&apos;s lists are short, so it runs on the CPU: long ones go to the GPU, with the same results. An index out of range and an overflow panic with the CPU&apos;s message and line, as in a <C>map</C>.</P>
      <H2>Atomics</H2>
      <P>
        In a <C>gpu kernel fn</C>, these change an item of an <C>inout</C> list of <C>Int32</C>s or <C>UInt32</C>s
        safely while many numbers change it at once. On a GPU with{" "}
        <Link href="/docs/speed/gpu/gpu-features/#64-bit-atomics">64-bit atomics</Link>, they change <C>Int</C>s and{" "}
        <C>UInt64</C>s too:
      </P>
      <ModuleTable file={FILE} number="15.7" first="Call" />
      <ul className={list}>
        <li>An add is checked as <C>+</C> is: an overflow panics.</li>
        <li><C>compare_exchange</C> fails only when the item isn&apos;t <C>expected</C>, never by chance.</li>
        <li>A list an atomic touches can be read and set as usual in the same kernel.</li>
        <li>Called outside <C>gpu.run</C>, as an ordinary function, a kernel&apos;s atomics change the item on the CPU.</li>
      </ul>
      <P>Anywhere but a kernel, they are a compile error:</P>
      <Ex name="gpu/atomic-outside.fails" />
      <H2>Same results as the CPU</H2>
      <P>
        A kernel gives the CPU&apos;s results unless items race: two numbers set one item, or one reads an item another
        sets, in one run. A race gives one of the values written, never broken memory, since every index is checked.
        Sums, minimums and maximums made by atomics are the same on every run; the old values they give, and{" "}
        <C>compare_exchange</C>&apos;s results, depend on the order.
      </P>
      <H2>Draws a kernel chooses</H2>
      <P>
        <C>frame.draw(p, vertices, draws: commands)</C> draws what a list of <C>DrawCommand</C>s says. A kernel writes
        the list where it is, and the GPU reads it there, so a scene culled on the GPU is drawn with nothing coming
        back to the CPU. Here a kernel keeps only the rocks in view:
      </P>
      <Ex name="gpu/draw-commands.shown" />
      <Note>This program draws, so this site doesn&apos;t run it. The compiler checks it.</Note>
      <ModuleTable file={FILE} number="15.7" first="`DrawCommand` field" />
      <ul className={list}>
        <li>Each command is a draw of its own, in the list&apos;s order, with the draw&apos;s pipeline, vertices, instances, shared value and textures. A command of no corners or no instances draws nothing.</li>
        <li>Without <C>indices:</C>, the vertices are numbered as if <C>indices:</C> were <C>[0, 1, 2, …]</C>: <C>first</C> and <C>count</C> choose vertices, and <C>base</C> moves them.</li>
        <li>A command whose corners or instances go past the end of their lists draws nothing, and the others draw: the CPU doesn&apos;t read the commands, so it can&apos;t panic. A vertex that <C>base</C> moves past the last one reads some vertex of the list, or zeros, never other memory.</li>
        <li>The GPU reads the commands where they are, all in one draw where it can. A GPU that can&apos;t read draws from its memory (OpenGL) gets the commands copied back first, and each is drawn from the CPU. The picture is the same every way.</li>
        <li>The commands are kept on the GPU while the program holds them, and sent once while unchanged, as a draw&apos;s other lists are.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="stdlib/gpu/modes.kav" line={41} symbol="DrawCommand" />
        <SrcRef file="runtime/gpu/src/indirect.rs" label="indirect.rs · the draws" />
        <SrcRef file={`${TESTS}/gpu-draws-are-what-a-kernels-commands-say.kav`} label="tested" />
        <SrcRef file={`${TESTS}/gpu-draw-commands-past-their-lists-draw-nothing.kav`} label="past the ends, tested" />
      </div>
      <H2>Writing textures</H2>
      <P>
        A kernel can set the pixels of a texture, which draws then read: a picture worked out on the GPU, such as a
        noise map, a fluid or a pass over another picture. <C>t.store(x, y, colour)</C> sets one pixel:
      </P>
      <Ex name="gpu/store.shown" />
      <Note>This program draws, so this site doesn&apos;t run it. The compiler checks it.</Note>
      <ul className={list}>
        <li>A kernel takes a <C>Texture</C> as an <C>inout</C> parameter after its number: at most 4 of them besides its lists.</li>
        <li><C>x</C> and <C>y</C> are <C>Int32</C>s from the top left, on the texture&apos;s first layer. The colour is four linear <C>Float32</C>s, as a fragment fn gives it; a part below 0 is 0, and above 1 is 1. The texture keeps it in sRGB, so a draw&apos;s <C>sample</C> gives it back, up to rounding.</li>
        <li><C>store</C> works only in a kernel. A kernel only stores: reading a texture (<C>sample</C>) is a fragment fn&apos;s job.</li>
        <li>A pixel outside the texture is a panic, with the CPU&apos;s message and line.</li>
        <li>The texture is one <C>gpu.texture</C> made of four 8-bit channels. One of one channel, of 16-bit parts, a compressed one, a canvas&apos;s, or a GPU reached through OpenGL, is a panic.</li>
        <li>The pixels change in the GPU&apos;s copy, which draws read; its mipmaps are made again before its next draw. The pixels <C>sample</C> reads on the CPU stay as the texture was made.</li>
        <li>The kernel runs on the GPU the texture is on. On the CPU (<C>KAVACH_GPU=off</C>), each <C>store</C> sets the pixel in the GPU&apos;s copy at once, so the pixels are the same.</li>
      </ul>
      <P>A <C>Texture</C> that isn&apos;t <C>inout</C> is a compile error:</P>
      <Ex name="gpu/store-not-inout.fails" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="stdlib/gpu/gpu.kav" line={425} symbol="store" />
        <SrcRef file="runtime/gpu/src/store.rs" line={77} symbol="pub fn store" />
        <SrcRef file={`${TESTS}/gpu-kernel-stores-into-a-texture.kav`} label="tested" />
        <SrcRef file={`${TESTS}/gpu-kernel-store-outside-panics.kav`} label="outside, tested" />
        <SrcRef file={`${TESTS}/gpu-kernel-takes-a-texture-inout.kav`} label="inout, tested" />
        <SrcRef file={`${TESTS}/gpu-kernel-reads-no-texture.kav`} label="no sample, tested" />
        <SrcRef file={`${TESTS}/gpu-store-only-in-a-kernel.kav`} label="only in a kernel, tested" />
      </div>
      <Note>
        Left out on purpose: buffer and pointer types; other atomics (sub, and, or, xor, exchange) and <C>Float32</C>{" "}
        ones; writes in vertex and fragment fns, so a draw stays read-only; reading a texture in a kernel, and storing
        into a layer other than the first, into a canvas, or as floats. Groups, their memory and barriers are for{" "}
        <Link href="/docs/speed/gpu/groups-in-unsafe-kernels/">unsafe kernels</Link>.
      </Note>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={`docs/spec/${FILE}`} label="spec 15.7 · lists kept on the GPU" />
        <SrcRef file="docs/decisions/0172-lists-kept-on-the-gpu.md" label="decision 0172" />
        <SrcRef file="compiler/checker/src/gpu_kernel.rs" line={178} symbol="compare_exchange" label="the atomics" />
        <SrcRef file="runtime/gpu/src/run.rs" label="run.rs · gpu.run" />
      </div>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={`${TESTS}/gpu-kernel-moves-dots.kav`} label="kernels, tested" />
        <SrcRef file={`${TESTS}/gpu-atomics-count-into-cells.kav`} label="atomic_add, tested" />
        <SrcRef file={`${TESTS}/gpu-atomics-min-max-and-compare-exchange.kav`} label="the others, tested" />
        <SrcRef file={`${TESTS}/gpu-atomics-only-in-a-kernel.kav`} label="only in a kernel, tested" />
        <SrcRef file={`${TESTS}/gpu-run-count-past-int32-panics.kav`} label="n, tested" />
        <SrcRef file={`${TESTS}/gpu-calls-run-in-program-order.kav`} label="in order, tested" />
        <SrcRef file={`${TESTS}/gpu-a-draw-sees-what-a-run-wrote.kav`} label="drawn where it is, tested" />
      </div>
    </>
  ),
};
