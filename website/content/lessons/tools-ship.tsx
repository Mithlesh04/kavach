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

/** The table of spec 10.17 whose first column is headed `first`, under `heading` when given. */
function shipTable(first: string, heading?: string) {
  const t = specTables(SHIP, "10.17").find((x) => x.header[0] === first && (heading === undefined || x.heading === heading));
  if (!t) throw new Error(`spec 10.17: no table headed ${first}`);
  return <Table header={t.header} rows={t.rows} />;
}

const notes = loadProject("ship/notes", ["kavach.toml", "src/main.kav"]);
const badName = loadProject("ship/bad-name.fails", ["kavach.toml"]);
const checks = specListAfter(SHIP, "10.17", "are checked by every command that reads the project");
const links = loadProject("ship/links", ["kavach.toml", "src/main.kav"]);
const badScheme = loadProject("ship/bad-scheme.fails", ["kavach.toml"]);
const opens = specListAfter(SHIP, "10.17", "They are checked with the other settings");

export const shipDoc: LessonDoc = {
  lead: "kavach build gives a desktop program its name, version, company and icon, and kavach build --bundle writes it as an app: a .desktop file on Linux, an .app folder on macOS. The program needs only what the system already has.",
  simple: <>An executable alone is like a parcel with no label. These settings write the label: the program&apos;s name, its maker and its version, and on Linux and macOS the menu entry or app folder that puts it where people look for it.</>,
  minutes: 7,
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
      <P>
        The settings, and <C>[build] icon</C>, are checked by every command that reads the project (<C>check</C>,{" "}
        <C>run</C>, <C>test</C> and <C>build</C>), on every system. So a project that builds on one system builds on
        the others, and a mistake shows before the first build:
      </P>
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        {checks.map((c) => <li key={c}><Cell text={c} /></li>)}
      </ul>
      <P>A setting that breaks one is an error that names it, and nothing is built or run:</P>
      <CodeBlock code={badName.files[0].code} file="kavach.toml" lang="toml" />
      <Terminal session={badName.output ?? ""} />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="compiler/link/src/app_info.rs" line={74} symbol="check" label="the checks" />
        <SrcRef file="compiler/link/src/app_info.rs" line={248} symbol="the_settings_are_checked" label="tested" />
        <SrcRef file="tools/cli/tests/windows_resources.rs" line={380} symbol="every_command_checks_the_app_settings" label="every command checks them, tested" />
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
        <SrcRef file="compiler/link/src/app_info.rs" line={130} symbol="version_resource" label="what is written" />
        <SrcRef file="compiler/link/src/app_info.rs" line={111} symbol="numbers" label="the four numbers" />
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
        <SrcRef file="compiler/link/src/bundle.rs" line={45} symbol="bundle" label="each system's folder" />
        <SrcRef file="compiler/link/src/bundle.rs" line={107} symbol="desktop_entry" label="the .desktop file" />
        <SrcRef file="compiler/link/src/bundle.rs" line={166} symbol="info_plist" label="the Info.plist" />
        <SrcRef file="compiler/link/src/bundle_tests.rs" line={39} symbol="the_desktop_entry_is_the_one_the_spec_shows" label="the spec's .desktop, tested" />
        <SrcRef file="tools/cli/tests/windows_resources.rs" line={300} symbol="a_bundle_holds_the_app_for_this_system" label="a bundle on each system, tested" />
      </div>
      <H2>Links and files the app opens</H2>
      <P>
        An app can say which links and which kinds of file it opens. The desktop then starts it when someone clicks
        a <C>notes:</C> link or opens a <C>.note</C> file, and gives it the link, or the file&apos;s path, as an
        argument. The program reads it with <Link href="/docs/standard-library/command-line-programs/arguments/">cli.args()</Link>,
        as any other argument:
      </P>
      <CodeBlock code={links.files[0].code} file="kavach.toml" lang="toml" />
      <CodeBlock code={links.files[1].code} file="src/main.kav" />
      <Terminal session={links.output ?? ""} />
      {shipTable("Setting", "Links and files the app opens")}
      <P>They are checked with the other settings, on every system:</P>
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        {opens.map((c) => <li key={c}><Cell text={c} /></li>)}
      </ul>
      <CodeBlock code={badScheme.files[0].code} file="kavach.toml" lang="toml" />
      <Terminal session={badScheme.output ?? ""} />
      <P>Each system is told in its own way:</P>
      {shipTable("System", "Links and files the app opens")}
      <P>On Linux, <C>notes.desktop</C> gains a <C>MimeType</C> line, and <C>Exec</C> says where the link or file goes:</P>
      <SpecCode file={SHIP} number="10.17" text="MimeType=x-scheme-handler/notes" name="notes.desktop" lang="text" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>The scheme <C>notes</C> is the type <C>x-scheme-handler/notes</C>.</li>
        <li>Each file type is a new type of the app&apos;s own, <C>application/x-&lt;identifier&gt;-&lt;extension&gt;</C>, named after its first extension. <C>notes.xml</C> tells the system which files have it:</li>
      </ul>
      <SpecCode file={SHIP} number="10.17" text="<mime-info" name="notes.xml" lang="text" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>Exec</C> ends in <C>%u</C> when the app opens links, and in <C>%f</C> when it opens only files. The desktop starts the program once for each link or file. With <C>%u</C>, a desktop may give a file as a <C>file:</C> URL instead of its path, so an app that opens both reads both.</li>
        <li>To install the types with the app, also copy <C>notes.xml</C> to <C>~/.local/share/mime/packages</C>, then run <C>update-mime-database ~/.local/share/mime</C> and <C>update-desktop-database ~/.local/share/applications</C>.</li>
        <li>An extension the system already has a type for, such as <C>png</C>, keeps the system&apos;s type, so the app isn&apos;t offered for those files.</li>
      </ul>
      <P>On macOS, <C>Info.plist</C> lists them:</P>
      {shipTable("Key of `Info.plist`")}
      <P>
        Not yet: macOS gives an app a link or a file it opens as an event, not as an argument, and Kavach doesn&apos;t
        read that event yet. On Windows, an installer writes them in the registry, and Kavach has no installer yet;
        the settings are still checked.
      </P>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={`docs/spec/${SHIP}`} label="spec 10.17 · links and files the app opens" />
        <SrcRef file="compiler/link/src/opens.rs" line={24} symbol="check" label="the checks" />
        <SrcRef file="compiler/link/src/opens.rs" line={70} symbol="mime_type" label="a file type's type" />
        <SrcRef file="compiler/link/src/opens.rs" line={99} symbol="mime_info" label="notes.xml" />
        <SrcRef file="compiler/link/src/bundle_tests.rs" line={212} symbol="the_desktop_entry_names_the_links_and_files_the_spec_shows" label="the spec's .desktop, tested" />
        <SrcRef file="compiler/link/src/bundle_tests.rs" line={272} symbol="the_info_plist_names_the_links_and_files" label="the Info.plist, tested" />
      </div>
      <H2>Exploit mitigations</H2>
      <P>
        Every program and library <C>kavach build</C> writes is linked with the system&apos;s cheap defenses against
        exploits. There is no setting to turn them off. They cost no measurable speed and almost no size, and a
        program shipped without them is easier to attack through a bug in C code it calls.
      </P>
      {shipTable("Defense")}
      <P>On Linux, <C>readelf</C> shows them on a built program:</P>
      <SpecCode file={SHIP} number="10.17" text="readelf -h -d hello" lang="text" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>A library (<C>kavach build --lib</C>) gets the same, except <C>-pie</C>: a shared library is position-independent already.</li>
        <li>On macOS, the system&apos;s linker already makes every program position-independent, with a stack that can&apos;t run as code; Kavach adds nothing there. macOS has no RELRO.</li>
        <li>A C library a package links must be built position-independent on Linux, as the system&apos;s own libraries are. One that isn&apos;t is a link error that names it.</li>
        <li>Not yet: Control Flow Guard on Windows, CET shadow stacks on x86-64, and signing.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={`docs/spec/${SHIP}`} label="spec 10.17 · exploit mitigations" />
        <SrcRef file="docs/decisions/0194-exploit-mitigations-on-by-default.md" label="decision 0194" />
        <SrcRef file="compiler/link/src/hardening.rs" line={13} label="the linker options" />
        <SrcRef file="tools/cli/tests/hardening.rs" line={19} symbol="programs_and_libraries_have_the_mitigations" label="tested" />
      </div>
      <H2>Building for Linux</H2>
      <P>
        <C>kavach build</C> makes a program for the system it runs on, so a Linux program is built on Linux. From
        Windows or macOS, build it in a Linux container (Docker or Podman), in a virtual machine, or in WSL. The build
        needs Kavach and a C linker there (<C>cc</C>, from <C>build-essential</C> on Debian and Ubuntu):
      </P>
      <SpecCode file={SHIP} number="10.17" text="docker run --rm" lang="text" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>The program links only the C library&apos;s own parts. Windows, drawing, sound and gamepads load their libraries the first time the program uses them, so the same file starts on a server with none of them. A missing one is that module&apos;s <C>Unavailable</C> error, not a program that fails to start.</li>
        <li>Build on the oldest Linux it should run on: a program runs where the C library (glibc) is as new as the one it was built with, or newer.</li>
        <li>Not yet: <C>kavach build --target</C>, to build a Linux program on Windows or macOS.</li>
      </ul>
      <H2>What a built program needs</H2>
      <P>
        An executable from <C>kavach build</C> holds the program and Kavach&apos;s run time. A person who runs it needs
        no Kavach, no Rust and no C compiler, only libraries the system already has:
      </P>
      {shipTable("", "What a built program needs")}
      <P>
        On Windows, it needs no Visual C++ redistributable, and Windows 7, 8 and 8.1 aren&apos;t supported. It imports
        only what it calls, and every DLL comes with Windows:
      </P>
      {shipTable("A program that…")}
      <P>
        On Linux, every program links <C>libc.so.6</C>, <C>libm.so.6</C>, <C>libgcc_s.so.1</C> and the loader, whatever
        it uses. Built on Ubuntu 22.04, it runs on Debian 12, Ubuntu 22.04 and Fedora 41, but not on Debian 11 or
        Ubuntu 20.04, whose glibc is older. Alpine Linux, with musl instead of glibc, runs no Kavach program. The rest
        it opens only when it uses them:
      </P>
      {shipTable("Used for")}
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={`docs/spec/${SHIP}`} label="spec 10.17 · building for Linux, what a program needs" />
        <SrcRef file="tools/cli/tests/linux_screen.rs" line={126} symbol="a_window_draws_60_frames_while_a_sound_plays" label="Linux in a container, tested" />
        <SrcRef file="docs/decisions/0151-alsa-loaded-on-first-use.md" label="decision 0151" />
      </div>
    </>
  ),
};
