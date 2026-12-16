import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import type { LessonDoc } from "@/lib/chapter";
import { Ex, H2, P } from "./parts";

// ---------- Data Types › Char ----------
//
// Spec 2.1; text of one character as a Char is decision 0295.

export const charDoc: LessonDoc = {
  lead: "Char is one character, written in single quotes: 'k', '日'. Where a Char is expected, \"k\" is one too.",
  simple: <>A <C>Char</C> is one letter, digit or symbol, like one tile in a word game. Text is a row of such tiles, and the letters can come from any writing system.</>,
  minutes: 2,
  body: (
    <>
      <Ex name="datatypes/char" />
      <P>
        A <C>Char</C> can be any Unicode character. <C>Int(&apos;a&apos;)</C> gives its code, <C>97</C>, and{" "}
        <C>chars()</C> splits text into its characters.
      </P>
      <P>
        <C>Char(text)</C> reads text of exactly one character. It trims nothing, so a space is a <C>Char</C>, and
        text with more than one character fails:
      </P>
      <Ex name="datatypes/char-text" />
      <P>
        A <C>Char</C> reads the escapes a template does, and <C>{"\\'"}</C> for its own quote. Its code may be too
        big for a small whole-number type, and then converting panics, as for any number:
      </P>
      <Ex name="datatypes/char-escapes" />
      <P>An escape a <C>Char</C> doesn&apos;t know is a compile error:</P>
      <Ex name="datatypes/char-unknown-escape.fails" />
      <Ex name="datatypes/char-too-big.panics" />
      <H2>Text of one character</H2>
      <P>
        Text in double quotes with exactly one character in it is a <C>Char</C> wherever a <C>Char</C> is expected.
        So <C>word[0] == &quot;h&quot;</C> means <C>word[0] == &apos;h&apos;</C>:
      </P>
      <Ex name="datatypes/char-from-text" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>It works beside a <C>Char</C> in a comparison, as an argument, in a pattern, as an item of a <C>[Char]</C>, as a key of a <C>{"{Char: T}"}</C>, and where a <C>Char?</C> goes.</li>
        <li>Where nothing expects a <C>Char</C>, <C>&quot;h&quot;</C> is a <C>String</C>, as <C>first</C> is above.</li>
        <li>It is decided while compiling, so it costs nothing while the program runs.</li>
      </ul>
      <P>Text of any other length is refused, and the error counts its characters:</P>
      <Ex name="datatypes/char-two.fails" />
      <P>
        What looks like one character may be several: an <C>é</C> can be an <C>e</C> followed by an accent, and a flag
        is two. The error then lists the code of each.
      </P>
      <P>
        Only text written in place counts. A <C>String</C> variable is never a <C>Char</C>, whatever it holds. Compare{" "}
        <C>String(c)</C> with it, or make a <C>Char</C> with <C>Char(text)</C>:
      </P>
      <Ex name="datatypes/char-variable.fails" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/02-types/01-built-in-types.md" label="spec 2.1 · Char" />
        <SrcRef file="docs/decisions/0295-text-of-one-character-as-a-char.md" label="decision 0295" />
        <SrcRef file="tests/conformance/02-types/text-of-one-character-is-a-char-where-one-is-expected.kav" label="tested" />
        <SrcRef file="tests/conformance/02-types/text-of-other-lengths-is-not-a-char.kav" label="other lengths, tested" />
      </div>
    </>
  ),
};
