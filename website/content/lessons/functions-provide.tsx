import Link from "next/link";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import type { LessonDoc } from "@/lib/chapter";
import { Ex, H2, Note, P } from "./parts";
import { WhatIsTested } from "./tested-table";

// ---------- Provided Values ----------
//
// Spec 3.12: `provide Name = value { ... }` gives a value of the program's
// own type to all the code its block runs; `Name.current()` reads it as a
// `Name?`. Tasks keep the values provided where they were spawned.

const SPEC = "docs/spec/03-functions.md";
const TESTS = "tests/conformance/03-functions";
const list = "m-0 flex list-disc flex-col gap-1.5 pl-5";

export const providedDoc: LessonDoc = {
  lead: "provide gives a value to all the code its block runs, however deep in its calls, so the value doesn't have to be passed down through every function in between. A theme, a locale and a request's id are such values.",
  simple: <>Imagine a teacher who says &quot;for this lesson, everyone writes in blue ink&quot;. Nobody passes the rule from desk to desk: everyone in the room hears it, and it stops when the lesson ends. <C>provide</C> is that announcement, and <C>current()</C> is a student checking what was said.</>,
  minutes: 6,
  before: ["functions/functions", "types/optionals"],
  body: (
    <>
      <P>
        <C>page</C> doesn&apos;t take a theme, yet <C>label</C>, which it calls, reads one. Inside the{" "}
        <C>provide</C> block, <C>Theme.current()</C> gives the value provided; outside it, <C>none</C>:
      </P>
      <Ex name="functions/provide" />
      <ul className={list}>
        <li><C>Name.current()</C> gives a <C>Name?</C>: the value of the innermost <C>provide Name</C> block running around the call, or <C>none</C>. The code that reads it decides what a missing value means, usually with <Link href="/docs/types/optionals/">??</Link>.</li>
        <li>The value ends with its block, however the block ends: by its value, an error, a <C>return</C>, a <C>break</C> or a panic.</li>
        <li><C>value</C> is worked out once, before the block starts. The block is a plain block: <C>try</C>, <C>return</C>, <C>break</C> and <C>continue</C> act as they would without it, and its value is the expression&apos;s value.</li>
        <li><C>provide</C> is a keyword only at the start of an expression, before a type&apos;s name and <C>=</C>.</li>
      </ul>
      <P>This is what React calls context. Here the compiler checks the type of every value provided and read.</P>
      <H2>The value&apos;s type is its name</H2>
      <P>
        <C>Name</C> is a type the program declares: a record, a union or a{" "}
        <Link href="/docs/types/distinct-types/">distinct type</Link>. A type gives one value at a time, so two values
        that hold text need two types, such as <C>type RequestId = distinct String</C> and{" "}
        <C>type Locale = distinct String</C>. A built-in type is refused:
      </P>
      <Ex name="functions/provide-builtin.fails" />
      <ul className={list}>
        <li>Refused too: an alias, a type with type parameters, and a type that has its own <C>current</C> function.</li>
        <li>Code that can&apos;t name the type can&apos;t provide or read it. A package that doesn&apos;t make the type <C>pub</C> keeps the value to itself.</li>
      </ul>
      <P>As for any optional, the compiler makes the reader handle <C>none</C>:</P>
      <Ex name="functions/provide-unchecked.fails" />
      <H2>Nesting</H2>
      <P>An inner <C>provide</C> of the same type hides the outer one until the inner block ends. Values of different types don&apos;t affect each other:</P>
      <Ex name="functions/provide-nested" />
      <H2>Tasks and lambdas</H2>
      <P>
        A task keeps the values provided where it was <Link href="/docs/concurrency/tasks/">spawned</Link>, as they were at
        the spawn, even after the block ends. Each task has its own copies, as of any value it is given:
      </P>
      <Ex name="functions/provide-tasks" />
      <ul className={list}>
        <li>A value a task provides is seen only by that task and the tasks it spawns.</li>
        <li>A lambda reads the value provided where it is called, not where it was made.</li>
        <li>Generated tests and <C>example</C>s call a function with nothing provided. A <C>test</C> block can provide values, as any code can.</li>
      </ul>
      <Note>
        Not part of this version: a type with type parameters (<C>provide Slot&lt;Int&gt; = …</C>), a type named through
        its module (<C>provide ui.Theme</C>: write <C>{"use ui.{Theme}"}</C> first), and a way to make a missing value a
        compile error. Whether an agent started inside a <C>provide</C> block sees its values is not decided.
      </Note>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={SPEC} line={340} label="spec 3.12 · provided values" />
        <SrcRef file="docs/decisions/0162-provided-values.md" label="decision 0162" />
        <SrcRef file="compiler/checker/src/provided.rs" line={19} symbol="fn provide" label="what can be provided" />
        <SrcRef file="compiler/checker/src/provided.rs" line={73} symbol="fn provided_read" label="current()" />
        <SrcRef file="compiler/interp/src/provided.rs" line={15} symbol="fn provide" />
        <SrcRef file="compiler/lower/src/lower_provide.rs" line={16} symbol="fn provide" label="in native code" />
      </div>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={`${TESTS}/provide-gives-a-value-to-the-calls-in-its-block.kav`} label="tested" />
        <SrcRef file={`${TESTS}/a-provided-value-ends-with-its-block.kav`} label="ends with its block, tested" />
        <SrcRef file={`${TESTS}/a-spawned-task-keeps-the-provided-values.kav`} label="tasks, tested" />
        <SrcRef file={`${TESTS}/only-a-programs-own-type-can-be-provided.kav`} label="own types only, tested" />
      </div>
      <WhatIsTested number="3.12" />
    </>
  ),
};
