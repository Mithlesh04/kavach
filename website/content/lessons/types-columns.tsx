import Link from "next/link";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import type { LessonDoc } from "@/lib/chapter";
import { Ex, H2, Note, P } from "./parts";
import { WhatIsTested } from "./tested-table";

// ---------- Column Layouts ----------
//
// Spec 2.26: a record type that implements `Columns` is kept field by field
// in every list of it (struct of arrays). Same results; only plain fields;
// written on the declaration; never with `Drop`; rows stay the default.

const SPEC = "docs/spec/02-types/26-column-layouts.md";
const TESTS = "tests/conformance/02-types";

export const columnsDoc: LessonDoc = {
  lead: "A record type that implements Columns is kept field by field in every list of it, so a loop over a few fields of many items reads only the memory those fields are in.",
  simple: (
    <>
      A class keeps one folder per pupil, with every mark inside. To find the class&apos;s average in maths, a
      teacher opens every folder. Keeping one sheet per subject instead, with every pupil&apos;s mark on it, means
      reading a single sheet. <C>Columns</C> keeps a list the second way.
    </>
  ),
  minutes: 5,
  before: ["types/records", "collections/lists"],
  body: (
    <>
      <P>
        A list of records keeps each record&apos;s fields together, one record after another. Write{" "}
        <C>: Columns</C> on a record type, and every list of it is kept field by field instead: all the{" "}
        <C>x</C> values one after another, then all the <C>y</C> values, and so on. C++ programmers call this
        <em> struct of arrays</em>.
      </P>
      <Ex name="types/columns" />
      <P>
        A loop that reads or changes a few fields of many items (particles, bodies in a physics step, the rows of a
        table) then reads only the memory those fields are in, and the processor can work on several items at once.
      </P>
      <H2>The same results</H2>
      <P>
        <C>Columns</C> changes only where the fields are in memory. A list of a <C>Columns</C> type is an ordinary
        list (<C>[Particle]</C>), and an item taken out of it is an ordinary record. Indexing, <C>push</C>,{" "}
        <C>for</C>, sorting, printing, comparing, JSON, passing it to a function or a task, and{" "}
        <Link href="/docs/speed/gpu/">GPU</Link> code all give what they give for any other record. The interpreter
        and native code give the same results with it and without it.
      </P>
      <H2>Only plain fields</H2>
      <P>
        Every field must be a plain value: a number other than <C>Decimal</C> and <C>BigInt</C>, a <C>Bool</C> or a{" "}
        <C>Char</C>. Text, a list, an optional, another record or a type parameter is a compile error that names the
        field, and so is a union:
      </P>
      <Ex name="types/columns-fields.fails" />
      <H2>Written on the type</H2>
      <P>
        <C>Columns</C> goes where the type is declared, so every list of the type, in every module, is kept the same
        way. Adding it in an <Link href="/docs/types/extend/">extend</Link> is a compile error:
      </P>
      <Ex name="types/columns-extend.fails" />
      <H2>Not with Drop</H2>
      <P>
        Each value of a type that implements <C>Drop</C> is an object of its own, kept until its <C>drop</C> runs. So
        a type can&apos;t be both:
      </P>
      <Ex name="types/columns-drop.fails" />
      <H2>Which lists</H2>
      <P>
        Every list of the type: <C>[Particle]</C>, a list with <C>len</C> or <C>max</C>, and{" "}
        <C>Ring&lt;Particle&gt;</C>. A single record, a record in a dict or a set, or a record in another
        record&apos;s field is kept as any record is.
      </P>
      <H2>A choice, not the default</H2>
      <P>
        Taking an item out whole (<C>const p = ps[i]</C>) or putting one in whole (<C>ps.push(p)</C>) gathers or
        spreads its fields over the columns, which costs more than with rows. So rows stay the default. Choose{" "}
        <C>Columns</C> for a type when a profile shows loops that read a few of its fields.
      </P>
      <Note>
        Native code (LLVM and Cranelift builds) keeps such lists by columns. The interpreter keeps every list its own
        way and gives the same results. Text fields and records as fields are compile errors today.
      </Note>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={SPEC} label="spec 2.26 · column layouts" />
        <SrcRef file="docs/decisions/0218-column-layouts.md" label="decision 0218" />
        <SrcRef file="compiler/checker/src/columns.rs" line={41} label="the field check" />
        <SrcRef file="compiler/backend/cranelift/src/columns.rs" line={5} label="lists by columns" />
        <SrcRef file={`${TESTS}/a-columns-record-gives-the-same-results.kav`} label="same results, tested" />
      </div>
      <WhatIsTested number="2.26" />
    </>
  ),
};
