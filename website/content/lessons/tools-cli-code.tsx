import Link from "next/link";
import { CodeBlock } from "@/components/code-block";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import { Terminal } from "@/components/terminal";
import type { LessonDoc } from "@/lib/chapter";
import { loadProject } from "@/lib/samples";
import { specBlockWith } from "@/lib/spec-tables";
import { Files, H2, Note, P } from "./parts";

// The commands that read and change code as a whole: audit, fix of a
// crash, rename and edit, api check (spec 11.10, 13.5, 12.5).

const audit = loadProject("tools/audit", ["src/main.kav"]);
const renamed = loadProject("tools/rename", ["src/main.kav"]);
const ul = "m-0 flex list-disc flex-col gap-1.5 pl-5";

// ---------- kavach audit ----------

export const auditDoc: LessonDoc = {
  lead: "kavach audit --panics lists every place that can crash, and whether tests show it can. kavach fix file:line shows how to fix one, and --option writes the fix in.",
  simple: <>Some lines can crash a program: a division by a length that may be 0, a list read at a place that may be empty. <C>kavach audit</C> walks the program like an inspector with a checklist: it marks each such line as crashing, safe, or not checked yet.</>,
  minutes: 4,
  before: ["tools/the-kavach-command/test"],
  body: (
    <>
      <CodeBlock code={audit.files[0].code} file="src/main.kav" />
      <Terminal session={audit.output ?? ""} />
      <ul className={ul}>
        <li><b>✗</b>: a generated call crashed there, and the line shows the smallest input that does it. <C>average([])</C> divides by 0, and two very negative numbers overflow the sum.</li>
        <li><b>✓</b>: calls reached it and none crashed. When a <C>require</C> explains why, it is shown. It is evidence, not a proof.</li>
        <li><b>?</b>: no generated call reached it. Code only <C>main</C> runs is here: an <C>example</C> or a smaller function brings it in reach.</li>
        <li>The exit code is 1 when a line has ✗, so a team can ask for none before a release. <C>--format json</C> gives one line per place.</li>
      </ul>
      <H2>Fixing a crash</H2>
      <P>
        <C>kavach fix file:line</C> shows the ways to fix the crash on that line, and changes nothing. With{" "}
        <C>--option N</C> it writes that fix into the file, as above: option 2 added a <C>require</C>, and the
        program still runs.
      </P>
      <ul className={ul}>
        <li>Kavach writes the options with one clear form: a <C>require</C>, an <C>if</C> that returns a default, <C>xs.get(i) ?? 0</C> for <C>xs[i]</C>. Which error to return is your choice, so that option is yours to write.</li>
        <li>The changed program is compiled first. Nothing is saved when the fix would add an error.</li>
        <li>Two crashes on one line are told apart by the column: <C>kavach fix stats.kav:14:5 --option 2</C>.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/11-testing/10-crashes.md" line={51} symbol="kavach audit --panics" label="spec 11.10 · audit" />
        <SrcRef file="docs/spec/11-testing/10-crashes.md" line={23} label="spec 11.10 · fix a crash" />
      </div>
    </>
  ),
};

// ---------- kavach edit and rename ----------

