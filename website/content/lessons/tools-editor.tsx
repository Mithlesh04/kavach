import Link from "next/link";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import { Terminal } from "@/components/terminal";
import versions from "@/data/versions.json";
import type { LessonDoc } from "@/lib/chapter";
import { specTables } from "@/lib/spec-tables";
import { H2, P, SpecCode } from "./parts";
import { Table } from "./spec-table";

// ---------- Editor Setup ----------
//
// The VS Code extension (editors/vscode) and what `kavach lsp` shows in it:
// spec 10.5 and 13.12, mistakes shown while you type, with their quick fixes.

/** The extension's file in the newest release: its name has no version, so the link stays right. */
const VSIX = `${versions.repo}/releases/latest/download/kavach-vscode.vsix`;

/** Spec 13.12's table of mistakes the editor shows as you type. */
function mistakes() {
  const t = specTables("13-ai-tooling/12-language-server.md", "13.12").find((x) => x.header[0] === "Mistake");
  if (!t) throw new Error("spec 13.12: no Mistake table");
  return t;
}

export const editorDoc: LessonDoc = {
  lead: "The Kavach extension for VS Code, Cursor and other VS Code-based editors colors code and shows errors as you type.",
  simple: <>Like the spell checker in a word processor, the extension underlines mistakes while you type, and colors your code so it is easier to read.</>,
  minutes: 5,
  before: ["start/install"],
  body: (
    <>
      <H2>What it gives</H2>
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>Colors for <C>.kav</C> files, and for <C>```kavach</C> blocks inside Markdown.</li>
        <li>Errors and warnings as you type, with the same messages as <C>kavach check</C>, each with its code. The check runs on its own, so hover, completion and colors answer at once while a file is checked, and a check of text you have since changed is never shown.</li>
        <li>
          Hover on a name to see its declaration as written, its <C>{"///"}</C> docs, its module, how many places use
          it and a link to where it is declared, then its contracts and <C>example</C>s. On a variable, hover shows its
          type, its uses, the line where its value is freed, and whether it is{" "}
          <Link href="/docs/types/frozen-values/">frozen</Link>. On a built-in method or a standard library function, it
          shows the signature from Kavach&apos;s list of built-ins, with a link to its page on this site.
        </li>
        <li>
          <C>F12</C> goes to where a name is declared, in any file of the project. On a module, in a <C>use</C> line
          or in <C>orders.count()</C>, it opens the module&apos;s file; on a folder in a <C>use</C> line, it lists the
          modules in it. The path in <C>embed(&quot;…&quot;)</C>, <C>embed_text</C> or <C>embed_dir</C> is a link to
          what it names.
        </li>
        <li><strong className="text-ink">Find all references</strong> lists every use of a name, and &quot;N uses&quot; shows above each declaration. The call hierarchy shows a function&apos;s callers and what it calls.</li>
        <li><strong className="text-ink">Rename</strong> (<C>F2</C>) changes a name in every file. It refuses a keyword, a name in the wrong <Link href="/docs/basics/syntax/names/">style</Link>, or one already declared there, and says why.</li>
        <li>A method called on a value or a type, <C>order.label()</C> or <C>Order.new()</C>, counts as a use of the method it reaches, for hover, references, rename and the call hierarchy.</li>
        <li>
          Completion: the names in scope, and after a <C>.</C> a value&apos;s fields and methods, or a module&apos;s{" "}
          <C>pub</C> names (<C>fs.</C> offers std.fs&apos;s functions). On a <C>use</C> line it offers the modules and
          their names. A name matches when it has the letters you typed, in order, and local names come first, each with
          its signature and docs. Picking a <C>pub</C> name from another module adds its <C>use</C> line.
        </li>
        <li>Names colored by where they come from: what a <C>use</C> brings in is lavender, the language&apos;s own methods (<C>xs.push(2)</C>, <C>s.len()</C>) gold, and your own methods your theme&apos;s color. So a call shows whether it is the language&apos;s or the program&apos;s.</li>
        <li>
          Quick fixes:
          <ul className="m-0 mt-1 flex list-[circle] flex-col gap-1 pl-5">
            <li>&quot;Mark <C>helper</C> as a <C>gpu fn</C>&quot;, when a <C>gpu fn</C> calls a plain function that fits the GPU&apos;s rules.</li>
            <li>Every fix that <Link href="/docs/tools/the-kavach-command/fix/">kavach fix</Link> makes, one at a time: &quot;Remove this arm&quot;, &quot;Remove this branch&quot;, &quot;Write <C>==</C>&quot;, &quot;Declare it with <C>let</C>&quot;, &quot;Add <C>uses Fs.read</C>&quot;, &quot;Rename <C>totalPrice</C> to <C>total_price</C>&quot; and the rest. <C>Ctrl+.</C> shows the ones for the line.</li>
            <li>Three that may not be what you meant, so they are offered, never made for you: &quot;Change to <C>total</C>&quot; on a misspelled name, &quot;Change the <C>total</C> declared above&quot; on a <Link href="/docs/basics/variables/changing-a-value/"><C>let</C> that hides another</Link>, and &quot;Write the type <C>[String | Int]</C>&quot; on a list of mixed items, which is often a typo.</li>
          </ul>
          They find the code in the compiled program, not by matching text, so each changes exactly what its message is about.
        </li>
        <li>Comment toggling, bracket matching, and <C>{"///"}</C> continuing on Enter.</li>
        <li><strong className="text-ink">Debugging</strong> (<C>F5</C>): breakpoints, stepping and every variable&apos;s value, through the C/C++ extension or CodeLLDB. See <Link href="/docs/tools/debugging/">Debugging</Link>.</li>
        <li>
          The language server&apos;s own messages, in the <strong className="text-ink">Kavach</strong> output channel. A
          server that stops starts again once by itself. After that, run{" "}
          <strong className="text-ink">Kavach: Restart language server</strong> from the command palette (<C>Ctrl+Shift+P</C>).
        </li>
      </ul>
      <H2>Mistakes shown while you type</H2>
      <P>
        The extension shows every error and warning <C>kavach check</C> gives, as you type, before you save. So mistakes
        that would otherwise show up only in a test, or in production, show up in the editor:
      </P>
      <Table header={mistakes().header} rows={mistakes().rows} wrapFirst />
      <SpecCode file="13-ai-tooling/12-language-server.md" number="13.12" text={"type Guard: Drop"} />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>Each message carries its code, so an editor or an AI tool acts on the kind of mistake. The codes are listed in <Link href="/docs/reference/compiler-messages/">Compiler Messages</Link>.</li>
        <li>A fix with one right answer, such as adding <C>Fs</C> to <C>uses</C>, is also what <C>kavach fix</C> applies. A fix that changes what the code does, such as naming a <C>_</C> value <C>_guard</C>, which changes when it drops, is offered only.</li>
        <li><strong className="text-ink">Checked file by file.</strong> Opening a file checks the whole program. After that, an edit inside the bodies of functions checks that file alone, against the other files&apos; declarations, so a big project isn&apos;t checked again for each change. Changing a declaration, or saving, checks it all again.</li>
        <li>A file never saved has no folder, so no project and no <C>kavach.toml</C>: it is checked alone, with the default settings.</li>
        <li>The server checks as deep a program as <C>kavach check</C> does. A check that crashes all the same is a bug in Kavach: the file shows one error on its first line that says so, and the server goes on answering.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="tools/lsp/src/checking.rs" line={191} symbol="an_untitled_file_gets_diagnostics" label="an unsaved file, tested" />
        <SrcRef file="tools/lsp/src/checking.rs" line={218} symbol="a_crashed_check_is_an_internal_error" label="a crashed check, tested" />
      </div>
      <H2>Install it</H2>
      <P>
        The extension isn&apos;t on the Marketplace yet. Each release of Kavach has it as a file, and two commands download
        and install it. On Windows, in PowerShell:
      </P>
      <Terminal commands session={`irm ${VSIX} -OutFile $env:TEMP\\kavach-vscode.vsix\ncode --install-extension $env:TEMP\\kavach-vscode.vsix`} />
      <P>On Linux:</P>
      <Terminal commands session={`curl -fsSL -o /tmp/kavach-vscode.vsix ${VSIX}\ncode --install-extension /tmp/kavach-vscode.vsix`} />
      <ol className="m-0 flex list-decimal flex-col gap-1.5 pl-5">
        <li>Reload the window: <C>Ctrl+Shift+P</C>, then <strong className="text-ink">Developer: Reload Window</strong>.</li>
        <li>The extension uses the <C>kavach</C> on your <C>PATH</C>. If it is somewhere else, set <strong className="text-ink">Kavach: Path</strong> in the settings to it.</li>
        <li>Check it: write <C>const x: Int = &quot;text&quot;</C> in a <C>.kav</C> file, and a red line appears.</li>
      </ol>
      <P>
        Other editors built on VS Code take the same file: <a href={VSIX}>download it</a>, then choose{" "}
        <strong className="text-ink">Install from VSIX…</strong> in their extensions view. To build the extension from the
        repository instead, follow its <a href={`${versions.repo}/blob/main/editors/vscode/README.md#install`}>README</a>.
      </P>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="editors/vscode/README.md" label="the extension's README" />
        <SrcRef file="editors/vscode/extension.js" line={167} symbol="restart" label="extension.js · restarts" />
        <SrcRef file="editors/vscode/tests/client.test.js" line={106} symbol="fixesAndColors" label="quick fixes and colors, tested" />
        <SrcRef file="tools/lsp/src/hover.rs" line={22} symbol="hover" label="hover" />
        <SrcRef file="tools/lsp/src/builtins.rs" line={42} symbol="signature" label="built-ins, from the catalog" />
        <SrcRef file="tools/lsp/src/mixed_fix.rs" line={19} symbol="write_type" label="the type of a mixed list" />
        <SrcRef file="tools/lsp/src/rename.rs" line={42} symbol="rename" label="rename" />
        <SrcRef file="tools/lsp/src/calls.rs" line={90} symbol="calls" label="the call hierarchy" />
        <SrcRef file="tools/lsp/src/imports.rs" line={140} symbol="auto" label="completion that adds use" />
        <SrcRef file="tools/lsp/src/editor_tests.rs" line={153} symbol="hover_shows_the_declaration_docs_and_facts" label="tested" />
        <SrcRef file="docs/decisions/0168-one-built-in-catalog.md" label="decision 0168" />
        <SrcRef file="docs/spec/13-ai-tooling/12-language-server.md" label="spec 13.12 · the language server" />
      </div>
    </>
  ),
};
