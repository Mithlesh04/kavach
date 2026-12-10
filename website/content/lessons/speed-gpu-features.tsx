import Link from "next/link";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import type { LessonDoc } from "@/lib/chapter";
import { Ex, H2, Note, P } from "./parts";
import { ModuleTable } from "./spec-table";

// ---------- GPU › GPU features ----------
//
// Spec 15.8: gpu.features() says what only some GPUs have (subgroups,
// 64-bit atomics). The samples print what a kernel works out, never the
// features themselves, so they give the same output on every machine:
// each takes another path where its GPU lacks the feature.

const FILE = "15-gpu/08-gpu-features.md";
const TESTS = "tests/conformance/15-gpu";
const list = "m-0 flex list-disc flex-col gap-1.5 pl-5";

export const gpuFeaturesDoc: LessonDoc = {
  lead: "Some GPUs can do more than others. gpu.features() says what the program's GPU has, so a kernel uses subgroups or 64-bit atomics only where they work, and takes another path elsewhere.",
  simple: <>Some kitchens have a mixer, and some only have a whisk. A recipe asks first, then uses the mixer if it is there. A program asks the GPU the same way before it uses a tool only some GPUs have.</>,
  minutes: 5,
  before: ["speed/gpu/lists-kept-on-the-gpu"],
  body: (
    <>
      <P>
        <C>gpu.features()</C> gives a <C>GpuFeatures</C> record. A feature only some GPUs have is used only behind it:
        on a GPU without it, using it is a panic that names it. Here a sum uses subgroups where the GPU has them, and
        one atomic for each item where it doesn&apos;t. Both give the same sum:
      </P>
      <Ex name="gpu/features" />
      <ModuleTable file={FILE} number="15.8" first="`GpuFeatures` field" />
      <ul className={list}>
        <li><strong className="text-ink">The program&apos;s GPU</strong> is the one its GPU work goes to first: the device <C>KAVACH_GPU</C> or <C>[run] gpu</C> names, or else the best one that isn&apos;t software (see <Link href="/docs/speed/gpu/choosing-a-gpu/">Choosing a GPU</Link>). With none, every field is <C>false</C>. It doesn&apos;t change while the program runs.</li>
        <li>It needs no capability, as a <C>map</C> and <C>gpu.run</C> need none. It opens the program&apos;s GPU, as its first GPU work would.</li>
        <li>Under <C>kavach test</C>, it is the real GPU&apos;s, as <C>gpu.limits()</C> is.</li>
      </ul>
      <H2>Subgroups</H2>
      <P>
        A GPU runs a kernel&apos;s numbers in small groups that run together: a <strong className="text-ink">subgroup</strong>,
        of 4 to 128 numbers, as the GPU chooses. Its numbers share values with no list in between, which makes sums and
        counts of many items much faster. In a <C>gpu kernel fn</C>, these give a value from every number of the
        subgroup that runs the call:
      </P>
      <ModuleTable file={FILE} number="15.8" first="Call" />
      <ul className={list}>
        <li><C>x</C> is an <C>Int32</C> or a <C>UInt32</C>, and the result has its type; <C>b</C> is a <C>Bool</C>. A sum is checked as <C>+</C> is: an overflow panics.</li>
        <li>Only the numbers that reach the call take part: those that returned earlier, or took another branch of an <C>if</C>, don&apos;t.</li>
        <li>Where <C>gpu.features().subgroups</C> is <C>false</C>, each call is a panic, wherever the kernel runs: <C>gpu.subgroup_add needs subgroups, which this program&apos;s GPU doesn&apos;t have: check gpu.features().subgroups first</C>.</li>
        <li>On the CPU (little work, <C>KAVACH_GPU=off</C>, or a kernel called as a function), each number is a subgroup of its own: <C>subgroup_add(x)</C> is <C>x</C>, and <C>subgroup_exclusive_add(x)</C> is 0.</li>
        <li>Which numbers share a subgroup, and how many, is the GPU&apos;s choice. So a kernel gives the same results everywhere only when it is written to, as <C>total</C> above is: every subgroup adds its sum once. <C>KAVACH_GPU=check</C> doesn&apos;t compare such a kernel.</li>
      </ul>
      <P>Anywhere but a kernel&apos;s own body, they are a compile error, as atomics are:</P>
      <Ex name="gpu/subgroup-outside.fails" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="stdlib/gpu/devices.kav" line={55} symbol="GpuFeatures" />
        <SrcRef file="stdlib/gpu/devices.kav" line={65} symbol="features" />
        <SrcRef file="compiler/checker/src/gpu_subgroup.rs" line={22} symbol="subgroup_add" label="the subgroup calls" />
        <SrcRef file={`${TESTS}/gpu-subgroups-add-each-subgroup-once.kav`} label="tested" />
        <SrcRef file={`${TESTS}/gpu-subgroups-only-in-a-kernel.kav`} label="only in a kernel, tested" />
      </div>
      <H2>64-bit atomics</H2>
      <P>
        Where <C>gpu.features().atomics64</C> is <C>true</C>, a kernel&apos;s{" "}
        <Link href="/docs/speed/gpu/lists-kept-on-the-gpu/#atomics">atomics</Link> also change items of <C>Int</C>s and{" "}
        <C>UInt64</C>s: totals that don&apos;t fit in 32 bits, and keys packed from two 32-bit numbers. Here each pixel
        keeps its nearest triangle, nearness in the key&apos;s high bits and the triangle&apos;s number in its low ones:
      </P>
      <Ex name="gpu/atomics64" />
      <ul className={list}>
        <li>A kernel takes such a list only <C>inout</C>, and only atomics change its items. <C>atomic_add</C>, <C>atomic_min</C>, <C>atomic_max</C> and <C>compare_exchange</C> work as on <C>Int32</C>s.</li>
        <li>A kernel makes its 64-bit values only from a literal, <C>Int(x)</C> or <C>UInt64(x)</C> of a 32-bit number, <C>&lt;&lt;</C>, <C>&gt;&gt;</C>, <C>|</C> and <C>&amp;</C> of those, and what an atomic gives. Anything else is a compile error.</li>
        <li>Where <C>atomics64</C> is <C>false</C>, each such atomic is a panic, wherever the kernel runs. On the CPU they work as the CPU&apos;s own <C>Int</C>s.</li>
        <li>A list of <C>Int</C>s or <C>UInt64</C>s that a kernel changed comes back to main memory after the run: it isn&apos;t kept in GPU memory.</li>
        <li>On the GPU, an overflow&apos;s panic says what overflowed, not the values: <C>integer overflow: an atomic add doesn&apos;t fit in Int</C>.</li>
      </ul>
      <P>Reading or setting such an item without an atomic is a compile error:</P>
      <Ex name="gpu/atomics64-read.fails" />
      <Note>
        Left out on purpose: subgroup operations on <C>Float32</C>, as a float sum would depend on the order; broadcasts,
        shuffles, a subgroup&apos;s size and a number&apos;s place in it. <C>Int</C> and <C>UInt64</C> as ordinary values
        in a kernel wait until a program needs them. Mesh shaders and ray queries wait too, as an open question.
      </Note>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={`docs/spec/${FILE}`} label="spec 15.8 · GPU features" />
        <SrcRef file={`${TESTS}/gpu-atomics64-change-items-of-int.kav`} label="64-bit atomics, tested" />
        <SrcRef file={`${TESTS}/gpu-atomics64-items-only-by-atomics.kav`} label="only by atomics, tested" />
      </div>
    </>
  ),
};
