import Link from "next/link";
import { Explainer } from "@/components/explain/explainer";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import type { LessonDoc } from "@/lib/chapter";
import { Ex, H2, Note, P } from "./parts";
import { Table } from "./spec-table";

// ---------- Output ----------

export const outputDoc: LessonDoc = {
  lead: "print(value) writes a value to the screen, followed by a new line. print(a, b) writes several, a space between them.",
  simple: <>Printing means showing something on the screen: it is how a program talks back to you. Without it, a program could work out an answer, but you would never see it.</>,
  minutes: 3,
  before: ["start/your-first-program"],
  body: (
    <>
      <P>
        <C>print</C> takes a value of any kind: text, a number, a list. Each call writes one line.
      </P>
      <Ex name="output/print" />
      <P>
        Give it several values, and it writes them on one line with a space between, as Python&apos;s{" "}
        <C>print</C> does. Text is written as it is; <C>print()</C> with nothing writes an empty line:
      </P>
      <Ex name="output/several" />
      <Note>
        Text goes between double quotes: <C>&quot;Hello&quot;</C>. To put a value inside text, write the text in
        backticks and the value in braces: <C>{"`Total: {total}`"}</C>. The Strings page covers this in full.
      </Note>
    </>
  ),
  tryIt: {
    task: <>Print three lines: your name, your age as a number, and a list of two favourite foods.</>,
    answer: (
      <P>
        Three calls, one per line: <C>print(&quot;Anna&quot;)</C>, <C>print(31)</C>,{" "}
        <C>print([&quot;taco&quot;, &quot;mango&quot;])</C>.
      </P>
    ),
  },
};

export const printDoc: LessonDoc = {
  lead: "Each print call writes one line to standard output. sep: and end: change what goes between its values and after them.",
  simple: <>Each <C>print</C> is like writing one line in a notebook: every call starts a fresh line. Writing to the screen is something code must be allowed to do, and in Kavach every function is allowed it unless the project says otherwise.</>,
  minutes: 2,
  body: (
    <>
      <Ex name="output/print" />
      <P>
        Printing uses the <C>Console</C> capability. It is a{" "}
        <Link href="/docs/agents/capabilities/default-capabilities/">default capability</Link>: every function may
        print without writing <C>uses</C>, unless the project&apos;s <C>kavach.toml</C> takes it away. An agent is
        the one exception: it may print only when its <C>can</C> lists <C>Console</C>.
      </P>
      <H2>Between and after the values</H2>
      <P>
        Two named arguments change the layout. <C>sep:</C> is the text between the values, a space by default.{" "}
        <C>end:</C> is the text after the last one, a line end by default. Both are <C>String</C>s, written by name
        after the values:
      </P>
      <Ex name="output/sep-end" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>With <C>end: &quot;&quot;</C>, the next <C>print</C> goes on the same line. On a terminal, the text shows at once, even without a line end.</li>
        <li>A line end written out is a template, <C>{"end: `\\n`"}</C>, as text in quotes takes no escapes.</li>
        <li><C>debug</C> takes values, <C>sep:</C> and <C>end:</C> the same way.</li>
      </ul>
      <P>A quoted <C>&quot;\n&quot;</C> is a backslash and an <C>n</C>, and the compiler warns:</P>
      <Ex name="output/end-quoted.warns" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/01-basics/10-printing.md" label="spec 1.10 · printing" />
        <SrcRef file="tests/conformance/01-basics/print-joins-values-with-spaces.kav" label="several values, tested" />
        <SrcRef file="tests/conformance/01-basics/print-takes-sep-and-end.kav" label="sep and end, tested" />
        <SrcRef file="tests/conformance/01-basics/print-with-no-values-writes-an-empty-line.kav" label="print(), tested" />
        <SrcRef file="tests/conformance/01-basics/print-writes-text-among-values-as-it-is.kav" label="text as it is, tested" />
      </div>
      <P>A line is written only after all its values are worked out. So a value that panics leaves nothing of its line, here not even <C>rest:</C>:</P>
      <Ex name="output/panic-in-line.panics" />
      <SrcRef file="tests/conformance/01-basics/print-works-out-every-value-before-writing.kav" label="nothing of the line, tested" />
      <H2>What the machine does</H2>
      <P>
        A program can&apos;t draw on the screen itself. It hands its text to the operating system, which passes it
        to the terminal. <C>print</C> first builds the whole line in memory, then hands it over in one go:
      </P>
      <Explainer id="print" />
      <P>
        In detail: the interpreter (<C>kavach run</C>), and native code with tasks on several cores, build each line
        in a buffer of their own before writing it. Native code on one core writes each piece as it comes, into the
        standard output&apos;s own buffer, which holds the bytes until the newline. With one core, no other task&apos;s
        output can land in the middle, so the result is the same. When a value of the line has to wait, for a
        task for example, or calls a function that prints lines of its own, the compiler works out every value
        first. So a line never stops half way, and <C>print(`got {"{note(1)}"}`)</C> prints <C>note</C>&apos;s
        lines before <C>got</C>, as in the interpreter.
      </P>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="compiler/interp/src/tasks.rs" line={424} symbol="flush" />
        <SrcRef file="runtime/native/src/rt.rs" line={254} symbol="kv_print_end" />
        <SrcRef file="compiler/passes/src/whole_lines.rs" line={83} symbol="print_whole_lines" />
      </div>
    </>
  ),
};

