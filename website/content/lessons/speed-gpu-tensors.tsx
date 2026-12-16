import Link from "next/link";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import type { LessonDoc } from "@/lib/chapter";
import { Ex, H2, Note, P } from "./parts";
import { ModuleTable, Table } from "./spec-table";

// ---------- GPU › Filtering and grouping, Tensors on the GPU ----------
//
// Spec 15.5 (decisions 0240, 0241): filter, count_by, unique_by and a sum
// per key of records on the GPU. Spec 15.10 (decisions 0254, 0255):
// std.tensor's operations there, their results kept until read.

const GROUP_SPEC = "docs/spec/15-gpu/05-grouping-and-tables.md";
const TENSOR_FILE = "15-gpu/10-tensors-on-the-gpu.md";
const TESTS = "tests/conformance/15-gpu";
const list = "m-0 flex list-disc flex-col gap-1.5 pl-5";

export const gpuGroupDoc: LessonDoc = {
  lead: "filter, count_by, unique_by and a sum per key run on the GPU when their list is already there. The code and the results are the same as on the CPU.",
  simple: <>Imagine a huge pile of receipts, and the question &quot;how much did each shop earn?&quot;. The GPU&apos;s many helpers go through the pile together, each adding to the right shop&apos;s total, and nobody has to sort the pile first.</>,
  minutes: 3,
  before: ["speed/gpu/records-and-two-lists", "collections/grouping-and-statistics"],
  body: (
    <>
      <P>
        The <C>map</C> below leaves its rows in GPU memory, when it runs there. What follows can then run there too,
        with no new words to learn:
      </P>
      <Ex name="gpu/rows" />
      <P>
        Four rows are too few for the GPU, so this sample runs on the CPU. With a list{" "}
        <Link href="/docs/speed/gpu/cpu-or-gpu/#how-big-is-big-enough">big enough for the GPU</Link>:
      </P>
      <Table
        header={["Written", "On the GPU"]}
        rows={[
          ["`rows.filter(test)`", "tests every row; the kept rows come back, in their order"],
          ["`rows.count_by(key)`", "counts each key's rows"],
          ["`rows.unique_by(key)`, `xs.unique()`", "finds each key's first row (`unique` of numbers, not of records)"],
          ["`rows.group_by(key).map_values(g => g.sum(f))`", "adds up each key's numbers in one pass; the groups are never made"],
          ["`rows.group_by(key).map_values(g => g.len())`, `g.count(test)`", "counts in one pass, the same way"],
        ]}
        wrapFirst
      />
      <ul className={list}>
        <li>The rows are records or tuples of <C>Int32</C>, <C>UInt32</C>, <C>Float32</C> and <C>Bool</C>, and so is the key one of these. The lambdas follow the <Link href="/docs/speed/gpu/gpu-fn/">gpu fn</Link> rules.</li>
        <li>Keys come back in the order first seen, as on the CPU.</li>
        <li>A <C>Float32</C> sum per key is exact and rounded once, so the GPU&apos;s order of adding can&apos;t change it. A whole-number total is an <C>Int</C>: one that leaves its items&apos; type on the GPU is worked out on the CPU.</li>
        <li>A list that is only on the CPU stays there, unless <C>KAVACH_GPU=on</C>. Otherwise the CPU does the same work, with the same result.</li>
        <li>The result comes back to the CPU. Only a <C>filter</C> of a list of numbers leaves its result in GPU memory.</li>
        <li>On a <Link href="/docs/standard-library/tables/">Table</Link> they work the same, when all its fields are of the four types.</li>
      </ul>
      <H2>Did it run on the GPU?</H2>
      <P>
        The answers are the same, so they don&apos;t tell. Set <C>KAVACH_PAR_LOG=1</C>, and a native program prints a
        line on standard error for each piece of work it sends, such as <C>kavach: GPU 0 runs 4096 items</C>.
      </P>
      <Note>
        Not built yet: keys that are tuples, <C>min_by</C> and <C>max_by</C> per key, means, sorting and joins on the GPU. They
        run on the CPU.
      </Note>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={GROUP_SPEC} label="spec 15.5 · grouping and tables" />
        <SrcRef file="docs/decisions/0240-grouping-on-the-gpu.md" label="decision 0240" />
        <SrcRef file="docs/decisions/0241-counts-and-first-rows-on-the-gpu.md" label="decision 0241" />
      </div>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={`${TESTS}/gpu-filter-of-records-keeps-the-rows.kav`} label="filter, tested" />
        <SrcRef file={`${TESTS}/gpu-sum-per-key-keeps-first-seen-order.kav`} label="sum per key, tested" />
        <SrcRef file={`${TESTS}/gpu-count-per-key-counts-each-key.kav`} label="count per key, tested" />
        <SrcRef file={`${TESTS}/gpu-count-by-counts-in-first-seen-order.kav`} label="count_by, tested" />
        <SrcRef file={`${TESTS}/gpu-unique-by-keeps-the-first-rows.kav`} label="unique_by, tested" />
        <SrcRef file={`${TESTS}/gpu-table-filter-gives-a-table.kav`} label="a table, tested" />
      </div>
    </>
  ),
};

