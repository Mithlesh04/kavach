import Link from "next/link";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import type { LessonDoc } from "@/lib/chapter";
import { specBlock } from "@/lib/spec-tables";
import { Ex, Files, H2, Note, P } from "./parts";
import { ModuleTable } from "./spec-table";

// ---------- Syntax ----------

export const syntaxDoc: LessonDoc = {
  lead: "How a Kavach file is written: one statement per line, blocks in braces, no semicolons.",
  simple: <>Syntax is the grammar of a programming language. Just as a sentence needs its words in order and a full stop, code needs its own rules so the computer can read it. This page gives Kavach&apos;s few rules.</>,
  minutes: 4,
  before: ["start/your-first-program"],
  body: (
    <>
      <Ex name="syntax/main" />
      <H2>The rules in short</H2>
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>A file ends in <C>.kav</C>. A program starts at <C>fn main()</C>.</li>
        <li>One statement per line. There are no semicolons.</li>
        <li>Braces <C>{"{ }"}</C> group lines into a block: the body of a function, a loop or an <C>if</C>.</li>
        <li>Text goes in double quotes; a single character in single quotes.</li>
        <li>Indent with four spaces. <C>kavach fmt</C> does it for you.</li>
      </ul>
      <Note>
        Kavach is case-sensitive: <C>total</C> and <C>Total</C> are two different names.
      </Note>
    </>
  ),
};

