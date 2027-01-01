import Link from "next/link";
import { CodeBlock } from "@/components/code-block";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import { Terminal } from "@/components/terminal";
import type { LessonDoc } from "@/lib/chapter";
import { codeList, messages, type Message } from "@/lib/message-codes";
import { allNodes } from "@/lib/nav";
import { loadProject } from "@/lib/samples";
import { H2, P } from "./parts";
import { codeKey, messageCodeDocs } from "./reference-message-code";
import { Cell } from "./spec-table";

// ---------- Reference › Compiler Messages ----------
//
// Every error, warning and panic message the site's samples produce, by
// code (spec 13.6): this page lists the codes, and each code's sub-page
// (reference-message-code.tsx) its messages. The messages and their codes
// come from lib/message-codes.ts.

export { messageCodeDocs };

const th = "py-2 pr-4 font-bold";

/** One row per code: the code, what its messages say, and how many the samples show. */
function CodeTable({ all }: { all: Message[] }) {
  const nodes = new Map(allNodes().map((n) => [n.key, n]));
  return (
    <div className="overflow-x-auto">
      <table className="w-full border-collapse text-[15px]">
        <thead>
          <tr className="border-b border-line text-left text-soft">
            <th className={th}>Code</th>
            <th className={th}>The message says</th>
            <th className={th}>Messages</th>
          </tr>
        </thead>
        <tbody>
          {codeList().map(({ code, meaning }) => (
            <tr key={code} className="border-b border-line align-top">
              <td className="whitespace-nowrap py-2 pr-4">
                <Link href={nodes.get(codeKey(code))!.href}><C>{code}</C></Link>
              </td>
              <td className="py-2 pr-4 text-muted"><Cell text={meaning} /></td>
              <td className="py-2 pr-4 text-muted">{all.filter((m) => m.code === code).length}</td>
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}

/** The messages with no code: kind, words, and the page that shows each. */
function OtherTable({ rows }: { rows: Message[] }) {
  const nodes = new Map(allNodes().map((n) => [n.key, n]));
  return (
    <div className="overflow-x-auto">
      <table className="w-full border-collapse text-[15px]">
        <thead>
          <tr className="border-b border-line text-left text-soft">
            <th className={th}>Kind</th>
            <th className={th}>Message</th>
            <th className="py-2 font-bold">Shown in</th>
          </tr>
        </thead>
        <tbody>
          {rows.map((m) => {
            const node = m.key ? nodes.get(m.key) : undefined;
            return (
              <tr key={m.kind + m.text} className="border-b border-line align-top">
                <td className="py-2 pr-4 text-soft">{m.kind}</td>
                <td className="py-2 pr-4 text-muted"><Cell text={m.text} /></td>
                <td className="py-2">{node && <Link href={node.href}>{node.title}</Link>}</td>
              </tr>
            );
          })}
        </tbody>
      </table>
    </div>
  );
}

export const messagesRefDoc: LessonDoc = {
  lead: "The compiler's errors and warnings, and the panics of a running program, by code: what each code means, and every message the samples on this site show.",
  minutes: 5,
  body: <Messages />,
};

/** Rendered, not built when the module loads: the list needs every lesson, and this one is among them. */
function Messages() {
  const all = messages();
  const coded = loadProject("tools/codes", ["src/main.kav"]);
  const other = all.filter((m) => !m.code);
  return (
    <>
      <P>
        Every message has a code that says what kind of mistake it is. <C>kavach check --format json</C> gives it on
        each line, so an editor, a script or an AI tool can act on the kind without reading the words. The codes stay
        the same; the wording may change:
      </P>
      <CodeBlock code={coded.files[0].code} file="src/main.kav" />
      <Terminal session={coded.output ?? ""} />
      <H2>The codes</H2>
      <P>
        Each code has a page with its messages, as the real compiler printed them when this site was built: when each
        happens, a sample that shows it, and how to fix it. A panic is not the compiler&apos;s: a running program
        stopped. The compiler has more messages than the samples show.
      </P>
      <CodeTable all={all} />
      {other.length > 0 && (
        <>
          <H2>Messages without a code</H2>
          <P>
            These have no code on this site. Most are a command&apos;s own, as for a mistyped command, or an error a
            running program didn&apos;t handle: <C>kavach check</C> doesn&apos;t give those.
          </P>
          <OtherTable rows={other} />
        </>
      )}
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/13-ai-tooling/06-errors-with-fixes.md" line={11} label="spec 13.6 · message codes" />
        <SrcRef file="compiler/lexer/src/code.rs" label="the codes" />
        <SrcRef file="compiler/driver/tests/codes.rs" label="codes, tested" />
      </div>
    </>
  );
}
