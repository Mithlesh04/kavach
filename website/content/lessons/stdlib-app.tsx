import Link from "next/link";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import type { LessonDoc } from "@/lib/chapter";
import { specTables } from "@/lib/spec-tables";
import { Ex, H2, Note, P, SpecCode } from "./parts";
import { Table } from "./spec-table";

// ---------- Desktop Apps ----------
//
// Spec 14.30. Its folders are made in the real home folder and its
// dialogs open on the screen, so this site shows them from the spec and
// runs only the compile error. Its two tables have no headings, so each
// is picked by its place and checked by its first row.

const FILE = "14-standard-library/30-app.md";

function AppTable({ n, first }: { n: number; first: string }) {
  const t = specTables(FILE, "14.30")[n];
  if (!t || !t.rows[0][0].includes(first)) throw new Error(`spec 14.30: table ${n} no longer starts with ${first}`);
  return <Table header={t.header} rows={t.rows} wrapFirst />;
}

export const appDoc: LessonDoc = {
  lead: "std.app gives a desktop program or game what it needs from the system: its own folders for saves, settings and caches, a crash report when it crashes, and the system's file and message dialogs.",
  simple: <>Every desktop program needs a place to keep its saves and settings, and every system has its own place for them. <C>std.app</C> finds the right one on Windows, Linux and macOS, writes a note when the program crashes, and shows the usual &quot;Open file&quot; box.</>,
  minutes: 5,
  before: ["standard-library/files", "standard-library/windows"],
  body: (
    <>
      <P>
        A game finds its save folder, turns on crash reports, and asks which level to load. It makes folders and shows a
        dialog, so it is shown here, not run:
      </P>
      <SpecCode file={FILE} number="14.30" text={"app.data_dir("} name="main.kav" />
      <H2>The program&apos;s folders</H2>
      <P>
        Each takes the program&apos;s name and gives the folder for it on this system, made with its parents if it is
        missing. So they need <C>Fs.write</C>:
      </P>
      <AppTable n={0} first="app.data_dir" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>AppError.Unavailable(reason)</C>: the system gives no such folder, as for some services with no home folder, or it can&apos;t be made.</li>
      </ul>
      <P>
        The name is a program&apos;s name, not a path. An empty name, <C>.</C>, <C>..</C>, or one holding <C>/</C> or{" "}
        <C>\</C> is <C>Unavailable</C> too, before any folder is made:
      </P>
      <Ex name="app/bad-name" />
      <P>
        On the fake file system, a folder is the path <C>/fake/data/name</C> (or <C>config</C>, <C>cache</C>) and
        none is made. The tests <C>kavach test</C> writes get it, and so does a <C>test</C> block with{" "}
        <Link href="/docs/errors/testing/fakes/">with Fs = fake</Link>:
      </P>
      <Ex name="app/fake-folders.test" />
      <H2>Crash reports</H2>
      <P>
        After <C>app.crash_reports(folder)</C>, a panic that ends the program also writes a file{" "}
        <C>crash-&lt;time&gt;.txt</C> into the folder: the message, where it happened, the functions that were running,
        the program, Kavach&apos;s version, the system and the time. A player can send it to you. See{" "}
        <Link href="/docs/errors/panics/">Panics</Link>.
      </P>
      <P>The functions are listed innermost first, each with where it is defined, after the line that panicked:</P>
      <SpecCode file={FILE} number="14.30" text={"in price_of"} name="crash-<time>.txt" lang="text" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>
          A built program finds them by walking its stack, with a table of its functions that <C>kavach build</C>{" "}
          writes. So they cost nothing until a panic.
        </li>
        <li>A function the compiler inlined into its caller has no frame of its own, so it isn&apos;t listed.</li>
        <li>This holds however the program runs: <C>kavach run</C>, <C>run --native</C> and the built program.</li>
        <li>
          <C>program:</C> is the main file&apos;s name without <C>.kav</C>, as <C>cli.parse</C>&apos;s usage names it:{" "}
          <C>shop</C> for <C>shop.kav</C>, and <C>main</C> in a project. Never <C>kavach</C> or the path of the
          executable.
        </li>
      </ul>
      <SrcRef file="tests/conformance/14-standard-library/app-a-crash-report-names-the-program.kav" label="the program's name, tested" />
      <H2>Dialogs</H2>
      <P>
        Each shows the system&apos;s own dialog and waits for the person. A dialog is a window, so it needs{" "}
        <C>Window</C>:
      </P>
      <AppTable n={1} first="app.open_file" />
      <Ex name="app/dialog-needs-window.fails" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>A dialog gives a path the person chose; reading or writing it still needs <C>Fs</C>.</li>
        <li>On a machine with no screen, a dialog gives <C>none</C>, or <C>false</C> for <C>confirm</C>.</li>
        <li>Under <C>kavach test</C>, with <C>Window</C> faked, a dialog shows nothing and the person cancels: it gives <C>none</C>, or <C>false</C> for <C>confirm</C>. See <Link href="/docs/errors/testing/windows-in-tests/">Windows in tests</Link>.</li>
      </ul>
      <H2>File types</H2>
      <P>
        A <C>Filter(name:, extensions:)</C> names a kind of file and its extensions, without the dot. Given filters,
        the open and save dialogs list them in order, the first chosen at first, and show only the files of the
        chosen one. With none, they show every file. A dialog waits for a person, so this program is shown here, not
        run:
      </P>
      <Ex name="app/dialog-filters.shown" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="stdlib/app/app.kav" line={39} symbol="pub type Filter" />
        <SrcRef file="stdlib/app/app.kav" line={46} symbol="pub fn open_file" />
        <SrcRef file="tests/conformance/14-standard-library/app-file-dialogs-take-filters.kav" label="filters, tested" />
      </div>
      <Note>
        An executable&apos;s icon is set in <C>kavach.toml</C>: see{" "}
        <Link href="/docs/tools/the-kavach-command/build/">kavach build</Link>. Not yet: the line of each call in a crash report.
      </Note>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={`docs/spec/${FILE}`} label="spec 14.30 · std.app" />
        <SrcRef file="tests/conformance/14-standard-library/dialogs-need-window.kav" label="Window, tested" />
        <SrcRef file="tools/cli/tests/app.rs" label="folders and crash reports, tested" />
        <SrcRef file="stdlib/app/app.kav" label="app.kav" />
        <SrcRef file="docs/decisions/0118-app-folders-crash-reports-and-dialogs.md" label="decision 0118" />
      </div>
    </>
  ),
};
