import Link from "next/link";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import type { LessonDoc } from "@/lib/chapter";
import { OpTable } from "./operator-tables";
import { Ex, H2, P } from "./parts";

// ---------- UUIDs ----------
//
// Spec 14.36: std.uuid, written in Kavach (stdlib/uuid/uuid.kav): making
// v4 and v7 ids, reading and writing their text, their version, their
// order, and JSON. New ids differ on every run, so the samples print only
// what stays the same: versions, lengths and comparisons.

const SPEC = "docs/spec/14-standard-library/36-uuid.md";
const TESTS = "tests/conformance/14-standard-library";
const list = "m-0 flex list-disc flex-col gap-1.5 pl-5";

export const uuidDoc: LessonDoc = {
  lead: "std.uuid makes and reads UUIDs: 128-bit ids written as 32 hexadecimal digits in five groups. uuid.v4() is random, uuid.v7() is ordered by time, and uuid.parse reads one from text. It is written in Kavach, on std.random and the clock.",
  simple: <>A UUID is a name for a thing that nobody else will ever pick by chance, like an order number that no other shop in the world will use. A program makes one without asking a database for the next number.</>,
  minutes: 5,
  before: ["standard-library/random-numbers", "standard-library/json"],
  body: (
    <>
      <P>
        <C>use std.uuid</C> brings in the module, written in Kavach in <C>stdlib/uuid/uuid.kav</C>. A new id is
        different on every run, so this sample prints only what stays the same:
      </P>
      <Ex name="uuid/basics" />
      <ul className={list}>
        <li><C>uuid.Uuid</C> is the type, and <C>uuid.v7()</C> makes a new one. Making one draws random bits, so the function says <C>uses Random</C>.</li>
        <li><C>uuid.parse</C> reads upper or lower case; a <C>Uuid</C> is always written in lower case.</li>
        <li><C>id.version()</C> says how it was made: <C>4</C> for random, <C>7</C> for ordered by time.</li>
      </ul>
      <H2>Every function and method</H2>
      <OpTable
        title="Making, reading, printing and comparing"
        sample="uuid/t-uuid"
        formHeader="Written"
        resultNote={`id is uuid.parse("0190163D-8694-739B-AEA5-966C26F8AD91"). Each example is printed.`}
        rows={[
          ["uuid.v4()", "Random", "122 random bits, version 4", "uuid.v4().version()"],
          ["uuid.v7()", "Ordered by time", "The milliseconds since 1970 in its first 48 bits, then 74 random bits", "uuid.v7().version()"],
          ["uuid.parse(text)", "Read", "The UUID text writes, in either case; fails with Invalid(text)", 'uuid.parse("0190163D-8694-739B-AEA5-966C26F8AD91")'],
          ["u.version()", "Version", "The 4 bits that say how it was made", "id.version()"],
          ["print(u), `{u}`, u.display()", "Write", "Lower case, in groups of 8, 4, 4, 4 and 12 digits", "`order {id}`"],
          ["a < b", "Order", "By their bits as unsigned numbers, which is also the order of their text", "uuid.Uuid(high: 0, low: 0) < id"],
          ["a == b", "Equal", "When their bits are; case doesn't matter in the text read", 'id == try uuid.parse("0190163d-8694-739b-aea5-966c26f8ad91")'],
        ]}
      />
      <H2>Version 7 sorts by time</H2>
      <P>
        A <C>v7</C> made in a later millisecond sorts after one made earlier: as a <C>Uuid</C>, as text, and in a
        database&apos;s index. So new rows go at the end of the index, not all over it:
      </P>
      <Ex name="uuid/order" />
      <ul className={list}>
        <li>Two made in the same millisecond are in a random order. RFC 9562 allows that, and it needs nothing shared between tasks.</li>
        <li><C>uuid.Uuid(high: -1, low: -1)</C> is the max UUID, all bits 1, and <C>uuid.Uuid(high: 0, low: 0)</C> the nil UUID.</li>
        <li>A <C>Uuid</C> is a record of two <C>Int</C>s, <C>high</C> and <C>low</C>: its first and last 64 bits. An <C>Int</C> whose first bit is 1 is negative, yet the order still compares the bits as unsigned numbers, so the max UUID sorts last.</li>
      </ul>
      <H2>Text that is no UUID</H2>
      <P>
        <C>uuid.parse</C> reads exactly 36 characters: digits in groups of 8, 4, 4, 4 and 12, with a <C>-</C> between
        them. Any version is read, the nil UUID too. Braces, digits without the <C>-</C>s, spaces and anything else
        fail with <C>Invalid(text)</C>:
      </P>
      <Ex name="uuid/refused" />
      <H2>In JSON</H2>
      <P>
        A <C>Uuid</C> is its text in <Link href="/docs/standard-library/json/">JSON</Link>. Decoding reads it as{" "}
        <C>uuid.parse</C> does, and other text is a problem that says what was expected:
      </P>
      <Ex name="uuid/json" />
      <P>
        <C>std.uuid</C> is in the standard library, not a package, because JSON holds a <C>Uuid</C> as text, which the
        runtime does for a few standard types only, and because database packages, web servers and programs that pass
        ids between them should share one type.
      </P>
      <ul className={list}>
        <li>The random bits are <Link href="/docs/standard-library/random-numbers/">std.random</Link>&apos;s: from the system&apos;s secure generator when a program runs, and from the seed inside <C>random.seeded</C>, where one seed gives the same UUIDs.</li>
        <li><C>uuid.v7()</C> panics when the clock is before 1970 or past the year 10889, whose times don&apos;t fit in 48 bits.</li>
        <li>Not yet: a 16-byte form (<C>u.bytes()</C>), and reading the form in braces or without dashes.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={SPEC} label="spec 14.36 · std.uuid" />
        <SrcRef file="stdlib/uuid/uuid.kav" line={19} symbol="pub type Uuid" />
        <SrcRef file="stdlib/uuid/uuid.kav" line={62} symbol="pub fn parse" />
        <SrcRef file="stdlib/uuid/uuid.kav" line={97} symbol="pub fn v4" />
        <SrcRef file="stdlib/uuid/uuid.kav" line={107} symbol="pub fn v7" />
      </div>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={`${TESTS}/uuids-read-and-write-their-text.kav`} label="text, tested" />
        <SrcRef file={`${TESTS}/uuids-refuse-anything-else.kav`} label="refused text, tested" />
        <SrcRef file={`${TESTS}/uuid-v4-is-random-with-version-4.kav`} label="v4, tested" />
        <SrcRef file={`${TESTS}/uuid-v7-sorts-by-time.kav`} label="v7 order, tested" />
        <SrcRef file={`${TESTS}/uuids-are-text-in-json.kav`} label="JSON, tested" />
      </div>
    </>
  ),
};
