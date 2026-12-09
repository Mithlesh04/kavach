import Link from "next/link";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import type { LessonDoc } from "@/lib/chapter";
import { specTables } from "@/lib/spec-tables";
import { Ex, H2, Note, P } from "./parts";
import { Table } from "./spec-table";
import { WhatIsTested } from "./tested-table";

// ---------- Running Out of Memory ----------
//
// Spec 5.10 (decision 0183): the calls that ask for one large block of
// memory fail with a built-in `MemoryError`. A call whose only error is
// `MemoryError` may go unhandled; failing there, it panics as before.

const SPEC = "docs/spec/05-errors.md";
const TESTS = "tests/conformance/05-errors";
const list = "m-0 flex list-disc flex-col gap-1.5 pl-5";

/** Spec 5.10's table: each call that fails with a `MemoryError`, and when. */
const calls = specTables("05-errors.md", "5.10").find((t) => t.header[0] === "Call");
if (!calls) throw new Error("spec 5.10: no table of calls");

export const memoryErrorDoc: LessonDoc = {
  lead: "A call that asks for one large block of memory, such as a range made into a list, can fail with a MemoryError. Handle it to try something smaller; leave it, and it is a panic as before.",
  simple: <>Asking for a huge table in a small restaurant: the waiter can say &quot;no room&quot;, and you can ask for a smaller one. A <C>MemoryError</C> is that answer. If you don&apos;t plan for it, the program stops, as it always did.</>,
  minutes: 5,
  before: ["errors/catch", "errors/panics"],
  body: (
    <>
      <P>
        Kavach makes at most 1 GB in one go. A range made into a list of more numbers than that holds fails with a{" "}
        <C>MemoryError</C>, which <C>catch</C> handles like any other error:
      </P>
      <Ex name="errors/memory-catch" />
      <ul className={list}>
        <li><C>MemoryError</C> is built in, so it needs no <C>use</C>. It holds its message, as <C>SizeError</C> does, and the message starts with <C>out of memory:</C>.</li>
        <li>The message names the way that needs no list: a chain such as <C>(a..b).map(f).sum(x =&gt; x)</C> reads the numbers one at a time, so a range of any size needs the memory of one item (<Link href="/docs/memory/automatic-memory/how-it-stays-fast/">how it stays fast</Link>).</li>
        <li>Only the calls that ask for one large block fail this way. The small allocations every program makes, an item pushed, a text joined, a record made, are never errors.</li>
      </ul>
      <H2>Which calls</H2>
      <Table header={calls.header} rows={calls.rows} wrapFirst />
      <Note>
        Tensors have no 1 GB cap: their limit is the machine&apos;s physical memory, as{" "}
        <C>system.memory().total</C> gives it, so model weights over 1 GB fit. Under <C>kavach test</C> the limit is
        1 GB, so a generated shape never takes the machine&apos;s memory.
      </Note>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="compiler/checker/src/methods.rs" line={81} symbol="MemoryError" label="a range's to_list()" />
        <SrcRef file="runtime/core/src/text_methods.rs" line={128} symbol="pub fn repeat" label="repeat" />
        <SrcRef file="runtime/core/src/messages.rs" line={88} symbol="RANGE_LIST_HELP" label="the message" />
        <SrcRef file={`${TESTS}/a-range-list-past-1-gb-can-be-caught.kav`} label="to_list(), tested" />
        <SrcRef file={`${TESTS}/repeat-past-1-gb-can-be-caught.kav`} label="repeat, tested" />
        <SrcRef file="tests/conformance/14-standard-library/crypto-random-bytes-too-many-fails-with-a-memory-error.kav" label="random_bytes, tested" />
        <SrcRef file="tests/conformance/14-standard-library/tensor-too-big-fails-with-a-memory-error.kav" label="tensors, tested" />
        <SrcRef file="runtime/process/src/machine.rs" line={87} symbol="pub fn past_memory" label="a tensor's limit: the machine's memory" />
        <SrcRef file="stdlib/system/system.kav" line={71} symbol="pub fn memory" label="system.memory, in std.system" />
        <SrcRef file="tests/conformance/14-standard-library/tensor-past-the-machines-memory-fails-with-a-memory-error.kav" label="past the machine's memory, tested" />
        <SrcRef file="tests/conformance/11-testing/a-tensor-past-1-gb-fails-under-test.kav" label="1 GB under kavach test, tested" />
        <SrcRef file={`${TESTS}/a-memory-error-names-the-chain-that-needs-no-list.kav`} label="names the chain, tested" />
      </div>
      <H2>Passing it on</H2>
      <P>
        <C>try</C> passes it on as any error. A function that writes <C>try (0..n).to_list()</C> says{" "}
        <C>! MemoryError</C>, and its callers choose in the same way. Here the caller asks for fewer:
      </P>
      <Ex name="errors/memory-try" />
      <SrcRef file={`${TESTS}/try-passes-a-memory-error-on.kav`} label="try, tested" />
      <H2>Not handled, it is a panic</H2>
      <P>
        A call whose only error is <C>MemoryError</C> may be written without <C>try</C>, <C>catch</C> or{" "}
        <C>match</C>. When it fails there, the program panics with the error&apos;s message, as it did before{" "}
        <C>MemoryError</C> existed. So a script writes nothing new, and only code that can do something better handles
        it:
      </P>
      <Ex name="errors/memory-unhandled.panics" />
      <P>
        This is the one error that may go unhandled. A call that can fail with any other error, alone or with{" "}
        <C>MemoryError</C>, still needs <C>try</C>, <C>catch</C> or <C>match</C>:
      </P>
      <Ex name="errors/memory-only.fails" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="compiler/checker/src/exprs.rs" line={23} symbol="MemoryError" label="the one error left unhandled" />
        <SrcRef file={`${TESTS}/an-unhandled-memory-error-is-a-panic.kav`} label="a panic, tested" />
        <SrcRef file={`${TESTS}/only-a-memory-error-may-go-unhandled.kav`} label="only MemoryError, tested" />
        <SrcRef file={`${TESTS}/methods-work-on-an-unhandled-memory-error-calls-value.kav`} label="its value, tested" />
      </div>
      <H2>What the system gives</H2>
      <ul className={list}>
        <li>Windows refuses a block past what its memory and page file can hold. Linux refuses one larger than its memory and swap together, but may give one it can&apos;t back, and end the program later, when the block is filled (code 137). A program that must not end that way compares the size it needs with <C>system.memory().available</C> first.</li>
        <li>GPU memory never fails a call: a list or tensor that doesn&apos;t fit moves others out, or runs on the next device or the CPU. Only main memory can be short.</li>
        <li><C>process.peak_bytes()</C> gives the most memory the program has held so far, for a run&apos;s record.</li>
        <li>A <Link href="/docs/errors/testing/tests-from-types/">generated test</Link> that meets one unhandled counts the case as too big for one go.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="stdlib/process/process.kav" line={112} symbol="pub fn peak_bytes" label="process.peak_bytes, in std.process" />
        <SrcRef file="compiler/resolver/src/prelude.rs" line={48} symbol="MemoryError" label="a built-in name" />
        <SrcRef file={SPEC} line={328} symbol="5.10 Running out of memory" label="spec 5.10 · running out of memory" />
        <SrcRef file="docs/decisions/0183-a-typed-error-for-big-allocations.md" label="decision 0183" />
      </div>
      <WhatIsTested number="5.10" />
    </>
  ),
};
