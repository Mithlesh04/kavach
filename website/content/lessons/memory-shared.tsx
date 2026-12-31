import Link from "next/link";
import { CodeBlock } from "@/components/code-block";
import { C } from "@/components/inline-code";
import { MemorySteps } from "@/components/memory-steps";
import { SrcRef } from "@/components/src-ref";
import { Terminal } from "@/components/terminal";
import type { LessonDoc } from "@/lib/chapter";
import { loadProject } from "@/lib/samples";
import { specBlock } from "@/lib/spec-tables";
import { Ex, H2, P } from "./parts";

// Shared State (spec 6.2): one value that several tasks change, its lock, and the rules around update.

const leak = loadProject("memory/leak", ["src/main.kav"]);

export const sharedDoc: LessonDoc = {
  lead: "When several parts of a program must change the same thing, say so with Shared<T>: the one value that is shared.",
  simple: <>Usually everyone gets their own copy. When several parts truly need one thing, like a single scoreboard everyone updates, <C>Shared</C> marks it, and only one part changes it at a time, so no update is lost.</>,
  minutes: 4,
  before: ["memory/values-not-references"],
  body: (
    <>
      <Ex name="memory/shared" />
      <P>In memory, a <C>Shared</C> is one object that both names hold, so a change through one is seen through the other:</P>
      <MemorySteps name="shared" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>Shared(0)</C> makes a shared value. <C>update</C> changes it, <C>get</C> reads it.</li>
        <li><C>update</C> holds the value&apos;s lock while its function runs, so updates from many tasks, on any number of cores, never lose one.</li>
        <li>Seeing <C>Shared</C> in code tells every reader: this one is shared.</li>
      </ul>
      <H2>What update gives</H2>
      <P>
        <C>update</C> gives the new value, read while the lock is still held, so no other task can change it in
        between. It may be left unused. <C>update_with</C> takes a function that gives a pair, the new value and a
        result, and gives the result: take something and know what you took, in one step:
      </P>
      <Ex name="memory/update-gives" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/06-memory.md" label="spec 6.2 · shared state" />
        <SrcRef file="tests/conformance/06-memory/shared-update-gives-a-result.kav" label="tested" />
        <SrcRef file="docs/decisions/0095-shared-update-gives-a-result.md" label="decision 0095" />
      </div>
      <P>
        An <C>update</C> whose last step changes the value, such as a <C>push</C>, an <C>insert</C> or a{" "}
        <C>+</C> of a list, makes the change in place: the <C>Shared</C> lets go of the value for it, so a loop of
        updates copies only what is added, whatever the value&apos;s size:
      </P>
      <Ex name="memory/update-in-place" />
      <SrcRef file="docs/spec/06-memory.md" line={245} label="spec 6.2 · an update in place" />
      <H2>Given only as its own type</H2>
      <P>
        Every copy of a <C>Shared</C> sees one value. Here <C>kept</C> promises at most 4 characters, and{" "}
        <C>sign</C> could put a longer text in it. So it is refused, though a <C>String&lt;max: 4&gt;</C> on its own
        fits where a <C>String</C> goes:
      </P>
      <Ex name="memory/shared-wider.fails" />
      <P>Make it with the wider type from the start. The text that went in doesn&apos;t change:</P>
      <Ex name="memory/shared-wider" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="tests/conformance/06-memory/a-shared-is-given-only-as-its-own-type.kav" label="refused, tested" />
        <SrcRef file="tests/conformance/06-memory/a-new-shared-takes-the-type-written.kav" label="the type written, tested" />
      </div>
      <H2>The function given to update can&apos;t wait</H2>
      <P>
        While <C>update</C>&apos;s function runs, every other task that wants the value waits for it. A function that
        sleeps, reads a file, calls the network or waits for a task would hold them all up, or lock two tasks against
        each other for good. So a wait there is refused:
      </P>
      <Ex name="memory/update-wait.fails" />
      <P>The fix: get what the update needs first, then update. The lock is held only for the quick change:</P>
      <Ex name="memory/update-first" />
      <P>A wait hidden inside another function can&apos;t be seen while compiling, so it stops the program instead, with the same advice:</P>
      <Ex name="memory/update-through.panics" />
      <P>
        A file call reached that way is the exception: it runs at once and keeps the turn, so the update goes on
        (<Link href="/docs/concurrency/how-tasks-run/#file-calls-are-waits-too">File calls are waits too</Link>):
      </P>
      <Ex name="memory/update-file" />
      <H2>A panic inside update</H2>
      <P>
        A panic in another task stops only that task. If it happens inside <C>update</C>&apos;s function, the value
        stays as it was, and other tasks can go on using it:
      </P>
      <Ex name="memory/update-panic" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>The panic is printed to standard error, with its place, so it isn&apos;t in the box above.</li>
        <li>The half-done change is never seen: <C>total</C> is still <C>10</C>, and the next <C>update</C> works.</li>
      </ul>
      <SrcRef file="tests/conformance/09-concurrency/a-panic-inside-update-lets-the-value-go.kav" label="a panic inside update, tested" />
      <H2>An update inside an update</H2>
      <P>
        Inside <C>update</C>&apos;s function, <C>get</C> gives the value from before the <C>update</C>, and another{" "}
        <C>Shared</C> may be updated:
      </P>
      <Ex name="memory/update-inside-others" />
      <P>
        Updating the same <C>Shared</C> again, with <C>update</C> or <C>update_with</C>, inside its own panics: the
        outer one would store its value over the inner one&apos;s change, so that change would be lost without a word:
      </P>
      <Ex name="memory/update-inside.panics" />
      <P>
        Another task&apos;s <C>update</C> of the same value isn&apos;t inside this one: it waits until this one ends, and
        nothing panics.
      </P>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/06-memory.md" label="spec 6.2 · an update inside its own update" />
        <SrcRef file="compiler/interp/src/shared_update.rs" line={33} label="the check, interpreter" />
        <SrcRef file="runtime/native/src/send/update.rs" line={37} label="the check, built programs" />
        <SrcRef file="tests/conformance/06-memory/update-inside-its-own-update-panics.kav" label="tested" />
        <SrcRef file="tests/conformance/06-memory/update-inside-update-reads-and-changes-others.kav" label="others, tested" />
        <SrcRef file="tests/conformance/06-memory/update-with-inside-its-own-update-panics.kav" label="update_with, tested" />
        <SrcRef file="tests/conformance/06-memory/another-tasks-update-waits-for-the-lock.kav" label="another task waits, tested" />
      </div>
      <H2>Two updates that wait for each other</H2>
      <P>
        An <C>update</C> inside an <C>update</C> waits for its value&apos;s lock. Two tasks can each hold one value and
        wait for the other&apos;s. Then the task whose wait would close the circle panics with &ldquo;these{" "}
        <C>update</C>s wait for each other&rdquo;, and the other task goes on and ends both its updates. Nothing waits
        for ever:
      </P>
      <CodeBlock code={specBlock("06-memory.md", "6.2", 4)} />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>It depends on timing: when the two <C>update</C>s don&apos;t overlap, both end and nothing panics.</li>
        <li>
          Only tasks that compute on several cores at once can overlap: those started with <C>spawn cores</C>, in
          native code: <C>run --native</C> and every <C>kavach build</C>, with LLVM or Cranelift. The interpreter
          (<C>kavach run</C>) runs such tasks in turn on one core, so the same program ends there without a panic. Other tasks take turns
          at every <C>update</C>, so they can&apos;t cross.
        </li>
        <li>The fix: never update two <C>Shared</C> values inside each other in both orders. Pick one order and keep it everywhere.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/06-memory.md" label="spec 6.2 · crossed updates" />
        <SrcRef file="docs/decisions/0153-crossed-updates-panic.md" label="decision 0153" />
        <SrcRef file="runtime/native/src/send/crossed.rs" line={27} label="the message" />
        <SrcRef file="tests/conformance/06-memory/crossed-updates-never-wait-for-ever.kav" label="tested" />
      </div>
      <H2>Links back: Weak</H2>
      <P>
        A <C>Shared</C> that holds a way back to itself, directly or through others, makes a cycle, and nothing in a
        cycle is freed. <C>Weak&lt;T&gt;</C> points to a <C>Shared</C> without keeping it alive: <C>s.weak()</C> makes
        one, and <C>w.shared()</C> gives the <C>Shared</C> back while it lives, and <C>none</C> once it was freed:
      </P>
      <Ex name="memory/weak" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>A door points back to its room with a <C>Weak</C>, so the room and its doors make no cycle.</li>
        <li>A <C>Shared</C> lives until the end of the block that holds it. <C>hall</C> isn&apos;t read after the update, but lives to the end of <C>main</C>, so <C>back.shared()</C> still finds it. What <C>w.shared()</C> gives depends on the blocks, as written, not on where a <C>Shared</C> was last used.</li>
        <li>A <C>Weak</C> prints as <C>&lt;Weak&gt;</C>, and a <C>Shared</C> as <C>&lt;Shared&gt;</C>: the type&apos;s name, never what it holds. Ask <C>w.shared()</C> to see whether the value still lives.</li>
      </ul>
      <H2>A cycle is reported</H2>
      <P>
        There is no cycle collector: a leaked cycle is a bug to fix. <C>kavach run</C> and <C>kavach test</C> report
        each <C>Shared</C> still alive when the program ends, which only a cycle can keep, with the line that made it:
      </P>
      <CodeBlock code={leak.files[0].code} file="src/main.kav" />
      <Terminal session={leak.output ?? ""} />
      <P>
        The report goes to standard error. A built program does the same when run with{" "}
        <C>KAVACH_CHECK_LEAKS=1</C>, and otherwise pays nothing for it. After a task panicked, a built program
        leaves the report out: what the task&apos;s calls held is never let go of, so a <C>Shared</C> still alive is no
        sign of a cycle.
      </P>
      <SrcRef file="docs/spec/06-memory.md" label="spec 6.2 · the cycle report" />
    </>
  ),
};