export const valuesPrintDoc: LessonDoc = {
  lead: "print shows a value the way you would write it in code: a Float keeps its point, and text in a list keeps its quotes.",
  simple: <>Printed values never leave you guessing: a number with a fraction always shows its point, as in <C>7.0</C>, and text inside a list keeps its quotes. What you see is what you would type in code.</>,
  minutes: 3,
  body: (
    <>
      <Ex name="output/values" />
      <P>
        A <C>Float</C> always shows a point (<C>7.0</C>, never <C>7</C>), so you can tell it from a whole number. A{" "}
        <C>Decimal</C> keeps its digits (<C>499.00</C>). Text inside a list is quoted, so{" "}
        <C>[&quot;a, b&quot;]</C> can&apos;t be mistaken for two items. A record shows its type and fields.
      </P>
      <P>
        Quoted text shows as written, accents and every script too. Only what you couldn&apos;t see or tell apart
        is escaped: a quote, a backslash, a tab, a line break, and invisible characters such as a zero-width space:
      </P>
      <Ex name="output/as-written" />
      <P>
        Text shows as it is, so two texts can look alike. <C>&quot;é&quot;</C> written as one character and{" "}
        <C>`e\u{"{301}"}`</C>, an <C>e</C> followed by an accent of its own, both print <C>é</C>, but they aren&apos;t
        equal. Compare them with <C>==</C>, or count them with <C>.chars().len()</C>.
      </P>
      <SrcRef file="tests/conformance/01-basics/text-in-collections-shows-as-written.kav" label="as written, tested" />
      <H2>Every kind of value</H2>
      <P>A few more kinds, each printed by the sample below:</P>
      <Ex name="output/more-values" />
      <Table
        header={["Value", "Printed as", "Example", "Prints"]}
        rows={[
          ["Big `Float`", "An exponent from 10^16 up", "`1e16`", "`1e16`"],
          ["Tiny `Float`", "An exponent below 10^-5, but not for 0", "`0.0000015`", "`1.5e-6`"],
          ["Other `Float`", "A point", "`1234567.0`, `0.00001`", "`1234567.0`, `0.00001`"],
          ["Infinity, not-a-number", "Three words", "`1.0 / zero`, `-1.0 / zero`, `zero / zero`", "`inf`, `-inf`, `NaN`"],
          ["Negative zero", "With its sign", "`-zero`", "`-0.0`"],
          ["`Char`", "As it is alone; in a collection or record quoted, with a `String`'s escapes, and `\\'` for its own quote", "`'k'`, `['k', 'é', '\\t', '\\'']`", "`k`, `['k', 'é', '\\t', '\\'']`"],
          ["`Bytes`", "Its bytes in hexadecimal", "`Bytes([104, 105])`, `Bytes([])`", "`Bytes(6869)`, `Bytes()`"],
          ["`Json`", "Compact JSON, with no quotes of its own, in a list too", "`doc`, `[doc]`", "`{\"id\":7}`, `[{\"id\":7}]`"],
          ["Empty dict", "A colon in braces, as it is written", "`{:}`", "`{:}`"],
          ["Set", "The way one is made", "`Set.of(1, 2)`", "`Set.of(1, 2)`"],
          ["Range", "Its start and the end it leaves out; `..=` when that end doesn't fit the type", "`0..=4`, `250..=top` (`UInt8`)", "`0..5`, `250..=255`"],
          ["Record with no fields", "Its name alone", "`Ready()`", "`Ready`"],
          ["`Shared`, `Weak`, `Task`, `Sender`, `Receiver`", "The type's name in angle brackets, never what it holds", "`Shared(5)`", "`<Shared>`"],
          ["Function or lambda", "A placeholder: its code can't be shown", "`double`", "`<function>`"],
        ]}
      />
      <SrcRef file="docs/spec/01-basics/11-how-values-are-printed.md" label="spec 1.11 · how values are printed" />
      <H2>Your own form</H2>
      <P>
        A type chooses how it shows by implementing <C>Display</C>, an interface every file has without{" "}
        <C>use</C>: one method, <C>fn display(self) -&gt; String</C>. That form is used everywhere the value is shown:{" "}
        <C>print</C>, <C>{"{…}"}</C> in text, <C>String(v)</C>, and inside lists, dicts and other records:
      </P>
      <Ex name="output/display" />
      <P>
        Its text goes in as it is, without quotes, in a list too. A <C>display</C> that gives a comma, as{" "}
        <C>18.0°C, dry</C>, makes a list of one look like a list of two. Keep commas and brackets out of it, or quote
        the text yourself. Text alone isn&apos;t quoted either: <C>print(&quot;k&quot;)</C> and{" "}
        <C>print(&apos;k&apos;)</C> both print <C>k</C>. Inside a list they differ: <C>[&quot;k&quot;]</C> and{" "}
        <C>[&apos;k&apos;]</C>.
      </P>
      <SrcRef file="tests/conformance/01-basics/a-type-shows-as-its-display-gives.kav" label="Display everywhere, tested" />
    </>
  ),
};