export const sourceFilesDoc: LessonDoc = {
  lead: "A statement ends at the end of its line, unless the line clearly isn't finished.",
  simple: <>Each line is like one sentence, and the end of the line is its full stop. If a line clearly stops halfway, say with a <C>+</C> or a comma, Kavach reads the next line as more of the same sentence.</>,
  minutes: 3,
  body: (
    <>
      <Ex name="syntax/statements" />
      <P>A statement goes on to the next line when:</P>
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>the line ends with an operator such as <C>+</C>, or with <C>,</C> <C>(</C> <C>[</C> <C>{"{"}</C>;</li>
        <li>the next line starts with <C>.</C> or <C>?.</C>, as in a chain of method calls.</li>
      </ul>
      <P>
        Comments don&apos;t get in the way: one may follow the operator, and comment lines may stand between the lines
        of a chain. A comma after the last item, argument or parameter is fine too, so each can have a line of its own:
      </P>
      <Ex name="syntax/continued-lines" />
      <P>Inside <C>( … )</C> and <C>[ … ]</C>, line breaks never end a statement, so long lists and calls can spread over lines freely.</P>
      <H2>Line ends and indentation</H2>
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>A file is UTF-8 text. A byte order mark at its start, which some Windows editors write, counts as a space.</li>
        <li>A line may end with <C>\n</C> or with <C>\r\n</C>, as Windows editors write it: <C>\r\n</C> is read as <C>\n</C>, so a file means the same either way, and text over lines holds <C>\n</C>.</li>
        <li>
          Indentation may use spaces or tabs. This file is indented with tabs, and runs.{" "}
          <Link href="/docs/tools/formatter/">kavach fmt</Link> indents with 4 spaces a level, so it turns a tab at
          the start of a line into spaces; text over lines is kept as written.
        </li>
      </ul>
      <Ex name="syntax/tabs" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/01-basics/01-source-files.md" label="spec 1.1 · source files" />
        <SrcRef file="tests/conformance/01-basics/a-question-dot-continues-a-line.kav" label="?., tested" />
        <SrcRef file="tests/conformance/01-basics/a-comment-never-ends-a-continued-line.kav" label="comments between, tested" />
        <SrcRef file="tests/conformance/01-basics/a-comma-may-follow-the-last-item.kav" label="the last comma, tested" />
      </div>
    </>
  ),
};

export const mainFunctionDoc: LessonDoc = {
  lead: "A program starts at fn main(). In a single-file script, the lines at the top level are main.",
  simple: <><C>main</C> is the front door of your program: the computer always comes in there and starts with its first line. For a short script you don&apos;t need to write it: the lines of the file become <C>main</C> by themselves.</>,
  minutes: 3,
  body: (
    <>
      <Ex name="syntax/main" />
      <P>
        <C>main</C> calls <C>greet</C> although <C>greet</C> is written below it: functions and types can be used
        anywhere in their file. Local variables are different: they exist only from their line on.
      </P>
      <P>
        <C>main</C> takes no parameters. A program reads its command-line arguments with <C>cli.args()</C>, so{" "}
        <C>fn main(args: [String])</C> is refused with that fix:
      </P>
      <Ex name="syntax/main-args.fails" />
      <H2>Scripts</H2>
      <P>For a quick script, leave <C>main</C> out. The lines at the top level become its body:</P>
      <Ex name="start/script" />
      <P>
        A file is one or the other. In a file with <C>fn main</C>, a line outside every function would never run, so
        it is a compile error. Only <Link href="/docs/basics/variables/module-constants/">module constants</Link>{" "}
        (<C>const</C>), functions and types go there:
      </P>
      <Ex name="syntax/top-print.fails" />
      <P>
        A script has no <C>main</C> to write <C>! Error</C> on, yet it may still use <C>try</C> at the top level. A{" "}
        <C>try</C> that fails ends the script as <Link href="/docs/errors/the-error-catch-all/">main ! Error</Link>{" "}
        would: it prints <C>error:</C> and the error, and the exit code is 1. The lines after it never run:
      </P>
      <Files name="syntax/top-try" first={["src/main.kav"]} />
      <SrcRef file="docs/spec/01-basics/03-entry-point.md" label="spec 1.3 · the entry point" />
    </>
  ),
};

export const blocksDoc: LessonDoc = {
  lead: "A block { … } has a value: the value of its last line.",
  simple: <>A block is a group of lines kept together in braces, like a small calculation on scrap paper. Only the final answer, its last line, comes out; the notes used along the way are thrown away.</>,
  minutes: 3,
  body: (
    <>
      <Ex name="values/sub-block" />
      <P>
        <C>total</C> gets the value of the block&apos;s last line, <C>base + tax</C>, and <C>base</C> and{" "}
        <C>tax</C> are gone after it. An <C>if</C> is a value the same way, so it can pick between two values in
        one line.
      </P>
    </>
  ),
};

export const namesDoc: LessonDoc = {
  lead: "Names are made of letters, digits and _, in snake_case for values and PascalCase for types.",
  simple: <>Names are the labels you put on things in your program, like labels on jars in a kitchen. Kavach asks you to write them in one agreed style, and <C>kavach fix</C> can fix the style for you.</>,
  minutes: 3,
  body: (
    <>
      <Ex name="syntax/names" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>snake_case</C> for variables, functions and modules: <C>total_price</C>.</li>
        <li><C>PascalCase</C> for types and their variants: <C>OrderStatus</C>, <C>Paid</C>.</li>
        <li>Letters from any script work: <C>名前</C> is a fine name. A name can&apos;t start with a digit.</li>
      </ul>
      <P>The compiler enforces the style, and says exactly what to write:</P>
      <Ex name="syntax/names-style.fails" />
      <Note>
        The error carries its fix: <Link href="/docs/tools/the-kavach-command/fix/">kavach fix</Link>, or the
        editor&apos;s quick fix, renames the name and every use of it. <C>kavach fmt</C> sets only the layout, and
        never renames.
      </Note>
      <P>
        Some names are Kavach&apos;s own, and some can be used again: see{" "}
        <Link href="/docs/basics/syntax/reusing-names/">Reusing names</Link>.
      </P>
    </>
  ),
};

/** The reserved words, read from the block in spec 1.6. */
const keywords = specBlock("01-basics/06-keywords.md", "1.6").split(/\s+/).filter(Boolean);

export const keywordsDoc: LessonDoc = {
  lead: "Keywords are the words the language itself uses. They can't be used as names.",
  simple: <>Some words have a fixed meaning in Kavach, such as <C>if</C>, <C>for</C> and <C>fn</C>. The language needs them for its own work, so they are reserved, like seats kept for someone: you can&apos;t take them for your own names.</>,
  minutes: 2,
  body: (
    <>
      <div className="flex flex-wrap gap-2">
        {keywords.map((k) => (
          <C key={k}>{k}</C>
        ))}
      </div>
      <P>
        <C>var</C> declares nothing: it is reserved only so that writing it gives a clear message pointing to{" "}
        <Link href="/docs/basics/variables/let/">let</Link>. A few more words, such as <C>result</C> in a contract,
        are keywords only in one place and ordinary names everywhere else:
      </P>
      <ModuleTable file="01-basics/06-keywords.md" number="1.6" first="Word" />
      <P>
        A keyword used as a name is one error, which names the keyword and asks for another name. The compiler
        reads on past it, so the rest of the file is still checked:
      </P>
      <Ex name="syntax/keyword-name.fails" />
      <P>A keyword can&apos;t name a field either: the field could never be read, since <C>r.agent</C> can&apos;t be written. Choose another name. When JSON needs the word, give the field a <Link href="/docs/standard-library/json/json-names/">JSON name</Link>, as the message shows:</P>
      <Ex name="syntax/keyword-field.fails" />
      <H2>One word, two readings</H2>
      <P>
        In a few spots, a word that is a keyword in one place could also be a name. There the keyword wins, and an error
        names both readings (<Link href="/docs/basics/syntax/reusing-names/#a-variable-named-select">an example</Link>):
      </P>
      <ModuleTable file="01-basics/06-keywords.md" number="1.6" first="Written" />
      <H2>test: a keyword in one place</H2>
      <P>
        <C>test</C> is a keyword only at the start of a top-level line, before a name in quotes: a{" "}
        <Link href="/docs/errors/testing/test-blocks/">test block</Link>. Everywhere else it is an ordinary name, so a function, a
        constant or a field may be called <C>test</C>, in the same file as a test block:
      </P>
      <Files name="syntax/test-name" first={["src/main.kav"]} />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/01-basics/06-keywords.md" line={1} symbol="Keywords" label="spec 1.6 · the full list" />
        <SrcRef file="tests/conformance/02-types/a-keyword-cant-name-a-field.kav" label="a keyword as a field, tested" />
      </div>
    </>
  ),
};