export const editDoc: LessonDoc = {
  lead: "kavach rename changes a name and every use of it; kavach edit replaces or adds one declaration by its name. Both check the program before they save.",
  simple: <>Renaming with find-and-replace also changes words that only look the same. <C>kavach rename</C> asks the compiler where each use really is, so it changes the right ones, and nothing else.</>,
  minutes: 3,
  body: (
    <>
      <CodeBlock code={renamed.files[0].code} file="src/main.kav, before" />
      <Terminal session={renamed.output ?? ""} />
      <ul className={ul}>
        <li><C>kavach rename Order.amount total</C> renamed the field in the type, the lambda and both records. The variable <C>amount</C> is another thing, so it kept its name.</li>
        <li><C>kavach edit add-field Order note:String</C> was refused: two records would miss the new field. A change that breaks the build is never saved, and the errors come back.</li>
        <li>A part is named after what holds it: <C>Order.amount</C>, a variant <C>Shape.Circle</C>, a parameter <C>total_paid.orders</C>. A name that could be several things is listed, and nothing changes.</li>
      </ul>
      <P>
        <C>kavach edit replace name</C> reads the new code of one declaration from standard input. An AI assistant
        sends one function instead of rewriting a whole file:
      </P>
      <Terminal commands session={"kavach edit replace orders.total_paid < new_fn.kav\nkavach edit add-field Order \"discount: Decimal = 0\""} />
      <Note>
        A rename can&apos;t see comments, text or other programs. A renamed field is another key in JSON and in saved
        files, so in a program that uses <C>std.json</C> the command says so.
      </Note>
      <P>
        The editor&apos;s rename works the same way, and <C>kavach mcp</C> offers the same edits through its one tool, <C>kavach</C>:{" "}
        see <Link href="/docs/tools/tools-for-ai/mcp/">kavach mcp</Link>.
      </P>
      <SrcRef file="docs/spec/13-ai-tooling/05-edit-by-name.md" line={1} label="spec 13.5 · kavach edit and rename" />
    </>
  ),
};

// ---------- kavach api check ----------

export const apiCheckDoc: LessonDoc = {
  lead: "kavach api check compares what a library offers with its last release, and lists every change that would break its users.",
  simple: <>A library is like a power socket: if its shape changes, every plug stops fitting. <C>kavach api check</C> compares the socket with the one you shipped last, and says which changes would break the plugs.</>,
  minutes: 3,
  body: (
    <>
      <Terminal session={specBlockWith("12-maintainability.md", "12.5", "$ kavach api check")} />
      <ul className={ul}>
        <li>It compares the library&apos;s <C>pub(out)</C> declarations with the newest git tag behind the current commit. <C>--against ref</C> names another tag, branch or commit.</li>
        <li>A removed or renamed parameter, a changed type, a new variant of a union, a new method in an interface, and a new name in an agent&apos;s <C>can</C> are breaking.</li>
        <li>A breaking change needs a new major version in <C>[package] version</C>. Without one, the exit code is 1.</li>
        <li>Capabilities and contracts are in signatures, so it sees breaking changes other languages miss.</li>
        <li>It reads signatures, not what they mean: a <C>require</C> written another way counts as new. It needs git and a <C>src/lib.kav</C>, and changes nothing.</li>
      </ul>
      <SrcRef file="docs/spec/12-maintainability.md" line={153} label="spec 12.5 · stable public APIs" />
    </>
  ),
};

// ---------- Architecture rules ----------

export const architectureDoc: LessonDoc = {
  lead: "[architecture] in kavach.toml says which part of a program may use which. A use that breaks it is a compile error.",
  simple: <>A building has rules: the kitchen opens onto the dining room, not onto the street. <C>[architecture]</C> writes such rules for code, and the compiler keeps them, so the shape of a big program stays the one the team chose.</>,
  minutes: 3,
  before: ["tools/modules"],
  body: (
    <>
      <Files name="projects/architecture.fails" first={["kavach.toml", "src/db.kav", "src/orders.kav"]} outcome="refused" />
      <ul className={ul}>
        <li><C>layers</C>: a file of a layer may use its own layer and those after it. Here <C>db</C> comes last, so it can&apos;t use <C>orders</C>.</li>
        <li><C>may_use</C>: the part may use itself and what the list names, and nothing else of the project. The standard library and packages are always allowed.</li>
        <li>A part is a folder or a module, named by its path: <C>&quot;billing&quot;</C> is <C>src/billing/</C> or <C>src/billing.kav</C>. A name with nothing there is an error, as it would guard nothing.</li>
        <li>Files may <C>use</C> each other in a circle, unless a rule forbids one of the uses. Two layers are never in a circle.</li>
      </ul>
      <SrcRef file="docs/spec/12-maintainability.md" line={121} label="spec 12.4 · architecture rules" />
    </>
  ),
};
