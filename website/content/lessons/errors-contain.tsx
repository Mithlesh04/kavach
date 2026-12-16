import Link from "next/link";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import type { LessonDoc } from "@/lib/chapter";
import { Ex, H2, Note, P } from "./parts";

// ---------- Panics › Containing a panic ----------
//
// Spec 5.6: a panic in a spawned task stops only that task, and .wait()
// gives it as an Error; that is the one way to contain a panic. The task's
// calls unwind and run their drops (decision 0160), except in code built
// with Cranelift.

const SPEC = "docs/spec/05-errors.md";
const list = "m-0 flex list-disc flex-col gap-1.5 pl-5";

export const containDoc: LessonDoc = {
  lead: "To keep one part's bug from stopping the whole program, run that part in a task. Its panic stops only the task, .wait() gives it as an error, and what the task held is let go of.",
  simple: <>A ship has walls inside it, so a leak in one room doesn&apos;t sink the whole ship. A task is such a room: if the code inside it panics, only that room floods, and the rest of the program sails on.</>,
  minutes: 4,
  before: ["errors/panics", "concurrency/tasks"],
  body: (
    <>
      <P>
        A window&apos;s panel, a plugin or one request&apos;s work may have a bug. Here each panel is drawn in a task.
        The second panel&apos;s list is empty, so reading its first item panics, and only that panel fails:
      </P>
      <Ex name="errors/panic-contained" />
      <ul className={list}>
        <li><C>.wait()</C> gives the panic as an <C>Error</C> whose message is <C>panicked: &lt;message&gt; at &lt;file&gt;:&lt;line&gt;</C>, so <Link href="/docs/errors/catch/">catch</Link> handles it like any error.</li>
        <li>The panic is also printed to standard error when it happens, with its place, so the bug isn&apos;t hidden. The output above shows only standard output.</li>
        <li>A panic in the main task still ends the program, with code <C>101</C>.</li>
      </ul>
      <P>
        There is no other way to catch a panic, on purpose: no <C>try</C>/<C>catch</C> block for panics, as Java and
        Python have. A panic means a bug, and a task is a clear wall around the code that may have it.
      </P>
      <H2>What a panic lets go of</H2>
      <P>
        A panic that stops a task unwinds the calls it stops, as Rust&apos;s does: each call lets go of what its
        variables held. A value whose type has a <Link href="/docs/memory/automatic-memory/freed-immediately/#cleanup-of-your-own-drop">drop</Link>{" "}
        runs it, so a file is closed and a lock let go of, even after a bug:
      </P>
      <Ex name="errors/panic-frees" />
      <ul className={list}>
        <li>The <C>drop</C>s run after the panic is printed and before the task ends, so <C>.wait()</C> gives the error after them.</li>
        <li>The innermost call&apos;s values go first, and in each call the last made goes first.</li>
        <li>A <C>drop</C> that panics while this happens ends the program with code <C>101</C>. In a task that had not panicked, it stops that task as any panic does, and the values still waiting drop all the same.</li>
        <li>An agent&apos;s handler that panics lets go of what it held the same way.</li>
        <li>A panic in the main task ends the program at once, and drops nothing.</li>
      </ul>
      <Note>
        Not freed yet: the parts of a value being built when a later part panics (<C>[make(), f()]</C> with{" "}
        <C>f</C> panicking), and a collection a panic stops in the middle of changing. Code built with Cranelift
        (<C>kavach run --native</C>, and <C>kavach build</C> without LLVM&apos;s tools) frees nothing on a panic and
        runs no <C>drop</C>.
      </Note>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={SPEC} label="spec 5.6 · containing a panic" />
        <SrcRef file={SPEC} label="spec 5.6 · what a panic frees" />
        <SrcRef file="docs/decisions/0065-a-panic-stops-only-its-task.md" label="decision 0065" />
        <SrcRef file="docs/decisions/0160-a-panic-frees-what-its-task-held.md" label="decision 0160" />
        <SrcRef file="compiler/interp/src/tasks.rs" line={387} label="the panicked: error" />
        <SrcRef file="compiler/backend/llvm/src/unwind.rs" label="unwinding in native code" />
      </div>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="tests/conformance/05-errors/a-task-contains-a-panic.kav" label="contained, tested" />
        <SrcRef file="tests/conformance/06-memory/drop-runs-as-a-panic-unwinds.kav" label="drops run, tested" />
        <SrcRef file="tests/conformance/09-concurrency/a-panicking-task-frees-what-it-held.kav" label="freed, tested" />
      </div>
    </>
  ),
};
