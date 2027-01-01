import Link from "next/link";
import { CodeBlock } from "@/components/code-block";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import { Terminal } from "@/components/terminal";
import type { LessonDoc } from "@/lib/chapter";
import { loadProject } from "@/lib/samples";
import { fileFigure } from "@/lib/spec-tables";
import { Files, Note, P } from "./parts";
import { Cell } from "./spec-table";

// ---------- Tools for AI ----------

const outline = loadProject("tools/ai-outline", ["src/main.kav"]);
const query = loadProject("tools/ai-query", ["src/main.kav"]);
const context = loadProject("tools/ai-context", ["src/main.kav"]);
const small = loadProject("tools/context-small", ["src/main.kav"]);

export const aiToolsDoc: LessonDoc = {
  lead: "AI assistants pay for every token they read. Kavach hands them the part of the code they need, instead of whole files.",
  simple: <>An AI assistant pays for every piece of code it reads. Instead of handing it the whole book, Kavach hands it the table of contents and the one page it needs, which costs far less.</>,
  minutes: 4,
  before: ["functions/signatures"],
  body: (
    <>
      <P>
        Most of an assistant&apos;s tokens go on finding and reading code, not on writing the change. A Kavach signature
        already says what a function takes, gives, can fail with, can touch and promises, so the body is rarely needed.
      </P>
      <div className="overflow-x-auto">
        <table className="w-full border-collapse text-[15px]">
          <thead>
            <tr className="border-b border-line text-left text-soft">
              <th className="py-2 pr-4 font-bold">Command</th>
              <th className="py-2 font-bold">Gives</th>
            </tr>
          </thead>
          <tbody>
            {[
              ["kavach outline file.kav", "a file's declarations, without the bodies"],
              ["kavach query callers | uses | fails | type | find", "one exact answer per question, instead of a text search and many reads"],
              ["kavach context name --budget N", "a function, plus the types and signatures it uses, within a token budget"],
              ["kavach read orders.total_paid/body", "one part of the code by its place, with a mark a change by lines checks"],
              ["kavach edit, move, delete", "change, move or remove a part by its place; every use follows"],
              ["kavach test orders --short", "a short answer; kavach output reads the rest"],
              ["kavach do \"f total | r\"", "several commands in one call"],
              ["kavach mcp", "all of these, with check, test and run, served to AI assistants over MCP through one tool"],
            ].map(([cmd, gives]) => (
              <tr key={cmd} className="border-b border-line align-top">
                <td className="py-2 pr-4"><C>{cmd}</C></td>
                <td className="py-2 text-muted">{gives}</td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
      <P>
        <C>kavach edit</C> changes one declaration by its name, and <C>kavach rename</C> a name and every use of it.
        Each is checked before it is saved: see{" "}
        <Link href="/docs/tools/the-kavach-command/edit-and-rename/">edit and rename</Link>.
      </P>
      <P>The program they answer about:</P>
      <CodeBlock code={outline.files[0].code} file="src/main.kav" />
    </>
  ),
};

export const outlineDoc: LessonDoc = {
  lead: "kavach outline shows a file's declarations, contracts and doc comments, with every body left out.",
  simple: <><C>kavach outline</C> is like a book&apos;s table of contents: it shows what a file offers, the names and what each part promises, and leaves out the long details inside.</>,
  minutes: 2,
  body: (
    <>
      <Terminal session={outline.output ?? ""} outputLang="kavach" />
      <P>An assistant learns what the file offers for a fraction of the tokens the whole file would cost.</P>
    </>
  ),
};

export const queryDoc: LessonDoc = {
  lead: "kavach query answers one question exactly: who calls a function, what a type holds, which names match.",
  simple: <>Searching for a word finds it everywhere, even in notes and comments. <C>kavach query</C> is like asking a librarian instead of turning every page: you get the exact answer, such as who uses a function.</>,
  minutes: 2,
  body: (
    <>
      <Terminal session={query.output ?? ""} />
      <P>
        A text search for <C>total</C> would also find it in comments and strings, and an assistant would read files
        to sort them out. A query finds only real declarations and uses. <C>uses Console</C> lists the functions that
        can touch a capability, here only <C>main</C>, which prints; <C>fails BankError</C> lists those that can fail
        with an error.
      </P>
      <P>
        <C>query type</C> also takes a variable and a line, <C>cell:3</C>, and gives its type there, narrowed where{" "}
        <Link href="/docs/types/unions/inline-unions/"><C>is</C></Link> narrows it. A built-in type&apos;s name gives
        its methods:
      </P>
      <Files name="tools/query-narrow" first={["src/main.kav"]} />
    </>
  ),
};

export const contextDoc: LessonDoc = {
  lead: "kavach context gives a function, then what it uses, within a budget of tokens.",
  simple: <>Like packing a suitcase with a weight limit: <C>kavach context</C> packs a function first, then the things it uses, and stops at the limit you set. An AI gets what it needs to change that function, and nothing else.</>,
  minutes: 2,
  body: (
    <>
      <Terminal session={context.output ?? ""} outputLang="kavach" />
      <P>Everything needed to change <C>report</C>, and nothing else.</P>
      <P>
        The function you ask for is always given whole, even when it alone is more than the budget. What it uses is
        added while it fits, and a last line names what was left out:
      </P>
      <Terminal session={small.output ?? ""} outputLang="kavach" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/13-ai-tooling/04-context.md" line={1} label="spec 13.4 · kavach context" />
        <SrcRef file="tools/cli/tests/context.rs" label="tested" />
      </div>
    </>
  ),
};

export const mcpDoc: LessonDoc = {
  lead: "kavach mcp serves these tools to AI assistants such as Claude Code or Cursor, over the Model Context Protocol.",
  simple: <>MCP is a common plug that AI assistants know how to use. <C>kavach mcp</C> offers Kavach&apos;s code tools through that plug, on your own machine, so your code never leaves it.</>,
  minutes: 2,
  body: (
    <>
      <Terminal commands session="kavach mcp" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>It runs on your machine and talks over standard input and output: your code never leaves the machine.</li>
        <li>It has one tool, <C>kavach</C>, so an assistant reads one description, not one for each command. The tool takes <C>cmd</C>, the command as you would type it without <C>kavach</C>, such as <C>r orders.total</C> or <C>rename prices.of price_of</C>; <C>code</C>, the new code an edit reads; and <C>dir</C>, the folder to run in. <SrcRef file="docs/spec/13-ai-tooling/08-guide-and-server.md" line={7} label="spec 13.8" /></li>
        <li>It takes the commands that read, change and run code: <C>outline</C>, <C>find</C>, <C>read</C>, <C>edit</C>, <C>rename</C>, <C>move</C>, <C>check</C>, <C>run</C>, <C>test</C>, <C>fix</C>, <C>fmt</C> and the rest, with their short forms. An edit that would break the program is not saved. <SrcRef file="tools/cli/tests/mcp.rs" symbol="an_assistant_reads_changes_and_runs" line={46} label="tested" /></li>
        <li>What answers for a person or costs money is not offered: <C>approve</C>, <C>deny</C> and <C>test --real-ai</C>.</li>
        <li>Add it to an assistant as an MCP server whose command is <C>kavach mcp</C>.</li>
        <li>Inside a project, answers come from an index kept in <C>.kavach/index</C>, so they are quick.</li>
        <li>A file is compiled as <C>kavach check</C> compiles it: with the project&apos;s other files, its <C>kavach.toml</C> and its dependencies. An answer is an error when the command&apos;s exit code is not 0.</li>
        <li><C>check</C>, <C>run</C>, <C>test</C> and <C>eval</C> give short answers, and a program that goes on is stopped after <Cell text={fileFigure("docs/spec/13-ai-tooling/08-guide-and-server.md", /is stopped after ([^:]+):/)} />. A model&apos;s code that never ends can&apos;t hold the server.</li>
      </ul>
      <Note>The site also serves <Link href="/llms.txt">llms.txt</Link>: a short guide to the whole language that an assistant reads once.</Note>
    </>
  ),
};