export const debugDoc: LessonDoc = {
  lead: "debug(value) prints a value with its file and line while you develop, and disappears from release builds.",
  simple: <><C>debug</C> is like a sticky note you put on your work while you fix it: it shows a value and says where it came from. When you build the finished program, the sticky notes are taken off for you.</>,
  minutes: 3,
  body: (
    <>
      <Ex name="output/debug" />
      <P>
        Only <C>done</C> shows above, because <C>debug</C> writes to standard error, not standard output. In a
        terminal you see both. The <C>debug</C> line starts with the file&apos;s name, a colon, the line and a colon,
        so here it is <C>debug.kav:3: 120</C>, and you know which <C>debug</C> printed it.
      </P>
      <SrcRef file="docs/spec/01-basics/10-printing.md" line={13} label="spec 1.10 · debug" />
      <H2>Why not just print?</H2>
      <P>
        <C>debug</C> needs no capability, so you can drop it into any function. And <C>kavach build</C> leaves it
        out completely, argument and all: a forgotten <C>debug</C> never reaches your users.
      </P>
      <P>
        Since the argument goes too, a call inside it doesn&apos;t run in a built program. A call that does something
        there, such as print or save, is a warning:
      </P>
      <Ex name="output/debug-call.warns" />
      <P>Call it first, and give <C>debug</C> only the result: <C>const r = save(7)</C>, then <C>debug(r)</C>.</P>
    </>
  ),
};

// ---------- Comments ----------

export const commentsDoc: LessonDoc = {
  lead: "Comments are notes for people: the compiler skips them.",
  simple: <>A comment is like a note in the margin of a book: it is for readers, and the computer ignores it. Use it to explain why the code is written the way it is.</>,
  minutes: 3,
  body: (
    <>
      <H2>Three kinds</H2>
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>{"// …"}</C> runs to the end of the line.</li>
        <li><C>{"/* … */"}</C> can run over several lines, or sit inside a line.</li>
        <li><C>{"/// …"}</C> is a doc comment: it describes the declaration below it, and editors show it on hover.</li>
      </ul>
      <Ex name="values/sub-comments" />
      <H2>Coming from Python</H2>
      <P><C>#</C> starts no comment. The error shows the line as Kavach writes it:</P>
      <Ex name="values/comment-hash.fails" />
      <P>
        And <C>{"//"}</C> doesn&apos;t divide: what follows it is a comment. When the comment is only a number or the
        name of a value, a warning shows the division to write:
      </P>
      <Ex name="values/comment-divides.warns" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/01-basics/02-comments.md" label="spec 1.2 · comments" />
        <SrcRef file="compiler/resolver/src/floor_division.rs" line={34} symbol="starts a comment" label="the warning" />
        <SrcRef file="tests/conformance/01-basics/a-comment-does-not-start-with-a-hash.kav" label="#, tested" />
      </div>
      <Note>
        A comment says <em>why</em> the code is as it is. What the code does, the code itself should say.
      </Note>
    </>
  ),
  tryIt: {
    task: <>Put a whole <C>print</C> line aside without deleting it, so it doesn&apos;t run.</>,
    answer: <P>Wrap it in <C>{"/* … */"}</C>, or start the line with <C>{"//"}</C>.</P>,
  },
};
