import Link from "next/link";
import { CodeBlock } from "@/components/code-block";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import { Terminal } from "@/components/terminal";
import type { LessonDoc } from "@/lib/chapter";
import { loadProject } from "@/lib/samples";
import { fileTables } from "@/lib/spec-tables";
import { H2, Note, P } from "./parts";
import { Table } from "./spec-table";

// The commands of Kavach 1.3 that read, change and run a part of a
// program by its place (spec 13.13, 13.14, 13.15).

const PLACES = "docs/spec/13-ai-tooling/13-places.md";
const SHORT = "docs/spec/13-ai-tooling/14-run-a-part.md";
const SEVERAL = "docs/spec/13-ai-tooling/15-several-commands.md";
const ul = "m-0 flex list-disc flex-col gap-1.5 pl-5";

const code = ["src/orders.kav", "src/main.kav"];
const places = loadProject("tools/places", [...code, "README.md"]);
const edited = loadProject("tools/edit-place", [...code, "new-count.txt", "limit.txt"]);
const short = loadProject("tools/short", code);
const several = loadProject("tools/do", [...code, "change.txt"]);

/** A story's commands `from` up to `to`, each with what it printed. */
function steps(output: string | undefined, from: number, to?: number): string {
  const all = (output ?? "").split(/^(?=\$ kavach )/m).filter(Boolean);
  return all.slice(from, to).join("").trimEnd();
}

function table(file: string, first: string) {
  const t = fileTables(file).find((x) => x.header[0] === first);
  if (!t) throw new Error(`${file}: no table whose first column is ${first}`);
  // "as in 13.5" means nothing to a reader of the site: the page links its own way.
  const rows = t.rows.map((r) => r.map((c) => c.replace(/,? (named )?as (in )?\d+\.\d+( says)?/g, "")));
  return <Table header={t.header} rows={rows} />;
}

function Program({ p }: { p: ReturnType<typeof loadProject> }) {
  return <CodeBlock code={p.files[0].code} file={p.files[0].path} also={p.files.slice(1)} />;
}

// ---------- Places ----------

export const placesDoc: LessonDoc = {
  lead: "A place names one part of a program, such as a function, its body, its require clauses or lines 40 to 80, the same way in every command. kavach read prints places and kavach count measures them.",
  simple: <>A place is like an address inside your code: not just the street (the file), but the house and the room. An assistant asks for the one room it needs, and reads nothing else.</>,
  minutes: 4,
  before: ["tools/tools-for-ai/outline"],
  body: (
    <>
      <P>The program the commands below read:</P>
      <Program p={places} />
      {table(PLACES, "Place")}
      <H2>kavach read</H2>
      <P>
        <C>kavach read</C> (<C>kv r</C>) prints each place it is given, under a line with its module, its lines and
        a <b>mark</b>, four digits made from the lines&apos; text:
      </P>
      <Terminal session={steps(places.output, 0, 3)} />
      <ul className={ul}>
        <li>A name may be as short as it is clear: <C>total_paid</C> is enough while no other module has one.</li>
        <li>A name that fits several places is an error that lists them. So is a line past the file&apos;s end, which says how many lines there are.</li>
        <li>The mark is what <Link href="/docs/tools/tools-for-ai/change-by-place/">a change by lines</Link> gives back, so the change knows the lines are still the ones that were read.</li>
        <li>Code with errors is still read, from its syntax alone; a last line says so.</li>
      </ul>
      <Terminal session={steps(places.output, 7)} />
      <H2>Markdown and TOML</H2>
      <P>
        The headings of a Markdown file and the tables of a TOML file are places too. A part of a title, in any
        case, is enough:
      </P>
      <Terminal session={steps(places.output, 3, 5)} />
      <P>
        Such files are read and counted, but not edited: an assistant&apos;s own tools do that. Of a <C>.env</C>{" "}
        file only the names are shown, <C>API_KEY=…</C>, as its values may be secret.
      </P>
      <H2>kavach count</H2>
      <P>
        <C>kavach count</C> (<C>kv n</C>) prints lines of code, of comments and blank lines, one row for each file.
        A line with code and a comment counts as code. <C>--kinds</C> counts what is declared instead, a summary of
        a file or a folder for a few tokens:
      </P>
      <Terminal session={steps(places.output, 5, 7)} />
      <SrcRef file={PLACES} line={1} label="spec 13.13 · places" />
    </>
  ),
};