export const gpuTensorsDoc: LessonDoc = {
  lead: "std.tensor's operations run on the GPU when a tensor's numbers are already there, and the result stays there for the next one. The code doesn't change.",
  simple: <>If the bricks are already at the building site, build there. Kavach doesn&apos;t carry numbers back from the GPU between two steps that both run on it. They come home once, when you look at them.</>,
  minutes: 4,
  before: ["standard-library/tensors", "speed/gpu/map-on-the-gpu"],
  body: (
    <>
      <Ex name="gpu/tensors.native" />
      <P>
        Its <C>map</C> is too light to go to the GPU by itself, so run as it is, this program stays on the CPU. With{" "}
        <C>KAVACH_GPU=on</C>, or numbers from a heavier <C>map</C> (
        <Link href="/docs/speed/gpu/cpu-or-gpu/#how-big-is-big-enough">how heavy</Link>), each step works like this:
      </P>
      <ul className={list}>
        <li>The <C>map</C> with a <C>gpu fn</C> makes the numbers. Run on the GPU, it leaves them in GPU memory.</li>
        <li><C>tensor.of</C> and <C>reshape</C> move nothing: the tensor holds the same numbers, wherever they are.</li>
        <li><C>*</C>, <C>+</C>, <C>transpose</C>, <C>@</C> and <C>max</C> then run on the GPU, one after the other, with no copy between them.</li>
        <li><C>.items[0:3]</C> reads numbers, so the result comes back to the CPU here, once.</li>
      </ul>
      <H2>What runs there</H2>
      <P>On tensors of <C>Float32</C>, <C>Int32</C> or <C>UInt32</C>, and on masks where the row says so:</P>
      <ModuleTable file={TENSOR_FILE} number="15.10" first="Operation" />
      <H2>When it runs there</H2>
      <ul className={list}>
        <li>When the numbers of one of the tensors are in GPU memory: a GPU <C>map</C> left them there, or an earlier operation did. A tensor that is only on the CPU stays there, since copying it over costs more than one operation saves.</li>
        <li>Only in a program that does other GPU work, such as calling a <C>gpu fn</C>.</li>
        <li><C>KAVACH_GPU=on</C> sends every operation above there. <C>check</C> runs it on both and stops at the first number that differs. <C>off</C> keeps tensors on the CPU.</li>
        <li>A tensor of <C>Float</C> or <C>Int</C> always stays on the CPU: GPU code works with 32-bit numbers.</li>
        <li><C>KAVACH_PAR_LOG=1</C> prints a line for each operation that ran on the GPU.</li>
      </ul>
      <H2>What brings the numbers back</H2>
      <P>
        Reading them on the CPU: <C>t.items</C>, <C>t[i, j]</C>, a slice, <C>print(t)</C>, <C>t == u</C>, or an
        operation the CPU does. The shape and the length read no numbers. So in a loop, print or compare only when you
        need to.
      </P>
      <H2>The same results</H2>
      <P>Whole numbers are exact. One that doesn&apos;t fit panics with the CPU&apos;s message and line:</P>
      <Ex name="gpu/tensor-overflow.panics" />
      <ul className={list}>
        <li><C>+</C>, <C>-</C>, <C>*</C>, comparisons, sums, means, variances, <C>min</C> and <C>max</C> of <C>Float32</C> give the CPU&apos;s numbers, bit for bit.</li>
        <li><C>/</C> and <C>@</C> of <C>Float32</C> may differ in the last bits, as in a <Link href="/docs/speed/gpu/same-results-as-the-cpu/">gpu fn</Link>.</li>
      </ul>
      <Note>
        Not built yet, so it runs on the CPU: a tensor&apos;s own <C>map</C>, <C>t[mask]</C>, slices, <C>prod</C>,{" "}
        <C>**</C>, <C>%</C> of <C>Float32</C>, <C>@</C> of three dimensions or more, and a <C>sum</C> or <C>max</C> of
        every number at once. Nor does Kavach yet send a tensor that is on the CPU to the GPU because it is large.
      </Note>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={`docs/spec/${TENSOR_FILE}`} label="spec 15.10 · tensors on the GPU" />
        <SrcRef file="docs/decisions/0254-tensors-on-the-gpu.md" label="decision 0254" />
        <SrcRef file="docs/decisions/0255-tensor-results-stay-until-read.md" label="decision 0255" />
      </div>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={`${TESTS}/tensor-results-stay-on-the-gpu-until-read.kav`} label="kept until read, tested" />
        <SrcRef file={`${TESTS}/tensor-arithmetic-on-the-gpu-gives-the-cpus-numbers.kav`} label="arithmetic, tested" />
        <SrcRef file={`${TESTS}/tensor-matmul-on-the-gpu-adds-in-order.kav`} label="@, tested" />
        <SrcRef file={`${TESTS}/tensor-reductions-along-an-axis-on-the-gpu.kav`} label="reductions, tested" />
        <SrcRef file={`${TESTS}/tensor-overflow-on-the-gpu-panics-as-on-the-cpu.kav`} label="overflow, tested" />
      </div>
    </>
  ),
};
