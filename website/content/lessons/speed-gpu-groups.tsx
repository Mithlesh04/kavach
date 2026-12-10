import Link from "next/link";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import type { LessonDoc } from "@/lib/chapter";
import { Ex, Files, H2, Note, P } from "./parts";
import { ModuleTable } from "./spec-table";

// ---------- GPU › Groups in unsafe kernels ----------
//
// Spec 15.9 (decision 0220): an `unsafe gpu kernel fn` sees its group,
// the memory the group shares, and barriers. The package needs
// `unsafe = true`, so the samples are projects. They only compute and
// print, so they run: in the interpreter a group's numbers run in order
// from barrier to barrier, with the GPU's results.

const FILE = "15-gpu/09-groups-in-unsafe-kernels.md";
const TESTS = "tests/conformance/15-gpu";
const list = "m-0 flex list-disc flex-col gap-1.5 pl-5";

export const gpuGroupsDoc: LessonDoc = {
  lead: "An unsafe gpu kernel fn runs in groups of numbers that share memory and wait for each other at barriers: the way fast sums, prefix sums and sorts are written on a GPU.",
  simple: <>Counting a huge pile of coins alone is slow. Split into teams of 256: each team counts its share on one table, waits until everyone is done, then one person writes the team&apos;s total. A group is a team, its memory is the table, and a barrier is the moment the team waits.</>,
  minutes: 6,
  before: ["speed/gpu/lists-kept-on-the-gpu"],
  body: (
    <>
      <P>
        A kernel&apos;s numbers run alone. Some work is much faster when numbers near each other share it: here each
        group of 256 numbers sums its 256 items in memory it shares, and writes out only its sum. It is{" "}
        <Link href="/docs/memory/unsafe/">unsafe</Link>: two numbers can race on the group&apos;s memory, and a barrier
        that some numbers never reach can hang the GPU. So the package says <C>unsafe = true</C>:
      </P>
      <Files name="gpu/groups" first={["src/main.kav", "kavach.toml"]} />
      <H2>An unsafe kernel</H2>
      <ul className={list}>
        <li><C>unsafe gpu kernel fn</C> takes <C>g: Group</C> second, after the item&apos;s number, then lists and values as any kernel does.</li>
        <li>Only a kernel may be <C>unsafe</C>, an unsafe one takes a <C>Group</C>, and only an unsafe one may.</li>
        <li>The package needs <C>unsafe = true</C> in <C>kavach.toml</C>, and <C>kavach audit</C> lists the kernel as unsafe code.</li>
      </ul>
      <P>Without <C>unsafe = true</C>, the compiler refuses it:</P>
      <Ex name="gpu/unsafe-kernel.fails" />
      <ModuleTable file={FILE} number="15.9" first="Field" />
      <P>
        A group&apos;s own number is <C>i / g.size</C>, and its first number <C>i - g.local</C>. Only <C>gpu.run</C>{" "}
        makes a <C>Group</C>, so an unsafe kernel can&apos;t be called directly.
      </P>
      <H2>Running one</H2>
      <ul className={list}>
        <li><C>gpu.run(f, n, …, group: size)</C> runs it in groups of <C>size</C> numbers. <C>group:</C> is given for an unsafe kernel, and for no other: either mistake is a compile error.</li>
        <li><C>size</C> is 1 to 256, the most every GPU runs in one group, and <C>n</C> is a whole number of groups. So every number of every group runs, and the kernel checks its lists&apos; lengths itself, as <C>sums</C> does.</li>
        <li>No <C>unsafe {"{ … }"}</C> is needed around the call: a wrong size can&apos;t break memory, as every index is checked.</li>
      </ul>
      <P>A size that doesn&apos;t divide <C>n</C> is a panic:</P>
      <Files name="gpu/group-size.panics" first={["src/main.kav", "kavach.toml"]} outcome="panic" />
      <H2>Group memory</H2>
      <ul className={list}>
        <li><C>let part = gpu.group_memory&lt;T&gt;(n)</C> is a list of <C>n</C> items of <C>T</C>: a number or <C>Bool</C>, or a record or tuple of 1 to 8 of them. Each group has its own, all zeros when the group starts.</li>
        <li>It is read and set as an <C>inout</C> list is, with every index checked. Atomics don&apos;t work on it.</li>
        <li>It is made only in a <C>let</C> at the top of the kernel&apos;s body, with <C>n</C> a number written there: the GPU sets the memory aside before the group starts.</li>
        <li>A kernel&apos;s group memory is 16,384 bytes at most in all, 4 bytes for each number and each field of a record: every GPU has that much. More is a compile error.</li>
      </ul>
      <H2>Barriers</H2>
      <P>
        <C>gpu.barrier()</C> waits until every number of the group has reached it. After it, each number sees what
        the others wrote before it. Every number must reach the same barriers in the same order, so a barrier stands
        only at the top of the kernel&apos;s body, or at the top of a <C>for</C> or <C>while</C> loop placed so. In a
        branch it is a compile error:
      </P>
      <Files name="gpu/barrier-in-if.fails" first={["src/main.kav", "kavach.toml"]} outcome="refused" />
      <ul className={list}>
        <li>A loop with a barrier must run as many times for each number of the group: its range or condition uses only values the whole group shares. That isn&apos;t checked: when numbers disagree, the GPU may hang until the system resets it.</li>
        <li><C>return</C> is a compile error in an unsafe kernel, and so are <C>break</C> and <C>continue</C> in a loop with a barrier: a number that leaves early skips the barriers after it.</li>
        <li><C>gpu.barrier()</C> works only in an unsafe kernel.</li>
      </ul>
      <H2>On the CPU</H2>
      <P>
        With no GPU, or under <C>KAVACH_GPU=off</C>, the groups run one after another. In a group, its numbers run in
        order up to the first barrier, then in order up to the next, and so on. So the CPU and the GPU give the same
        results, unless numbers race. A race gives one of the values written, never broken memory.
      </P>
      <Note>
        Left out on purpose: a group&apos;s number and count as fields; groups of 2 or 3 dimensions; atomics on group
        memory; groups past 256 numbers; and a barrier for lists alone.
      </Note>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={`docs/spec/${FILE}`} label="spec 15.9 · groups in unsafe kernels" />
        <SrcRef file="docs/decisions/0220-groups-in-unsafe-kernels.md" label="decision 0220" />
        <SrcRef file="stdlib/gpu/gpu.kav" line={262} symbol="Group" />
        <SrcRef file="compiler/checker/src/gpu_group.rs" line={28} symbol="group_memory" label="the checker's rules" />
        <SrcRef file="compiler/interp/src/gpu_groups.rs" label="gpu_groups.rs · on the CPU" />
      </div>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={`${TESTS}/gpu-group-kernels-match-the-cpu/src/main.kav`} label="tested" />
        <SrcRef file={`${TESTS}/gpu-unsafe-kernel-needs-opt-in.kav`} label="needs unsafe = true, tested" />
        <SrcRef file={`${TESTS}/gpu-run-groups-must-divide-n/src/main.kav`} label="sizes, tested" />
        <SrcRef file={`${TESTS}/gpu-run-group-is-for-unsafe-kernels.kav`} label="group: only for unsafe, tested" />
        <SrcRef file={`${TESTS}/gpu-barrier-only-in-an-unsafe-kernel.kav`} label="barriers, tested" />
        <SrcRef file={`${TESTS}/gpu-group-memory-fits-every-gpu/src/main.kav`} label="group memory, tested" />
      </div>
    </>
  ),
};