// ---------- Change by place ----------

export const editPlaceDoc: LessonDoc = {
  lead: "kavach edit replaces, adds or deletes code at a place; kavach move moves a file, a folder or a declaration; kavach delete removes one. Each keeps the program working or changes nothing.",
  simple: <>Changing code by hand means finding the spot, then fixing everything that pointed to it. These commands are like a removal company that also sends your new address to everyone who writes to you.</>,
  minutes: 5,
  before: ["tools/tools-for-ai/places", "tools/the-kavach-command/edit-and-rename"],
  body: (
    <>
      <P>
        The program is the one on <Link href="/docs/tools/tools-for-ai/places/">Places</Link>. The new code comes
        on standard input, here from the two text files:
      </P>
      <Program p={edited} />
      <H2>kavach edit</H2>
      <P>
        <C>kavach edit replace|before|after|delete &lt;place&gt;</C> (<C>kv e</C>) changes a place. A place by lines
        needs the mark that <C>read</C> gave. When the lines have changed since, nothing is written, and the answer
        shows them as they are now:
      </P>
      <Terminal session={steps(edited.output, 0, 5)} />
      <ul className={ul}>
        <li>The answer is one line, with the new place and mark: <C>saved orders:15-17#d15d</C>.</li>
        <li>A clause is added by its kind: <C>after total_paid/require</C> put the new <C>require</C> after the one there. When there is none yet, it goes where its kind is written.</li>
        <li><C>before</C> and <C>after</C> a file put code at its start and end; of a <C>/body</C>, first and last inside its braces.</li>
        <li><C>replace</C> of a file that isn&apos;t there makes it. <C>replace</C> of a declaration keeps its doc comment, unless the new code has one.</li>
        <li>A change that adds an error to the program isn&apos;t saved.</li>
        <li><C>kavach edit -</C> makes several changes in one call, each after a line <C>&gt;&gt;&gt; replace orders.total_paid</C>, ending with <C>&gt;&gt;&gt; end</C>. All are saved, or none: see <Link href="/docs/tools/tools-for-ai/several-commands/">Several commands</Link>.</li>
      </ul>
      <H2>kavach move</H2>
      <P>
        <C>kavach move &lt;from&gt; &lt;to&gt;</C> (<C>kv mv</C>) moves or renames a module, a folder, or moves a
        declaration into another module. Every <C>use</C> follows, and the program still runs:
      </P>
      <Terminal session={steps(edited.output, 5, 8)} />
      <ul className={ul}>
        <li>A declaration goes with its doc comment and the <C>use</C> lines its code needs. A module that isn&apos;t there is made.</li>
        <li>Also moved: the module&apos;s tests and found cases, the path of an <C>embed</C>, and the files <C>kavach.toml</C> names.</li>
        <li>It is refused, and nothing changes, when a name would mean something else afterwards, when something is there already, or when the program has errors.</li>
      </ul>
      <H2>kavach delete</H2>
      <P>
        <C>kavach delete</C> (<C>kv rm</C>) removes a file, a folder or a declaration. While something outside it
        uses it, it is refused, with the uses:
      </P>
      <Terminal session={steps(edited.output, 8)} />
      <Note>
        Every command that writes changes only files in the project&apos;s folder, never a dependency&apos;s. Several
        files are saved together or not at all, even when the command is killed: what they held is kept in{" "}
        <C>.kavach/undo.json</C> first, and the next command puts it back. <C>--dry-run</C> shows a change and saves
        nothing.
      </Note>
      <SrcRef file={PLACES} line={64} symbol="kavach edit replace|before|after|delete" label="spec 13.13 · edit, move, delete" />
    </>
  ),
};

// ---------- Short answers ----------

