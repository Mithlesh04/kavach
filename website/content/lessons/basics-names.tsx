import Link from "next/link";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import type { LessonDoc } from "@/lib/chapter";
import { fileFigure } from "@/lib/spec-tables";
import { Ex, Files, H2, Note, P } from "./parts";
import { Cell, Table } from "./spec-table";

// ---------- Syntax › Reusing names ----------
//
// Spec 1.15 (decision 0288): which names a program may give a meaning of
// its own. The three lists of names are read from the spec; the table is
// the spec's in plain words, its common rows, each shown by a sample.

const SPEC = "docs/spec/01-basics/15-reusing-names.md";
const TESTS = "tests/conformance/01-basics";

/** One of the spec's lists of names: the line that starts with `start` in bold. */
const names = (start: string) => fileFigure(SPEC, new RegExp(`^\\*\\*${start}[^:]*:(?:\\*\\*)? (.+)$`, "m"));

export const reuseNamesDoc: LessonDoc = {
  lead: "panic, String and Fs mean the same in every Kavach program, so you can't declare them again. Nearly every other name is free to use.",
  simple: <>Road signs mean the same in every town, so no town may paint its own meaning on a stop sign. Street names are different: each town picks its own. In Kavach, <C>panic</C> and <C>String</C> are road signs, and nearly every other name is a street name.</>,
  minutes: 6,
  before: ["basics/syntax/names", "basics/syntax/keywords"],
  body: (
    <>
      <P>Some names are built into Kavach and are there in every file. A program can&apos;t define its own function with one:</P>
      <Ex name="syntax/reuse-panic.fails" />
      <P>
        If it could, <C>panic(&quot;negative age&quot;)</C> would only print, and the program would run on. Nothing at
        the call would show it.
      </P>
      <H2>What you may reuse</H2>
      <Table
        wrapFirst
        header={["Kind of name", "May you reuse it?", "Example", "Result"]}
        rows={[
          ["A keyword", "No, nowhere", "`const match = 1`", "An error"],
          ["A word that is a keyword in one place only", "Yes, everywhere else", "`let select = 2`, a field `test`", "`3` and `false` below"],
          ["A built-in function, such as `print`, `panic`, `env`", "Not for a function", "`fn panic(message: String)`", "An error, above"],
          ["", "Yes, for a variable that isn't a function, a field or a method", "`const env = \"test\"`", "`test` below"],
          ["A basic type, such as `String`, `Int`, `Bytes`", "No", "`type String { … }`", "An error"],
          ["A built-in capability, such as `Fs`, `Net`, `Window`", "No", "`type Window { … }`", "An error, below"],
          ["Any other built-in type, such as `Task`, `Range`, `Channel`", "Yes: your type is meant in that file", "`type Task { … }`", "`buy soda` below"],
          ["A word from another language: `switch`, `class`", "Yes", "`fn switch(lamp: Int)`", "`lamp 2 is on` below"],
          ["A name from an outer block, a module you `use`, or a function of yours", "Yes, in an inner block", "`for select in [\"inner\"]`", "`inner` below"],
          ["A name already in the same block or file", "No", "`fn total()` twice", "An error, below"],
          ["A type's name, for a variable", "No", "`let Order = 5`", "An error, below"],
        ]}
      />
      <P>Every name this program gives a meaning of its own is free to use:</P>
      <Ex name="syntax/reuse-names" />
      <P>And these are not:</P>
      <Ex name="syntax/reuse-window.fails" />
      <Ex name="syntax/reuse-twice.fails" />
      <Ex name="syntax/reuse-type.fails" />
      <H2>The lists</H2>
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><strong className="text-ink">Basic types</strong>, never yours: <Cell text={names("The basic types,")} /></li>
        <li><strong className="text-ink">Capabilities</strong>, never yours: <Cell text={names("The capabilities,")} /></li>
        <li><strong className="text-ink">Built-in types you may declare again</strong>: <Cell text={names("The types a file may have its own of")} /></li>
      </ul>
      <H2>When your type and Kavach&apos;s meet</H2>
      <P>
        A file that declares <C>Task</C> means its own by that name. <C>spawn</C> still gives Kavach&apos;s. Where the
        two meet, the error calls Kavach&apos;s one &quot;built-in&quot;:
      </P>
      <Files name="syntax/reuse-task" first={["src/main.kav"]} />
      <P>
        Other files aren&apos;t touched. In a file that needs both, put your own type in a{" "}
        <Link href="/docs/tools/modules/">module</Link> of its own, and write it as <C>todo.Task</C>.
      </P>
      <P>
        <C>Channel</C> and <C>Shared</C> can be yours too, as in a TV guide. Kavach&apos;s are made by their name,{" "}
        <C>{"Channel<String>(capacity: 2)"}</C>, so a file with its own <C>Channel</C> can&apos;t make one of
        Kavach&apos;s. It can use the ends of one that another file made, as <C>show_all</C> does:
      </P>
      <Files name="syntax/reuse-channel" first={["src/main.kav", "src/tv.kav"]} />
      <SrcRef file="docs/decisions/0308-own-shared-and-channel-types.md" label="decision 0308" />
      <H2>When a name hides another</H2>
      <P>
        An inner block may reuse an outer name. If that leads to a mistake, the help line says which of the two is
        meant:
      </P>
      <Files name="syntax/reuse-module" first={["src/main.kav"]} />
      <P>A variable may be called <C>env</C>, but it can&apos;t be called like the function <C>env</C>:</P>
      <Ex name="syntax/reuse-env.fails" />
      <H2>A variable named select</H2>
      <P>
        In a few places a word could be read two ways. There the keyword wins. After <C>if</C>, <C>select {"{"}</C>{" "}
        starts a wait on several channels, not a block:
      </P>
      <Ex name="syntax/reuse-select.fails" />
      <P>Put the variable in brackets. The other such places are in <Link href="/docs/basics/syntax/keywords/#one-word-two-readings">Keywords</Link>:</P>
      <Ex name="syntax/reuse-select" />
      <H2>A module with its own print</H2>
      <P>
        A logging module may want to be used as <C>log.print(…)</C>. Its function gets another name, and{" "}
        <C>pub use … as print</C> offers it to other files as <C>print</C>. Inside every file, a bare <C>print</C>{" "}
        is still Kavach&apos;s:
      </P>
      <Files name="syntax/reuse-print" first={["src/log.kav", "src/main.kav"]} />
      <H2>A built-in name is not a value</H2>
      <P>
        A type is called, or written after a <C>:</C>. A capability goes after <C>uses</C> or <C>can</C>, and a
        built-in function is called. Written where a value goes, each is an error that says what to write:
      </P>
      <Ex name="types/builtin-name-value.fails" />
      <Note>
        A new version of Kavach doesn&apos;t take your names: a new built-in name arrives only with a new{" "}
        <em>edition</em>, which a package chooses in its <C>kavach.toml</C>.
      </Note>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={SPEC} label="spec 1.15 · the full table" />
        <SrcRef file="docs/decisions/0288-names-you-may-reuse.md" label="decision 0288" />
        <SrcRef file="compiler/resolver/src/builtin_names.rs" line={122} symbol="is built into Kavach" label="the check" />
        <SrcRef file={`${TESTS}/a-program-cant-define-a-builtin-function.kav`} label="built-in functions, tested" />
        <SrcRef file={`${TESTS}/a-builtin-type-cant-be-declared-again.kav`} label="basic types, tested" />
        <SrcRef file={`${TESTS}/a-files-own-task-wins-over-the-builtin-one.kav`} label="your own Task, tested" />
        <SrcRef file={`${TESTS}/a-value-may-have-a-builtin-functions-name.kav`} label="a variable named env, tested" />
        <SrcRef file={`${TESTS}/a-variable-cant-have-a-types-name.kav`} label="a type's name, tested" />
      </div>
    </>
  ),
};
