import Link from "next/link";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import type { LessonDoc } from "@/lib/chapter";
import { Ex, H2, P } from "./parts";
import { Table } from "./spec-table";

const SPEC = "docs/spec/01-basics/16-tags.md";

// ---------- Tags ----------

export const tagsDoc: LessonDoc = {
  lead: "A tag is a function call written as HTML: <p class=\"big\">Hi</p> is the call p(class: \"big\", children: [\"Hi\"]), checked as any call.",
  simple: <>If you know HTML, you can already read tags. Here each tag is a function of your program, so the compiler checks every name, every attribute and every value, as it checks a call.</>,
  minutes: 4,
  before: ["functions/functions"],
  body: (
    <>
      <P>
        Each tag names a function. Its attributes are named arguments, and its content is the list given to{" "}
        <C>children</C>. The two lines print the same, as they are the same calls:
      </P>
      <Ex name="tags/tag-call" />
      <Table
        header={["Written", "Means"]}
        rows={[
          ["`<hr />`", "`hr()`"],
          ["`<div class=\"a\">…</div>`", "`div(class: \"a\", children: […])`"],
          ["`<button disabled>Save</button>`", "`button(disabled: true, children: [\"Save\"])`"],
          ["`<cart_row item={i} />`", "`cart_row(item: i)`: braces hold any expression"],
          ["`<roop.main>…</roop.main>`", "A module's function: `roop.main(children: […])`"],
        ]}
      />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>There is no new kind of value and no cost while running: a tag is its call. The two forms mix.</li>
        <li>Your own functions are the tags, or a package&apos;s: a page&apos;s HTML, an email, a screen of a UI package.</li>
        <li>A tag with no content ends with <C>/&gt;</C>, and a closing tag repeats the name.</li>
        <li>A <C>&lt;</C> starts a tag only where a value may start and a letter follows: <C>price &lt;limit</C> still compares.</li>
      </ul>
      <H2>Names are the functions&apos; own</H2>
      <P>A tag is written as its function is declared, in <C>snake_case</C>. A name in React&apos;s style is refused, and the fix is offered:</P>
      <Ex name="tags/tag-name.fails" />
      <P>An attribute is a named argument, so a wrong name is the error a call gets, with the name it may have meant:</P>
      <Ex name="tags/tag-attr.fails" />
      <SrcRef file={SPEC} label="spec 1.16 · tags" />
    </>
  ),
  quiz: [
    {
      type: "choice",
      prompt: <>What does <C>{"<item name=\"soda\" />"}</C> mean?</>,
      options: [
        "The call item(name: \"soda\")",
        "A text value holding HTML",
        "A new kind of element value, built while the program runs",
      ],
      answer: 0,
      explain: "A tag is a function call: attributes are named arguments, and content goes to children. The compiler checks it as that call.",
    },
  ],
};

export const tagContentDoc: LessonDoc = {
  lead: "A tag's content is the list given to children: its text, its holes {…} and its tags, in order. if and for work in a hole.",
  simple: <>The content between the tags is a list, written the way the page should read. Braces let you put a value in it, or a choice or a loop, as you would in a list.</>,
  minutes: 4,
  before: ["basics/tags"],
  body: (
    <>
      <Ex name="tags/tag-holes" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>An <C>if</C> with no <C>else</C> may give nothing; a <C>for</C> gives one item a round.</li>
        <li>Text keeps its spaces as JSX leaves them: line breaks at the start and end of a piece of text are dropped, and lines of text are joined with one space.</li>
        <li>Text and the values beside it make one item: <C>Items: {"{count}"} in {"{city}"}</C> is one text, so a sentence stays whole.</li>
        <li><C>{"{"}</C>, <C>{"}"}</C>, <C>&lt;</C> and <C>&gt;</C> as text go in a hole: <C>{"{\"{\"}"}</C>. A comment is written <C>{"{/* … */}"}</C>.</li>
      </ul>
      <H2>What a hole gives</H2>
      <Table
        header={["The hole's type", "Gives"]}
        rows={[
          ["An item, `T`", "That item"],
          ["A list `[T]`", "Its items, in order"],
          ["An optional `T?`", "Its item, or nothing"],
          ["Text, a number, or a type with `Display`", "A text item"],
          ["`Bool`", "An error: write `{if ok { … }}`"],
          ["A secret as text", "An error, as in a template"],
        ]}
      />
      <P>
        The attributes are worked out first, then the content, then <C>key</C>: a call&apos;s order. So children run
        before the function that holds them, which differs from React. A value reaches what runs inside with{" "}
        <C>provide</C>.
      </P>
      <SrcRef file={SPEC} label="spec 1.16 · content" />
    </>
  ),
};

export const tagTextDoc: LessonDoc = {
  lead: "When children holds a type other than String, each piece of text becomes an item through std.markup's FromText.",
  simple: <>A screen&apos;s pieces may be nodes, not text. FromText says how a plain piece of text turns into one, so you can still write the words straight in the tag.</>,
  minutes: 3,
  before: ["basics/tags/content-and-holes"],
  body: (
    <>
      <Ex name="tags/from-text" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>Hello, {"{name}"}</C> is one text, so <C>row</C> gets one item: <C>Node.from_text(&quot;Hello, Anna&quot;)</C>.</li>
        <li>Text where the item type doesn&apos;t implement <C>FromText</C> is an error that names the type and the interface.</li>
        <li>A program that only writes tags needn&apos;t name <C>std.markup</C>: a package whose item type takes text implements it.</li>
      </ul>
      <P>
        <Link href="/docs/std/std-markup/">std.markup</Link> lists the interface. It is a module, not a built-in name,
        so adding it needed no new edition.
      </P>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/14-standard-library/39-markup.md" label="spec 14.39 · std.markup" />
        <SrcRef file="docs/decisions/0323-tags.md" label="decision 0323 · tags" />
      </div>
    </>
  ),
};
