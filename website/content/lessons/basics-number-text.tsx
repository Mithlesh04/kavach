import Link from "next/link";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import type { LessonDoc } from "@/lib/chapter";
import { Ex, H2, P } from "./parts";
import { Table } from "./spec-table";

// ---------- Strings › Numbers as text ----------
//
// Spec 14.2, "Numbers as text for people": x.text(places:, thousands:).

const TESTS = "tests/conformance/14-standard-library";

export const numberTextDoc: LessonDoc = {
  lead: "x.text(places: 2, thousands: \",\") writes a number for people to read: 1,234,567.90.",
  simple: <>A price tag says 4.50, not 4.5, and a big number is easier to read as 1,234,567. This method writes a number the way a price tag or a report does.</>,
  minutes: 3,
  before: ["basics/strings/interpolation"],
  body: (
    <>
      <Ex name="strings/number-text" />
      <P>Every number type has <C>text</C>. Both arguments may be left out:</P>
      <Table
        wrapFirst
        header={["Argument", "What it does", "Example", "Result"]}
        rows={[
          ["`places: n`", "Always `n` digits after the point: zeros are added, and more digits are rounded", "`4.5.text(places: 2)`", "`4.50`"],
          ["`thousands: mark`", "Puts `mark`, any text, between each three digits before the point", "`1234567.text(thousands: \",\")`", "`1,234,567`"],
          ["Both", "The two together", "`total.text(places: 2, thousands: \",\")` above", "`-1,234,567.90`"],
        ]}
      />
      <P>
        A template has no form of its own for this: write the call in its braces,{" "}
        <C>{"`{price.text(places: 2)}`"}</C>. <C>String(x)</C> and <C>{"`{x}`"}</C> give the form a program reads
        back.
      </P>
      <H2>How it rounds</H2>
      <Ex name="strings/number-text-rules" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>A half is rounded away from zero, as <Link href="/docs/basics/math/rounding/">round</Link> does.</li>
        <li>A <C>Float</C> is rounded from the exact value it holds, and it holds <C>2.675</C> as a little less. A <Link href="/docs/basics/data-types/decimal/">Decimal</Link> holds the amount as written, so use one for money.</li>
        <li>With <C>places: 0</C> there is no point.</li>
        <li>A number that comes out as zero has no minus sign.</li>
        <li>With <C>places</C>, a float is never written with an exponent.</li>
        <li>The point is always <C>.</C>, and <C>thousands</C> is never put after it.</li>
        <li><C>NaN</C> and the infinities are <C>NaN</C>, <C>inf</C> and <C>-inf</C>, whatever the arguments.</li>
      </ul>
      <H2>What is refused</H2>
      <P>
        <C>places</C> is from 0 to 1,000,000. Anything else is a panic, or a compile error when it is known while
        compiling:
      </P>
      <Ex name="strings/number-text-places.fails" />
      <P>JavaScript&apos;s <C>toFixed</C> and <C>toLocaleString</C> are errors that name <C>text</C>:</P>
      <Ex name="strings/number-text-to-fixed.fails" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/14-standard-library/02-built-in-methods.md" label="spec 14.2 · numbers as text" />
        <SrcRef file={`${TESTS}/number-text-for-people.kav`} label="tested" />
        <SrcRef file={`${TESTS}/number-text-known-bad-places-is-an-error.kav`} label="refused, tested" />
        <SrcRef file={`${TESTS}/number-text-places-below-zero-panic.kav`} label="the panic, tested" />
      </div>
    </>
  ),
};
