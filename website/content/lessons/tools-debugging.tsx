import Link from "next/link";
import { CodeBlock } from "@/components/code-block";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import { Terminal } from "@/components/terminal";
import type { LessonDoc } from "@/lib/chapter";
import { loadProject } from "@/lib/samples";
import { H2, Note, P } from "./parts";
import { Table } from "./spec-table";

const built = loadProject("tools/debug-build", ["src/main.kav"]);

// ---------- Debugging ----------

export const debuggingDoc: LessonDoc = {
  lead: "Press F5 in a .kav file in VS Code: breakpoints, stepping, the call stack and every variable's value. kavach build --debug makes the same build for gdb, LLDB or Visual Studio.",
  simple: <>A debugger lets you stop a program on a line and look inside it: which function called which, and what each variable holds at that moment. Then you go on one line at a time.</>,
  minutes: 4,
  before: ["tools/editor-setup"],
  body: (
    <>
      <P>
        In VS Code, open a <C>.kav</C> file and press <b>F5</b>. The{" "}
        <Link href="/docs/tools/editor-setup/">Kavach extension</Link> builds the program for a debugger and starts
        one on it. Click left of a line number to set a breakpoint. When the program stops there:
      </P>
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><b>F10</b> steps over a line, <b>F11</b> into a call.</li>
        <li>The call stack shows Kavach&apos;s functions and lines.</li>
        <li>Each variable shows its value: numbers, <C>Bool</C> and <C>Char</C> as they are, and text, lists, maps, records, unions and optionals as <C>print</C> writes them inside a list, such as <C>Item(name: &quot;muffin&quot;, price: 2.25)</C>.</li>
        <li>A secret shows as <C>&lt;secret&gt;</C>, and so does a secret field. A type&apos;s own <C>Display</C> isn&apos;t run.</li>
      </ul>
      <P>Kavach brings no debugger of its own. It starts one of these, so install one extension:</P>
      <Table
        header={["System", "Extension", "Debugger it starts"]}
        rows={[
          ["Windows", "C/C++ (`ms-vscode.cpptools`)", "Visual Studio's, which reads the program's `.pdb`"],
          ["Linux", "C/C++ (`ms-vscode.cpptools`), with `gdb` installed", "gdb, which reads the program's `.debug` file"],
          ["Windows or Linux, without C/C++", "CodeLLDB (`vadimcn.vscode-lldb`)", "LLDB"],
        ]}
      />
      <P>
        To give the program arguments or another folder to run in, add a <C>launch.json</C> with{" "}
        <b>Run → Add Configuration… → Kavach</b>. Its <C>program</C>, <C>args</C> and <C>cwd</C> are the file to
        run, its arguments and its folder.
      </P>
      <H2>Outside VS Code: kavach build --debug</H2>
      <P>The same build works with any debugger that reads the system&apos;s symbol files:</P>
      <CodeBlock code={built.files[0].code} file="src/main.kav" />
      <Terminal session={built.output ?? ""} />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>The program isn&apos;t optimized, so every line and every value is there. It runs slower: it is for finding a fault, not for shipping.</li>
        <li>Beside the program is its symbol file, <C>.pdb</C> on Windows and <C>.debug</C> on Linux, which gdb, LLDB and Visual Studio read.</li>
        <li>Every program <C>kavach build</C> makes has a symbol file too, but an optimized one keeps few values: a debugger often says &quot;optimized out&quot;.</li>
      </ul>
      <Note>F5 needs Kavach 1.1 or later and the extension that comes with it. macOS isn&apos;t supported yet, as Kavach writes no symbol file there.</Note>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/10-modules-and-packages/05-command-line.md" line={264} label="spec 10.5 · a build for a debugger" />
        <SrcRef file="docs/decisions/0322-a-build-for-a-debugger.md" label="decision 0322" />
        <SrcRef file="docs/decisions/0325-every-value-for-a-debugger.md" label="decision 0325 · every value" />
        <SrcRef file="editors/vscode/README.md" line={62} label="the extension's guide" />
      </div>
    </>
  ),
};
