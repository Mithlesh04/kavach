import Link from "next/link";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import type { LessonDoc } from "@/lib/chapter";
import { specTables } from "@/lib/spec-tables";
import { Ex, Files, H2, Note, P, SpecCode } from "./parts";
import { Table } from "./spec-table";

// ---------- Desktop Apps ----------
//
// Spec 14.30. Its folders are made in the real home folder and its
// dialogs open on the screen, so this site shows them from the spec and
// runs only the compile error, the refused names and app.folder. Keeping the screen
// awake, opening links, notifications and the tray icon act on the
// machine, so their samples are .shown. Its tables have no headings, so each
// is picked by its place and checked by its first row.

const FILE = "14-standard-library/30-app.md";

function AppTable({ n, first }: { n: number; first: string }) {
  const t = specTables(FILE, "14.30")[n];
  if (!t || !t.rows[0][0].includes(first)) throw new Error(`spec 14.30: table ${n} no longer starts with ${first}`);
  return <Table header={t.header} rows={t.rows} wrapFirst />;
}

export const appDoc: LessonDoc = {
  lead: "std.app gives a desktop program or game what it needs from the system: its own folders for saves, settings and caches, the folder it runs from, a crash report when it crashes, the system's file and message dialogs, keeping the screen awake, opening links and files with the person's own programs, notifications, the person's languages and region, the system's secret store, and an icon in the system's tray.",
  simple: <>Every desktop program needs a place to keep its saves and settings, and every system has its own place for them. <C>std.app</C> finds the right one on Windows, Linux and macOS, writes a note when the program crashes, and shows the usual &quot;Open file&quot; box.</>,
  minutes: 11,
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
        The name is one plain folder name, the same on every system, not a path. An empty name, <C>.</C>,{" "}
        <C>..</C>, or one holding <C>/</C>, <C>\</C> or <C>:</C> is <C>Unavailable</C> too, before any folder is
        made. So <C>D:saves</C>, which on Windows names a folder on the <C>D:</C> drive, is refused on every system:
      </P>
      <Ex name="app/bad-name" />
      <P>
        On the fake file system, a folder is the path <C>/fake/data/name</C> (or <C>config</C>, <C>cache</C>) and
        none is made. The tests <C>kavach test</C> writes get it, and so does a <C>test</C> block with{" "}
        <Link href="/docs/errors/testing/fakes/">with Fs = fake</Link>:
      </P>
      <Ex name="app/fake-folders.test" />
      <H2>The program&apos;s own folder</H2>
      <P>
        <C>app.folder()</C> gives the folder the running program comes from, so it finds the files shipped beside it,
        such as a game&apos;s <C>content/</C> folder. For a built program it is the folder of its executable. Under{" "}
        <C>kavach run</C>, <C>run --native</C> and <C>kavach test</C> it is the package&apos;s root, the folder with its{" "}
        <C>kavach.toml</C>, so <C>content/</C> is in the same place before and after the program is built and shipped.
        Here <C>content/level-1.txt</C> sits next to <C>kavach.toml</C>:
      </P>
      <Files name="app/folder" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>The path is absolute, with no separator at its end. For a lone file, it is the file&apos;s own folder.</li>
        <li>It reads no file and makes none. It needs <C>Env</C>, as the program&apos;s arguments do.</li>
        <li>In a macOS app it is <C>Contents/MacOS</C>, so shipped files are at <C>../Resources</C> from it. Where the system can&apos;t say where the executable is, it is the working folder.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="stdlib/app/app.kav" line={44} symbol="pub fn folder" />
      </div>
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
        <li>Only the task that shows a dialog waits. The program&apos;s other tasks go on, and its windows keep drawing.</li>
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
        <SrcRef file="stdlib/app/app.kav" line={48} symbol="pub type Filter" />
        <SrcRef file="stdlib/app/app.kav" line={55} symbol="pub fn open_file" />
        <SrcRef file="tests/conformance/14-standard-library/app-file-dialogs-take-filters.kav" label="filters, tested" />
      </div>
      <H2>Languages and region</H2>
      <P>
        What the person chose for their desktop, so a program can show its text in their language. They need{" "}
        <C>System</C>: with the machine&apos;s other details, they help tell people apart. They read this machine, so
        this program is shown here, not run:
      </P>
      <Ex name="app/languages.shown" />
      <AppTable n={2} first="app.languages" />
      <AppTable n={3} first="Windows" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>A POSIX locale is read as a tag: <C>en_IN.UTF-8</C> is <C>en-IN</C>, without its character set and <C>@</C> variant. <C>C</C> and <C>POSIX</C> name no language. As in GNU gettext, <C>LANGUAGE</C> counts only when the locale is a language&apos;s.</li>
        <li>A tag appears once, at its first place.</li>
        <li>Writing dates, numbers and money as a region does is left to packages: these give only what the person chose.</li>
        <li>Under <C>kavach test</C>, with <C>System</C> faked, the languages are <C>[&quot;en-US&quot;]</C> and the region is <C>US</C>.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="stdlib/app/app.kav" line={93} symbol="pub fn languages" />
        <SrcRef file="stdlib/app/app.kav" line={99} symbol="pub fn region" />
        <SrcRef file="runtime/process/src/locale.rs" line={68} symbol="languages" label="read from the system" />
        <SrcRef file="tests/conformance/14-standard-library/app-languages-are-tags-most-preferred-first.kav" label="tags, tested" />
        <SrcRef file="tests/conformance/14-standard-library/app-languages-and-region-need-system.kav" label="needs System, tested" />
        <SrcRef file="tests/conformance/14-standard-library/app-languages-and-region-are-fake-under-test.kav" label="under test, tested" />
      </div>
      <H2>Keeping the screen awake</H2>
      <P>
        While a video plays or a slide show runs, nobody touches the keyboard or the mouse, so the system would dim the
        screen, turn it off or put the machine to sleep. <C>app.keep_awake(true)</C> asks it not to, until{" "}
        <C>app.keep_awake(false)</C> or the program&apos;s end. It needs <C>Window</C>, as it is about what the screen
        shows. It changes how this machine behaves, so this program is shown here, not run:
      </P>
      <Ex name="app/keep-awake.shown" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>The screen stays lit and the machine awake. Nothing else changes: the person can still lock the screen, close a laptop&apos;s lid or choose sleep, and no setting is changed.</li>
        <li>The last call wins. Calls are not counted, so one <C>keep_awake(false)</C> undoes two <C>keep_awake(true)</C>.</li>
        <li>It gives nothing and never fails: where the system can&apos;t keep the screen awake, the call does nothing.</li>
        <li>Under <C>kavach test</C>, with <C>Window</C> faked, it does nothing.</li>
      </ul>
      <AppTable n={4} first="Windows" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="stdlib/app/app.kav" line={104} symbol="pub fn keep_awake" />
        <SrcRef file="runtime/process/src/awake.rs" line={23} symbol="keep" label="asked of the system" />
        <SrcRef file="tests/conformance/14-standard-library/app-keep-awake-needs-window.kav" label="needs Window, tested" />
        <SrcRef file="tests/conformance/14-standard-library/app-keep-awake-does-nothing-under-test.kav" label="under test, tested" />
      </div>
      <H2>Opening links and files</H2>
      <P>
        <C>app.open(target)</C> hands a link or a file to the program the person chose for it: a web page to their
        browser, a <C>mailto:</C> link to their mail program, a PDF to their PDF reader. It needs <C>Process</C>, as it
        starts another program, and opening a program&apos;s file runs that program. It opens things on this machine,
        so this program is shown here, not run:
      </P>
      <Ex name="app/open.shown" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>
          <C>target</C> is a link whose scheme is <C>http</C>, <C>https</C> or <C>mailto</C>, in any case, or the path
          of a file or folder, relative to the folder the program runs in. Any other scheme fails, as a scheme can start
          any program installed for it: the second call above fails with{" "}
          <C>{"Unavailable(reason: \"`ftp:` isn't opened: only http, https, mailto and files are\")"}</C>. A{" "}
          <C>file:</C> link is refused too: a file is given by its path.
        </li>
        <li>A scheme is a letter, then letters, digits, <C>+</C>, <C>-</C> and <C>.</C>, then <C>:</C>. One letter alone is a Windows drive, so <C>C:\notes.txt</C> is a path. A file whose name looks like a link, as <C>notes:1</C>, is written <C>./notes:1</C>.</li>
        <li>An empty target fails with <C>Unavailable</C>.</li>
        <li>Inside a function that allows only some programs (<C>uses Process(&quot;git&quot;)</C>), it fails with <C>Unavailable</C>, its reason naming <C>Process</C>: the system&apos;s program may be any.</li>
        <li>It gives back once the system was asked. It doesn&apos;t wait for the program, nor say whether the program opened the file. Windows asks its shell, which fails with <C>Unavailable</C> when there is no such file or no program opens its kind. Linux starts <C>xdg-open</C> and macOS <C>open</C>, which fail only when they are missing.</li>
        <li>Under <C>kavach test</C> nothing is opened: <C>app.open</C> checks its target as above, then gives back as if the system had opened it. A <C>test</C> block given <C>Process</C> opens nothing either.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="stdlib/app/app.kav" line={111} symbol="pub fn open" />
        <SrcRef file="runtime/process/src/open.rs" line={40} symbol="refused" label="which targets are refused" />
        <SrcRef file="runtime/process/src/open.rs" line={90} symbol="open" label="handed to the system" />
        <SrcRef file="tests/conformance/14-standard-library/app-open-refuses-other-schemes.kav" label="other schemes, tested" />
        <SrcRef file="tests/conformance/14-standard-library/app-open-in-a-narrowed-process-fails.kav" label="narrowed Process, tested" />
        <SrcRef file="tests/conformance/14-standard-library/app-open-needs-process.kav" label="needs Process, tested" />
        <SrcRef file="tests/conformance/14-standard-library/app-open-opens-nothing-under-test.kav" label="under test, tested" />
      </div>
      <H2>Notifications</H2>
      <P>
        <C>app.notify(title, text)</C> shows a short message among the system&apos;s notifications, as a chat program
        says a message came or a long job says it is done. The person sees it even when the program&apos;s window is
        hidden or behind others. It needs <C>Window</C>, as it shows something on the screen. It can fail, so a program
        can fall back to a dialog. It shows a real notification, so this program is shown here, not run:
      </P>
      <Ex name="app/notify.shown" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>title</C> is the first line, in bold where the system shows it so, and <C>text</C> the lines under it. Both are plain text: a <C>&lt;</C> or <C>&amp;</C> is shown as it is, never read as markup. Control characters other than tabs and line breaks are left out.</li>
        <li>It gives back once the system has the notification. It doesn&apos;t wait for the person, nor say whether they saw it: when they turned off the program&apos;s notifications, or chose &quot;do not disturb&quot;, they see nothing, and the call still succeeds.</li>
        <li>It fails with <C>Unavailable</C> where the system can&apos;t show notifications: where they aren&apos;t built yet (below), or when the system refuses.</li>
        <li>Clicking a notification, buttons, pictures, sounds, and changing or removing one already shown are not part of it.</li>
        <li>Under <C>kavach test</C>, with <C>Window</C> faked, it shows nothing, records nothing and succeeds.</li>
      </ul>
      <AppTable n={5} first="Windows" />
      <P>
        On Windows, the program&apos;s first notification leaves one key under <C>HKEY_CURRENT_USER</C>, and it stays after
        the program is removed. Under <C>kavach run</C> the name in it is <C>kavach</C>.
      </P>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="stdlib/app/app.kav" line={118} symbol="pub fn notify" />
        <SrcRef file="runtime/process/src/notify.rs" line={65} symbol="toast_xml" label="the text, escaped" />
        <SrcRef file="runtime/process/src/notify_windows.rs" line={111} symbol="register" label="the name Windows knows" />
        <SrcRef file="docs/decisions/0199-notifications-by-hand.md" label="decision 0199 (proposed)" />
        <SrcRef file="tests/conformance/14-standard-library/app-notify-needs-window.kav" label="needs Window, tested" />
        <SrcRef file="tests/conformance/14-standard-library/app-notify-shows-nothing-under-test.kav" label="under test, tested" />
      </div>
      <H2>The system&apos;s secret store</H2>
      <P>
        A password, token or key a program keeps for the person belongs in the store the system keeps for them, locked
        with their login, not in a file of the program&apos;s. These need{" "}
        <Link href="/docs/agents/capabilities/">Keychain</Link>, as what a person keeps there is private. They reach
        the machine&apos;s store, so this program is shown here, not run:
      </P>
      <Ex name="app/secrets.shown" />
      <AppTable n={6} first="app.secret_get" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>service</C> names the program or site the value is for (<C>Skyfall</C>, <C>api.example.com</C>), and <C>name</C> whose it is: a user name, an e-mail address, <C>token</C>. Neither may be empty or hold a NUL, and <C>service</C> holds no <C>/</C>. A <C>value</C> is at most 2,560 bytes in UTF-8 on every system. Anything else fails with <C>Unavailable</C>, before the store is asked.</li>
        <li><C>value</C> is a <C>secret</C> parameter, and the value given back is a secret, so neither reaches <C>print</C> or a log unseen. See <Link href="/docs/agents/secrets/">Secrets</Link>.</li>
        <li>The store is the person&apos;s: their other programs may read what is kept there, other people on the machine can&apos;t. Kavach keeps no copy.</li>
        <li>When the store is missing or locked, or the person refused, the call fails with <C>AppError.Unavailable(reason)</C>.</li>
        <li>Under <C>kavach test</C> the store is a fake in memory, empty at the start of each generated case and <C>test</C> block.</li>
      </ul>
      <AppTable n={7} first="Windows" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="stdlib/app/app.kav" line={126} symbol="pub fn secret_get" />
        <SrcRef file="runtime/process/src/keychain.rs" line={24} symbol="refused" label="which names are refused" />
        <SrcRef file="docs/decisions/0202-keychain-capability.md" label="decision 0202" />
        <SrcRef file="tests/conformance/14-standard-library/app-secrets-need-keychain.kav" label="needs Keychain, tested" />
        <SrcRef file="tests/conformance/14-standard-library/app-secret-names-are-checked.kav" label="names, tested" />
        <SrcRef file="tests/conformance/14-standard-library/app-secret-values-stay-secret.kav" label="stays secret, tested" />
        <SrcRef file="tests/conformance/14-standard-library/app-secret-store-is-faked-in-tests.kav" label="under test, tested" />
      </div>
      <H2>A tray icon</H2>
      <P>
        A program that works in the background, as a chat program or a sync tool, shows a small icon in the
        system&apos;s tray (on Windows the notification area, beside the clock), so the person can reach it while its
        window is closed. <C>app.tray(icon, tooltip)</C> shows one, and <C>tray.events(send)</C> puts each click on it
        into <C>send</C>, the sending end of a <Link href="/docs/concurrency/channels/">channel</Link>. Both need{" "}
        <C>Window</C>, as the icon is on the screen. It shows a real icon, so this program is shown here, not run:
      </P>
      <Ex name="app/tray.shown" />
      <AppTable n={8} first="app.tray" />
      <P>Each click is a <C>TrayEvent</C>:</P>
      <AppTable n={9} first="Clicked" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>The icon is at most 256 by 256 pixels; the system scales it to the tray&apos;s size, so a square picture of 32 or 64 pixels looks sharp. Its opacity is kept. A larger one fails with <C>{"Unavailable(reason: \"a tray icon is at most 256 by 256 pixels\")"}</C> before the system is asked.</li>
        <li><C>tooltip</C> is plain text. Windows shows at most 127 UTF-16 units of it, so a longer one is cut there, never inside a character.</li>
        <li>The icon stays while its <C>Tray</C> lives, and goes when the <C>Tray</C> drops. A program may show several, each with its own <C>Tray</C>. A program ended without its drops (<C>cli.exit</C>, Ctrl+C) leaves its icon until the pointer passes over it, when Windows removes it.</li>
        <li>Call <C>events</C> once for each tray: a click goes to one call only. While <C>send</C> is full, the clicks wait in order; none is lost.</li>
        <li>When the system&apos;s tray starts again (on Windows, when Explorer restarts), the icon is shown again.</li>
        <li>Under <C>kavach test</C>, with <C>Window</C> faked, nothing is shown: <C>app.tray</C> checks its icon, then <C>events</C> gives the clicks a <C>test</C> block scripted with <C>with Window = fake(tray: [...])</C>, and closes <C>send</C>. A generated case scripts none, so <C>send</C> closes at once.</li>
      </ul>
      <AppTable n={10} first="Windows" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="stdlib/app/tray.kav" line={17} symbol="TrayEvent" />
        <SrcRef file="stdlib/app/tray.kav" line={41} symbol="pub fn tray" />
        <SrcRef file="stdlib/app/tray.kav" line={25} symbol="events" />
        <SrcRef file="runtime/process/src/tray.rs" line={66} symbol="open" label="handed to the system" />
        <SrcRef file="docs/decisions/0205-tray-icon-by-hand.md" label="decision 0205" />
        <SrcRef file="tests/conformance/14-standard-library/app-tray-needs-window.kav" label="needs Window, tested" />
        <SrcRef file="tests/conformance/14-standard-library/app-tray-icons-are-at-most-256-pixels.kav" label="256 pixels, tested" />
        <SrcRef file="tests/conformance/14-standard-library/app-tray-clicks-come-in-the-order-scripted.kav" label="clicks in order, tested" />
      </div>
      <Note>
        Not yet: changing a tray&apos;s icon or tooltip while it shows, a menu of its own, and balloon messages.
      </Note>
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
