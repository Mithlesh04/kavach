import Link from "next/link";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import type { LessonDoc } from "@/lib/chapter";
import { course } from "@/lib/course";
import { codeList, codeTable, isProject, messages, mistakesFor, type Message } from "@/lib/message-codes";
import { allNodes } from "@/lib/nav";
import { loadProjectFiles, loadSample } from "@/lib/samples";
import { H2, P } from "./parts";
import { Cell, Table } from "./spec-table";

// ---------- Reference › Compiler Messages › one code ----------
//
// One page per message code (spec 13.6): what the code means, the mistakes
// the spec gives it, then every message with that code that the site's
// samples show, each with when it happens, its sample, and its fix.

export const MESSAGES_KEY = "reference/compiler-messages";

/** A meaning to follow "says:" or a colon: "A name…" → "a name…". */
const lower = (s: string) => (/^[A-Z][a-z ]/.test(s) ? s[0].toLowerCase() + s.slice(1) : s);

/** The sub-pages of Compiler Messages: lib/course.ts lists them by code. */
const subs = course.find((p) => p.slug === "reference")!.pages.find((p) => p.slug === "compiler-messages")!.subs;

/** The course key of a code's page. */
export function codeKey(code: string): string {
  const sub = subs.find((s) => s.title === code);
  if (!sub) throw new Error(`Compiler Messages: code \`${code}\` (spec 13.6) has no sub-page in lib/course.ts`);
  return `${MESSAGES_KEY}/${sub.slug}`;
}

/** Plain text in a box: these pages hold hundreds of samples, so no highlighting. */
function Plain({ text, label }: { text: string; label: string }) {
  return (
    <div>
      <div className="text-xs font-bold text-soft">{label}</div>
      <pre className="m-0 overflow-x-auto rounded border border-line p-3 text-[13px] leading-snug">{text}</pre>
    </div>
  );
}

/** The sample's code and what it printed: one file, or every file of a project. */
function Sample({ name }: { name: string }) {
  const { files, output } = isProject(name)
    ? loadProjectFiles(name)
    : (({ code, output, file }) => ({ files: [{ path: file, code }], output }))(loadSample(name));
  return (
    <>
      {files.map((f) => (
        <Plain key={f.path} label={f.path} text={f.code} />
      ))}
      {output && <Plain label="output" text={output} />}
    </>
  );
}

function Entry({ m }: { m: Message }) {
  const node = m.key ? allNodes().find((n) => n.key === m.key) : undefined;
  return (
    <div className="flex flex-col gap-2 border-b border-line pb-4">
      <p className="m-0 font-bold">
        <span className="text-soft">{m.kind}:</span> <Cell text={m.text} />
      </p>
      {m.when && <P><Cell text={m.when} /></P>}
      {m.fix && (
        <P>
          <b>Fix:</b> <Cell text={m.fix} />
        </P>
      )}
      {node && (
        <p className="m-0 text-[15px] text-soft">
          Explained in <Link href={node.href}>{node.sub ? `${node.page.title} › ${node.title}` : node.title}</Link>
        </p>
      )}
      <details>
        <summary className="cursor-pointer text-sm font-bold text-accent-text">The code, and what it prints</summary>
        <div className="mt-3 flex flex-col gap-3">
          <Sample name={m.sample} />
        </div>
      </details>
    </div>
  );
}

/** Habits from other languages: what `not-kavach` refuses most often. */
function Habits() {
  return (
    <>
      <H2>Habits from other languages</H2>
      <P>
        A habit from another language is a <C>not-kavach</C> error whose message names Kavach&apos;s way, with your
        program&apos;s own names where it can. A word is
        refused only where it is the habit: <C>public fn</C> is refused, but a variable named <C>public</C> is the
        program&apos;s own.
      </P>
      <Table header={codeTable("Habit").header} rows={codeTable("Habit").rows} wrapFirst />
      <P>
        Another language&apos;s name for a method is <C>not-kavach</C> too, when Kavach has a method for the same job:{" "}
        <C>append</C> names <C>push</C>, <C>length</C> names <C>len()</C>, <C>toUpperCase</C> names <C>upper()</C>. A
        name with no such method is <C>no-method</C> or <C>no-field</C>.
      </P>
    </>
  );
}

function CodePage({ code, meaning }: { code: string; meaning: string }) {
  const mistakes = mistakesFor(code);
  const list = messages().filter((m) => m.code === code);
  return (
    <>
      <P>
        {code === "panic" ? "A panic means " : <>A message with the code <C>{code}</C> says: </>}
        <Cell text={lower(meaning)} />.
      </P>
      {mistakes.length > 0 && (
        <>
          <H2>Which mistakes get it</H2>
          <P>Where a mistake could be read as two kinds, the spec decides. These get <C>{code}</C>:</P>
          <Table header={["Mistake", "Example"]} rows={mistakes} wrapFirst />
        </>
      )}
      {code === "not-kavach" && <Habits />}
      <H2>Its messages</H2>
      <P>
        {list.length === 0
          ? "No sample on this site shows one yet."
          : `${list.length === 1 ? "The message" : `The ${list.length} messages`} the site's samples show, as the real kavach printed ${list.length === 1 ? "it" : "them"} when this site was built. Open one to see its code.`}
      </P>
      {list.map((m) => (
        <Entry key={m.kind + m.text} m={m} />
      ))}
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/13-ai-tooling/06-errors-with-fixes.md" line={11} label="spec 13.6 · message codes" />
        <SrcRef file="compiler/lexer/src/code.rs" label="the codes" />
      </div>
    </>
  );
}

/** One page per code, keyed by its course key. */
export const messageCodeDocs: Record<string, LessonDoc> = Object.fromEntries(
  codeList().map(({ code, meaning }) => [
    codeKey(code),
    {
      lead:
        code === "panic"
          ? "Panics: the messages of a running program that stopped, each with when it happens and a sample that shows it."
          : `The ${code} code: ${lower(meaning.replace(/`/g, ""))}. Every message with it, when it happens, and a sample that shows it.`,
      minutes: 4,
      body: <CodePage code={code} meaning={meaning} />,
    } satisfies LessonDoc,
  ]),
);

for (const s of subs) {
  if (!codeList().some((c) => c.code === s.title)) throw new Error(`Compiler Messages: sub-page "${s.title}" in lib/course.ts is no code in spec 13.6`);
}
