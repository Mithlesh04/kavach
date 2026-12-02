import Link from "next/link";
import { CodeBlock } from "@/components/code-block";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import { Terminal } from "@/components/terminal";
import type { LessonDoc } from "@/lib/chapter";
import { loadProject } from "@/lib/samples";
import { specListAfter, specTables } from "@/lib/spec-tables";
import { H2, P, SpecCode } from "./parts";
import { Cell, Table } from "./spec-table";

// ---------- Shipping an App ----------

const SHIP = "10-modules-and-packages/17-shipping-an-app.md";

/** The table of spec 10.17 whose first column is headed `first`. */
function shipTable(first: string) {
  const t = specTables(SHIP, "10.17").find((x) => x.header[0] === first);
  if (!t) throw new Error(`spec 10.17: no table headed ${first}`);
  return <Table header={t.header} rows={t.rows} />;
}

const notes = loadProject("ship/notes", ["kavach.toml", "src/main.kav"]);
const badName = loadProject("ship/bad-name.fails", ["kavach.toml"]);
const checks = specListAfter(SHIP, "10.17", "The settings are checked each time");

export const shipDoc: LessonDoc = {
  lead: "kavach build gives a desktop program its name, version, company and icon, and kavach build --bundle writes it as an app: a .desktop file on Linux, an .app folder on macOS.",
  simple: <>An executable alone is like a parcel with no label. These settings write the label: the program&apos;s name, its maker and its version, and on Linux and macOS the menu entry or app folder that puts it where people look for it.</>,
  minutes: 5,
  before: ["tools/the-kavach-command/build", "tools/settings"],
  body: (
    <>
      <P>Everything comes from <C>kavach.toml</C>: a <C>description</C> under <C>[package]</C>, and the rest under <C>[build]</C>:</P>
      <CodeBlock code={notes.files[0].code} file="kavach.toml" lang="toml" />
      {shipTable("Setting")}
      <P>
        <C>icon</C> and <C>console</C> are taught with <Link href="/docs/tools/the-kavach-command/build/">kavach build</Link>.
        A program built from one file has no <C>kavach.toml</C>: its name, and so its display name, is the file&apos;s name.
      </P>
      <H2>Checked on every system</H2>
      <P>Each <C>kavach build</C> checks the settings, on every system, so a project that builds on one system builds on the others:</P>
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        {checks.map((c) => <li key={c}><Cell text={c} /></li>)}
      </ul>
      <P>A setting that breaks one is an error that names it, and nothing is built:</P>
      <CodeBlock code={badName.files[0].code} file="kavach.toml" lang="toml" />
      <Terminal session={badName.output ?? ""} />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="compiler/backend/cranelift/src/app_info.rs" line={67} symbol="check" label="the checks" />
        <SrcRef file="compiler/backend/cranelift/src/app_info.rs" line={241} symbol="the_settings_are_checked" label="tested" />
      </div>
      <H2>Version information on Windows</H2>
      <P>
        Every executable <C>kavach build</C> writes on Windows carries version information. Explorer shows it under
        Properties, Details, and Task Manager names the program by its description:
      </P>
      {shipTable("Explorer shows")}
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>A field whose setting has no value is left out.</li>
        <li>Windows also keeps a version as four numbers: the leading numbers of <C>version</C>. <C>1.2.0-beta</C> is 1.2.0.0, and the text <C>1.2.0-beta</C> is shown as it is. A version with no leading number is 0.0.0.0.</li>
        <li>It goes in the same resource as the icon and the manifest, so no Windows SDK is needed.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="compiler/backend/cranelift/src/app_info.rs" line={123} symbol="version_resource" label="what is written" />
        <SrcRef file="compiler/backend/cranelift/src/app_info.rs" line={104} symbol="numbers" label="the four numbers" />
      </div>
      <H2>An app: kavach build --bundle</H2>
      <P>
        <C>--bundle</C> writes the program as an app for the system it is built on. Everything goes in one folder:{" "}
        <C>.kavach/bundle/</C> for a project, the current folder for one file, or the folder <C>-o</C> names. Built on
        Windows, the bundle is the executable, with its icon and version information inside:
      </P>
      <Terminal session={notes.output ?? ""} />
      {shipTable("System")}
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>File names come from the package&apos;s <C>name</C>; the macOS app folder is named after <C>display_name</C>.</li>
        <li>Without <C>[build] icon</C>, there is no icon file, and nothing names one.</li>
        <li>A bundle is for the system it is built on, as the program inside it is. A Linux or macOS bundle is built on Linux or macOS.</li>
        <li><C>--compress</C> packs the program inside the bundle.</li>
      </ul>
      <H2>Linux: a .desktop file</H2>
      <P>The desktop&apos;s menus list programs from <C>.desktop</C> files. For the settings above, Kavach writes:</P>
      <SpecCode file={SHIP} number="10.17" text="[Desktop Entry]" name="notes.desktop" lang="text" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>Comment</C>, <C>Icon</C> and <C>Categories</C> are left out when there is no description, icon or category.</li>
        <li><C>Terminal</C> is <C>true</C> unless <C>console = false</C>: a console program opens in a terminal.</li>
        <li><C>Exec</C> and <C>Icon</C> name the files without a folder, as the desktop looks for them where they are installed.</li>
        <li>To install the app for one user, copy <C>notes</C> to a folder on <C>PATH</C> (such as <C>~/.local/bin</C>), <C>notes.desktop</C> to <C>~/.local/share/applications</C>, and <C>notes.png</C> to <C>~/.local/share/icons</C>.</li>
      </ul>
      <H2>macOS: an .app folder</H2>
      <P>macOS shows a folder whose name ends in <C>.app</C> as one app. Its <C>Info.plist</C> says what the app is:</P>
      {shipTable("Key")}
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>The icon goes in an <C>.icns</C> file that holds the PNG as it is, so for a macOS bundle the icon must be square, with a side of 16, 32, 64, 128 or 256 pixels. Another size is an error.</li>
        <li>The default identifier, <C>local.notes</C>, can&apos;t clash with a real company&apos;s, as no one owns the domain <C>local</C>. Set your own before you ship.</li>
        <li>Kavach doesn&apos;t sign the app. macOS asks people to confirm before they first open an app that isn&apos;t signed.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={`docs/spec/${SHIP}`} label="spec 10.17 · shipping an app" />
        <SrcRef file="docs/decisions/0156-app-bundles-and-version-information.md" label="decision 0156" />
        <SrcRef file="compiler/backend/cranelift/src/bundle.rs" line={44} symbol="bundle" label="each system's folder" />
        <SrcRef file="compiler/backend/cranelift/src/bundle.rs" line={103} symbol="desktop_entry" label="the .desktop file" />
        <SrcRef file="compiler/backend/cranelift/src/bundle.rs" line={155} symbol="info_plist" label="the Info.plist" />
        <SrcRef file="compiler/backend/cranelift/src/bundle_tests.rs" line={37} symbol="the_desktop_entry_is_the_one_the_spec_shows" label="the spec's .desktop, tested" />
        <SrcRef file="tools/cli/tests/windows_resources.rs" line={298} symbol="a_bundle_holds_the_app_for_this_system" label="a bundle on each system, tested" />
      </div>
    </>
  ),
};
