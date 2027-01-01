import Link from "next/link";
import { CodeBlock } from "@/components/code-block";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import { Terminal } from "@/components/terminal";
import type { LessonDoc } from "@/lib/chapter";
import { loadProject } from "@/lib/samples";
import { specTables } from "@/lib/spec-tables";
import { Ex, Files, H2, P } from "./parts";
import { Table } from "./spec-table";

// ---------- Embedded Files ----------

const EMBED = "10-modules-and-packages/16-embedded-files.md";
const what = () => specTables(EMBED, "10.16")[0];
const assets = loadProject("embed/shop", ["kavach.toml", "assets/help.txt", "assets/name.txt"]);
const missingJson = loadProject("embed/missing-json.fails", []);

/** The sample project's files, as a folder tree. */
const tree = `shop/
  kavach.toml
  assets/
    help.txt
    name.txt
    logo.svg
    icons/
      close.svg
      menu/open.svg
      .draft.svg
  src/
    main.kav
    ui/header.kav`;

export const embedDoc: LessonDoc = {
  lead: "embed, embed_text and embed_dir put a file into the program when it is compiled: its icons, help text or SQL travel inside the executable and can't go missing.",
  simple: <>Embedding is like packing a lunch into your bag instead of planning to buy one on the way: the program carries its files with it, so it never finds the shop closed.</>,
  minutes: 4,
  before: ["tools/project-layout"],
  body: (
    <>
      <P>
        An app ships icons and fonts, a tool ships its help text, a server ships its SQL migrations. Read with{" "}
        <C>std.fs</C> when the program runs, each file must be copied beside the executable, and a missing one is found
        by the user. Embedded, it is read when the program is compiled, and a missing one is a compile error.
      </P>
      <Table header={what().header} rows={what().rows} />
      <P>
        All three are built in, in the prelude like <C>print</C> and <C>env</C>, so no <C>use</C> is needed. A
        program can&apos;t declare a function named <C>embed</C> of its own:{" "}
        <Link href="/docs/basics/syntax/reusing-names/">Reusing names</Link>. A project with a few small files:
      </P>
      <CodeBlock code={tree} file="shop/" lang="text" />
      <Files name="embed/shop" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><strong className="text-ink">Paths start at the package&apos;s root,</strong> the folder with its <C>kavach.toml</C>. So <C>&quot;assets/name.txt&quot;</C> means the same file from <C>src/main.kav</C> and from <C>src/ui/header.kav</C>. A file in no project reads from its own folder.</li>
        <li><C>embed_text</C> gives the file as it is, line ends kept: the blank line after the help text is the file&apos;s last line end.</li>
        <li><C>embed_dir</C> reads the folder and its folders. Each key is the file&apos;s path inside the folder, with <C>/</C>, in the order of its text. Names that start with <C>.</C>, such as <C>.draft.svg</C>, are left out. An empty folder gives <C>{"{:}"}</C>, the empty map.</li>
        <li><strong className="text-ink">No capability.</strong> Nothing is read when the program runs, so <C>title()</C> needs no <C>Fs</C>: a pure function and a contract may embed.</li>
      </ul>
      <CodeBlock code={assets.files[0].code} file="kavach.toml" lang="toml" />
      <CodeBlock code={assets.files[1].code} file="assets/help.txt" lang="text" />
      <CodeBlock code={assets.files[2].code} file="assets/name.txt" lang="text" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="tests/conformance/10-modules/embedded-paths-start-at-the-package-root/src/main.kav" label="paths from the root, tested" />
        <SrcRef file="tests/conformance/10-modules/embed-dir-gives-each-file-by-its-path/src/main.kav" label="embed_dir, tested" />
        <SrcRef file="tests/conformance/10-modules/embedding-needs-no-capability/src/main.kav" label="no capability, tested" />
      </div>
      <H2>The path is checked when the program is compiled</H2>
      <P>The path must be written as text, in quotes or in backticks with no <C>{"{…}"}</C>, so the compiler knows it. A variable or a filled-in template is refused:</P>
      <Ex name="embed/not-text.fails" />
      <P>Paths stay inside the package, written with <C>/</C> on every system. An absolute path, a <C>\</C>, or a <C>..</C> that leaves the root is refused, so a dependency can&apos;t read your files or your home folder:</P>
      <Ex name="embed/leaves.fails" />
      <P>A missing file is a compile error that names the path and the folder it was looked in:</P>
      <Ex name="embed/missing.fails" />
      <P>
        Each of these errors has the code <C>embedded-file</C>, so a tool can act on the kind without reading the
        wording (<Link href="/docs/tools/the-kavach-command/check/">kavach check</Link>):
      </P>
      <Terminal session={missingJson.output ?? ""} />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>A folder given to <C>embed</C> or <C>embed_text</C> is refused too, and so is a file given to <C>embed_dir</C>.</li>
        <li><C>embed_text</C> needs UTF-8. A file that isn&apos;t is refused, naming the place of its first wrong byte; <C>embed</C> takes it as <C>Bytes</C>.</li>
        <li>A call that reads more than 16 MiB gets a warning, as a large executable is slow to copy and start. It still builds.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="compiler/checker/src/embeds.rs" line={35} symbol="embed_call" label="the path must be text" />
        <SrcRef file="compiler/driver/src/embeds.rs" line={153} symbol="parts" label="paths stay inside" />
        <SrcRef file="compiler/driver/src/embeds.rs" line={202} symbol="read_one" label="reading each file" />
        <SrcRef file="tests/conformance/10-modules/embedded-paths-are-written-as-text.kav" label="written as text, tested" />
        <SrcRef file="tests/conformance/10-modules/embedded-paths-stay-inside-the-package.kav" label="inside the package, tested" />
        <SrcRef file="tests/conformance/10-modules/a-missing-embedded-file-is-a-compile-error.kav" label="a missing file, tested" />
        <SrcRef file="docs/spec/13-ai-tooling/06-errors-with-fixes.md" label="spec 13 · the embedded-file code" />
      </div>
      <H2>Inside the executable</H2>
      <P>
        <C>kavach run</C> reads each file while it checks the program. A built executable holds the bytes in its
        read-only data and never opens the file: a <C>Bytes</C> from <C>embed</C> reads them there, with no copy.{" "}
        <C>embed_text</C> makes a new <C>String</C> each time the expression runs, as a text literal does.
      </P>
      <P>
        The files are part of the build: <C>kavach run --watch</C> and <C>--hot</C> run the program again when one
        changes, saying which (<Link href="/docs/tools/the-kavach-command/watch-and-hot/">watch and hot</Link>).
      </P>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={`docs/spec/${EMBED}`} label="spec 10.16 · embedded files" />
        <SrcRef file="docs/decisions/0152-embedded-files.md" label="decision 0152" />
        <SrcRef file="tools/cli/tests/embeds.rs" line={56} symbol="a_built_program_holds_its_embedded_files" label="in a built program, tested" />
      </div>
    </>
  ),
};