export const shortDoc: LessonDoc = {
  lead: "kavach eval works out one expression in a project, kavach test runs one part's tests, and --short gives a short answer while kavach output keeps the whole one.",
  simple: <>After changing one function, you want to know whether that function works, not to read the whole program&apos;s output again. These commands answer the small question, and keep the long answer in a drawer in case it is needed.</>,
  minutes: 4,
  before: ["tools/tools-for-ai/places"],
  body: (
    <>
      <Program p={short} />
      <H2>One expression, one part</H2>
      <P>
        In a project, <C>kavach eval</C> sees the project&apos;s modules without a <C>use</C>.{" "}
        <C>--in orders</C> works it out as if it were written in that module, so its private names are there too:
      </P>
      <Terminal session={steps(short.output, 0, 2)} />
      <P><C>kavach test</C> takes a place and runs only that part&apos;s tests:</P>
      {table(SHORT, "Place")}
      <H2>--short</H2>
      <P>
        <C>--short</C> gives a short answer from <C>run</C>, <C>test</C>, <C>check</C> and <C>eval</C>. A test
        prints what failed and the line with the numbers. The test above finds that <C>total_paid</C> breaks its
        own <C>ensure</C> for a negative amount:
      </P>
      <Terminal session={steps(short.output, 2, 3)} />
      <P>
        Of a run that prints more than 40 lines, the first 10 and the last 20 are shown, and the line between
        says how to read the rest:
      </P>
      <Terminal session={steps(short.output, 3, 4)} />
      <ul className={ul}>
        <li>Errors are one line each, at most 20. Only <C>check</C> lists warnings; without an error its last line is <C>ok</C>.</li>
        <li>The exit code is the last line when it isn&apos;t 0: <C>exit code 1</C>.</li>
        <li>A program that goes on is stopped after 30 seconds, or after <C>--limit &lt;seconds&gt;</C>, with exit code 124. Its standard input is empty.</li>
      </ul>
      <Terminal session={steps(short.output, 6)} />
      <H2>kavach output</H2>
      <P>
        <C>kavach output</C> reads the whole output of the last <C>--short</C> command again, without running
        anything. It is kept in <C>.kavach/output.txt</C>, and the next <C>--short</C> command replaces it:
      </P>
      {table(SHORT, "Command")}
      <Terminal session={steps(short.output, 4, 6)} />
      <H2>Short forms</H2>
      <P>
        <C>kv x</C>, <C>t</C>, <C>c</C> and <C>v</C> are <C>run</C>, <C>test</C>, <C>check</C> and <C>eval</C>{" "}
        with <C>--short</C>, and <C>kv p</C> is <C>output</C>. <C>kv</C> is a short name for <C>kavach</C>: every short form is in{" "}
        <Link href="/docs/tools/tools-for-ai/#short-forms">this table</Link>.
      </P>
      <SrcRef file={SHORT} line={1} label="spec 13.14 · run a part and read what it gives" />
    </>
  ),
};

// ---------- Several commands ----------

export const doDoc: LessonDoc = {
  lead: "kavach do runs several commands in one call: | passes what one found to the next, && goes on only when the last worked, ; always goes on.",
  simple: <>Asking one question at a time costs a trip each time. <C>kavach do</C> is a shopping list: hand it over once, and get everything back together.</>,
  minutes: 3,
  before: ["tools/tools-for-ai/places", "tools/tools-for-ai/short-answers"],
  body: (
    <>
      <Program p={several} />
      {table(SEVERAL, "Between two commands")}
      <P>
        <C>f</C> is <C>query find</C> and <C>u</C> is <C>query callers</C>. After a <C>|</C>, <C>read</C> gets
        every place found, so one call finds and reads:
      </P>
      <Terminal session={steps(several.output, 0, 2)} />
      <P>
        With <C>&amp;&amp;</C>, a change is checked and tested in the same call. The first <C>edit</C> reads the
        new code from standard input:
      </P>
      <Terminal session={steps(several.output, 2)} />
      <ul className={ul}>
        <li>After a <C>|</C> come only commands that change nothing: <C>read</C>, <C>count</C>, <C>outline</C>, <C>callers</C>, <C>context</C> and <C>query</C>. A command that takes one name runs for each, at most 20.</li>
        <li>When nothing was found, the answer says so, and the commands after the <C>|</C> don&apos;t run.</li>
        <li>The signs stand alone, with a space on both sides: <C>f ^(get|set)_</C> is one command with a pattern.</li>
        <li>An <C>eval</C> without quotes takes the rest of the line, as <C>|&gt;</C> and <C>&amp;&amp;</C> may be part of it: put it last.</li>
        <li>The exit code is that of the last command that ran.</li>
      </ul>
      <P>
        <Link href="/docs/tools/tools-for-ai/mcp/">kavach mcp</Link> takes such a line as its one tool&apos;s{" "}
        <C>cmd</C>, so an assistant does all of this in one call.
      </P>
      <SrcRef file={SEVERAL} line={1} label="spec 13.15 · kavach do" />
    </>
  ),
};
