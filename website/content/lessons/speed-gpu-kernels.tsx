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
// The samples only compute and print, so they run: in the interpreter a
// kernel runs on the CPU, the numbers in order, with the same results.

const FILE = "15-gpu/07-lists-kept-on-the-gpu.md";
const TESTS = "tests/conformance/15-gpu";
const list = "m-0 flex list-disc flex-col gap-1.5 pl-5";

export const gpuKernelsDoc: LessonDoc = {
  lead: "A list a GPU call used stays in GPU memory while the program holds it. A gpu kernel fn, run by gpu.run once for each number, writes such lists in place, and atomics let many numbers add to one item at once.",
  simple: <>A map makes a new list. Sometimes you want many helpers to work on the same list at once, each changing its own item, or all adding to a few shared counters. A kernel is that job, and the list stays with the GPU between jobs, so nothing is carried back and forth.</>,
  minutes: 6,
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
        <li>A list any GPU call used (a <C>map</C>, <C>filter</C> or slice, a <C>gpu.run</C>, a draw&apos;s vertices, instances or indices, or a list its shared value holds) stays in GPU memory until its last holder ends. Its type stays <C>[T]</C>.</li>
        <li>It is copied back once, at the first CPU read of its items after a GPU call changed it. <C>xs.len()</C> reads no items, so it copies nothing.</li>
        <li>Setting items, <C>xs[i] = v</C> or <C>xs[a:b] = ys</C>, sends only those items. A change of length (<C>push</C>, <C>pop</C>) copies it back first if it must, and the next GPU use sends it whole.</li>
        <li>When GPU memory runs out, the list used longest ago leaves it, copied back first if the CPU has no copy.</li>
        <li>Keeping GPU memory needs no capability, as a <C>map</C> needs none.</li>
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
        <li>When none of its lists is in GPU memory yet, it goes there only when the work is big enough, as a <C>map</C> does; <C>KAVACH_GPU=on</C> sends it there anyway. <C>KAVACH_PAR_LOG=1</C> notes each list a run sends and each list copied back.</li>
        <li><C>kernel</C> is a word only between <C>gpu</C> and <C>fn</C>.</li>
      </ul>
      <P>
        Called directly, a kernel runs one number on the CPU, as an ordinary function. An <C>n</C> below 0 or past the
        largest <C>Int32</C> is a panic:
      </P>
      <Ex name="gpu/kernel-n.panics" />
      <P>An index out of range and an overflow panic with the CPU&apos;s message and line, as in a <C>map</C>.</P>
      <H2>Atomics</H2>
      <P>
        In a <C>gpu kernel fn</C>, these change an item of an <C>inout</C> list of <C>Int32</C>s or <C>UInt32</C>s
        safely while many numbers change it at once:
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
      <Note>
        Left out on purpose: buffer and pointer types; other atomics (sub, and, or, xor, exchange) and <C>Float32</C> and
        64-bit ones; writes in vertex and fragment fns, so a draw stays read-only; and workgroup sizes, workgroup memory
        and barriers.
      </Note>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={`docs/spec/${FILE}`} label="spec 15.7 · lists kept on the GPU" />
        <SrcRef file="docs/decisions/0172-lists-kept-on-the-gpu.md" label="decision 0172" />
        <SrcRef file="compiler/checker/src/gpu_kernel.rs" line={133} symbol="compare_exchange" label="the atomics" />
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
