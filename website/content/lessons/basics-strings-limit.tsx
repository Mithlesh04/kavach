import Link from "next/link";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import type { LessonDoc } from "@/lib/chapter";
import { Ex, H2, P } from "./parts";
import { Table } from "./spec-table";

// ---------- Strings › Text with a limit ----------
//
// Spec 2.1 (decision 0222): String<max: n> is text of at most n bytes.

const TESTS = "tests/conformance/02-types";

export const limitedTextDoc: LessonDoc = {
  lead: "String<max: 12> is text of at most 12 bytes. Wherever text is read, it is an ordinary String.",
  simple: <>Like a name field on a paper form with 12 boxes: you can write a short name, but there is no room for a thirteenth letter. The type says how many boxes there are.</>,
  minutes: 3,
  before: ["basics/strings/making-strings"],
  body: (
    <>
      <Ex name="strings/max" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>It prints, compares and joins as a <C>String</C>, and has a <C>String</C>&apos;s methods.</li>
        <li>The limit counts bytes of UTF-8, not characters: <C>日本</C> is 2 characters and 6 bytes.</li>
        <li><C>is_full()</C> says whether no other byte fits. A plain <C>String</C> has no <C>is_full</C>, as it has no limit.</li>
        <li>The limit is from 0 to 4,294,967,294: a literal, a constant or a number parameter.</li>
      </ul>
      <H2>Text that is too long</H2>
      <Table
        wrapFirst
        header={["The text", "What happens", "Example", "Result"]}
        rows={[
          ["Known while compiling", "A compile error", "`const short: String<max: 4> = \"hello\"`", "`text of 5 bytes doesn't fit`"],
          ["Known only while running", "The program panics", "`note(\"sum: 30 and more\")`, its result a `String<max: 12>`", "`text of 16 bytes doesn't fit`"],
        ]}
      />
      <Ex name="strings/max-literal.fails" />
      <Ex name="strings/max-past.panics" />
      <P>
        No <C>try</C> is needed: the text is checked where it is given. This is unlike a{" "}
        <Link href="/docs/collections/collections-with-a-limit/">list with a limit</Link>, where giving a plain list
        takes <C>try</C>.
      </P>
      <H2>Which values keep the limit</H2>
      <P>
        The limit is in the type, not in the value. So <C>let copy = line</C> makes a plain <C>String</C>, which may
        grow; a <C>const</C> keeps the limit. A function can take the limit as a{" "}
        <Link href="/docs/types/generics/#numbers-in-types">number parameter</Link>, worked out from the text given. For
        a text literal, it is the literal&apos;s own length in bytes:
      </P>
      <Ex name="strings/max-parameter" />
      <P>
        On a <Link href="/docs/tools/boards/">board</Link>, which has no heap, this is how a program keeps text.
      </P>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/02-types/01-built-in-types.md" line={183} symbol="Text with a limit" label="spec 2.1 · text with a limit" />
        <SrcRef file="docs/decisions/0222-embedded-no-heap.md" label="decision 0222" />
        <SrcRef file="compiler/checker/src/always_panics/texts.rs" line={90} symbol="doesn't fit String<max" label="the compile-time check" />
        <SrcRef file={`${TESTS}/text-with-a-limit-is-a-string-where-read.kav`} label="a String where read, tested" />
        <SrcRef file={`${TESTS}/text-with-a-limit-is-full-at-max-bytes.kav`} label="is_full, tested" />
        <SrcRef file={`${TESTS}/text-past-its-max-panics.kav`} label="too long, tested" />
        <SrcRef file={`${TESTS}/a-text-limit-is-worked-out-from-the-text-given.kav`} label="a number parameter, tested" />
      </div>
    </>
  ),
};
