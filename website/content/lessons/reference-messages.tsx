import fs from "node:fs";
import path from "node:path";
import Link from "next/link";
import { CodeBlock } from "@/components/code-block";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import { Terminal } from "@/components/terminal";
import type { LessonDoc } from "@/lib/chapter";
import { loadProject } from "@/lib/samples";
import { fileTables } from "@/lib/spec-tables";
import { allNodes } from "@/lib/nav";
import { samplePages, sampleNames } from "@/lib/sample-pages";
import { hasContent } from "@/lib/site";
import { kindOf } from "@/lib/sample-kinds.mjs";
import { H2, Note, P } from "./parts";
import { Cell, Table } from "./spec-table";

// ---------- Reference › Compiler Messages ----------
//
// Every error, warning and panic message the site's samples produce: read
// from their .expect files, which scripts/check-samples.mjs holds to what
// the real kavach prints on every build. Each links to the page that shows
// it, the first in course order.

type Message = { kind: "error" | "warning" | "panic"; text: string; key?: string };

const samplesDir = path.join(process.cwd(), "content", "samples");

/** The message lines of one sample's checked output. */
function linesOf(name: string): string[] {
  const kind = kindOf(name.endsWith(".project") ? name : `${name}.kav`);
  const expect = path.join(samplesDir, `${name}.expect`);
  if (!fs.existsSync(expect)) return [];
  const lines = fs.readFileSync(expect, "utf8").replace(/\r\n/g, "\n").split("\n");
  const story = fs.existsSync(path.join(samplesDir, `${name}.project`, "runs"));
  if (kind === "fails") return lines.slice(0, 1);
  if (kind === "warns" || kind === "panics" || story) return lines.filter((l) => /^(error|warning|panic): /.test(l));
  return [];
}

function messages(): Message[] {
  const order = new Map(allNodes().map((n, i) => [n.key, i]));
  const pages = samplePages();
  const firstPage = (name: string) =>
    (pages.get(name) ?? [])
      .filter((k) => hasContent(k) && order.has(k))
      .sort((a, b) => order.get(a)! - order.get(b)!)[0];
  const seen = new Set<string>();
  const out: Message[] = [];
  for (const name of sampleNames()) {
    const key = firstPage(name);
    if (!key) continue; // a sample no page shows has no place to explain it
    for (const line of linesOf(name)) {
      const [, kind, text] = line.match(/^(error|warning|panic): (.*)$/) ?? [];
      if (!kind || seen.has(line)) continue;
      seen.add(line);
      out.push({ kind: kind as Message["kind"], text, key });
    }
  }
  return out.sort((a, b) => order.get(a.key!)! - order.get(b.key!)!);
}

/** Spec 13.6's tables: the codes (`Code`), which code a mistake gets (`Mistake`), and other languages' habits (`Habit`). */
const codes = (first: string) => {
  const t = fileTables("docs/spec/13-ai-tooling.md").find((x) => x.header[0] === first);
  if (!t) throw new Error(`docs/spec/13-ai-tooling.md: no ${first} table`);
  return t;
};

/** Each message's code, as `kavach check --format json` gives it: spec 13.6. */
function Codes() {
  const coded = loadProject("tools/codes", ["src/main.kav"]);
  return (
    <>
      <H2>Message codes</H2>
      <P>
        Every message has a code that says what kind of mistake it is. <C>kavach check --format json</C> gives it on
        each line, so an editor, a script or an AI tool can act on the kind without reading the words. The codes stay
        the same; the wording may change:
      </P>
      <CodeBlock code={coded.files[0].code} file="src/main.kav" />
      <Terminal session={coded.output ?? ""} />
      <Table header={codes("Code").header} rows={codes("Code").rows} wrapFirst />
      <H2>Which code a mistake gets</H2>
      <P>Some mistakes could be read as two kinds. This table decides, and the compiler and the editor use the same code:</P>
      <Table header={codes("Mistake").header} rows={codes("Mistake").rows} wrapFirst />
      <H2>Habits from other languages</H2>
      <P>
        A habit from another language is a <C>not-kavach</C> error whose message names Kavach&apos;s way. A word is
        refused only where it is the habit: <C>public fn</C> is refused, but a variable named <C>public</C> is the
        program&apos;s own.
      </P>
      <Table header={codes("Habit").header} rows={codes("Habit").rows} wrapFirst />
      <P>
        Another language&apos;s name for a method is <C>not-kavach</C> too, when Kavach has a method for the same job:{" "}
        <C>append</C> names <C>push</C>, <C>length</C> names <C>len()</C>, <C>toUpperCase</C> names <C>upper()</C>. A
        name with no such method is <C>no-method</C> or <C>no-field</C>.
      </P>
      <Note>
        Not built yet: two rows of the second table, which compile today (a channel capacity of 0 or less, and a
        whole-number literal where a <C>Float</C> is needed); <C>not-kavach</C> for other languages&apos; method names;
        and refusing the habits from <C>++</C> to <C>def</C>, and other languages&apos; print calls.
      </Note>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/13-ai-tooling.md" line={100} label="spec 13.6 · message codes" />
        <SrcRef file="compiler/lexer/src/code.rs" label="the codes" />
        <SrcRef file="compiler/driver/tests/codes.rs" label="codes, tested" />
      </div>
    </>
  );
}

function MessageTable({ rows }: { rows: Message[] }) {
  const nodes = new Map(allNodes().map((n) => [n.key, n]));
  return (
    <div className="overflow-x-auto">
      <table className="w-full border-collapse text-[15px]">
        <thead>
          <tr className="border-b border-line text-left text-soft">
            <th className="py-2 pr-4 font-bold">Kind</th>
            <th className="py-2 pr-4 font-bold">Message</th>
            <th className="py-2 font-bold">Shown in</th>
          </tr>
        </thead>
        <tbody>
          {rows.map((m) => {
            const node = nodes.get(m.key!)!;
            return (
              <tr key={m.kind + m.text} className="border-b border-line align-top">
                <td className="py-2 pr-4 text-soft">{m.kind}</td>
                <td className="py-2 pr-4 text-muted"><Cell text={m.text} /></td>
                <td className="py-2"><Link href={node.href}>{node.title}</Link></td>
              </tr>
            );
          })}
        </tbody>
      </table>
    </div>
  );
}

export const messagesRefDoc: LessonDoc = {
  lead: "The compiler's errors and warnings, and the panics of a running program, as the samples on this site show them: each with the page that explains it.",
  minutes: 10,
  body: <Messages />,
};

/** Rendered, not built when the module loads: the list needs every lesson, and this one is among them. */
function Messages() {
  const all = messages();
  const parts = [...new Set(all.map((m) => allNodes().find((n) => n.key === m.key)!.part.title))];
  return (
    <>
      <P>
        Each line below was printed by the real compiler, or by a program it built, when this site was built: the
        samples&apos; output is checked on every build. A message says what is wrong and, most of the time, what to write
        instead. The compiler has more messages than the samples show.
      </P>
      <Codes />
      {parts.map((title) => (
        <div key={title} className="flex flex-col gap-3">
          <H2>{title}</H2>
          <MessageTable rows={all.filter((m) => allNodes().find((n) => n.key === m.key)!.part.title === title)} />
        </div>
      ))}
    </>
  );
}
