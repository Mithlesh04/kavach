import Link from "next/link";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import { Terminal } from "@/components/terminal";
import type { LessonDoc } from "@/lib/chapter";
import { loadProject } from "@/lib/samples";
import { specBlockWith, specTables } from "@/lib/spec-tables";
import { H2, P, SpecCode } from "./parts";
import { Table } from "./spec-table";
import { runTable } from "./tools-cli";

const buildSpeed = runTable("Program|1.0.4 s|1.1.0 s|Faster");

// ---------- The kavach Command › build ----------

const CLI = "10-modules-and-packages/05-command-line.md";
const built = loadProject("tools/build", ["src/main.kav"]);
// The spec's own example: the commit in it changes with every compiler, so no sample could hold it still.
const versionShown = specBlockWith(CLI, "10.5", "$ kavach version");
/** What each command builds, from spec 10.5. */
function kinds() {
  const t = specTables(CLI, "10.5").find((x) => x.header[1] === "Kind");
  if (!t) throw new Error("spec 10.5: no table of debug and release builds");
  return t;
}

export const buildDoc: LessonDoc = {
  lead: "kavach build writes an executable: one file that runs your program at native speed.",
  simple: <><C>kavach build</C> is like baking dough into bread: it turns your program into one finished file that runs the program by itself.</>,
  minutes: 2,
  body: (
    <>
      <Terminal session={built.output ?? ""} />
      <P>
        In a project, the executable goes to <C>.kavach/bin/</C>, named after the project. One file,{" "}
        <C>kavach build hello.kav</C>, becomes <C>hello</C> (<C>hello.exe</C> on Windows) in the current folder;{" "}
        <C>-o</C> names it, and on Windows <C>.exe</C> is added to a name that doesn&apos;t end in it. See <Link href="/docs/speed/native-executables/">Native Executables</Link>.
      </P>
      <P>
        The program may be running while it is built again. Windows can&apos;t overwrite a running program, so there
        the old file is set aside, and a later build removes it.
      </P>
      <P>
        The files a build makes on the way, its object files and linker input, go to the project&apos;s{" "}
        <C>.kavach/tmp/</C>, so the build stays on the project&apos;s drive. Each build has a folder of its own there,
        removed when it ends; one a stopped build left behind is removed by a later build once it is a day old. A
        file in no project uses the system&apos;s temporary folder, and <C>kavach run --native</C> writes no files.{" "}
        <SrcRef file="docs/spec/10-modules-and-packages/03-project-layout.md" line={27} label="spec 10.3" />{" "}
        <SrcRef file="compiler/link/src/link.rs" line={80} symbol="pub fn build_folder" />{" "}
        <SrcRef file="tools/cli/tests/project.rs" line={314} symbol="a_build_works_in_the_project_folder" label="tested" />
      </P>
      <H2>Debug and release builds</H2>
      <P>Each command makes one kind of build:</P>
      <Table header={kinds().header} rows={kinds().rows} wrapFirst />
      <P>
        <C>kavach build --release</C> is the one to ship. What it checks, and how to change that:{" "}
        <Link href="/docs/errors/contracts/how-they-are-checked/">contracts</Link>. <C>--release</C> comes before the
        file, and goes with the other options, as in <C>kavach build --release --bundle</C>.
      </P>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={`docs/spec/${CLI}`} line={207} label="spec 10.5 · debug and release builds" />
        <SrcRef file="docs/decisions/0258-debug-and-release-builds.md" label="decision 0258" />
        <SrcRef file="tools/cli/tests/release.rs" line={137} symbol="a_warning_stops_a_release_build" label="tested" />
      </div>
      <H2>Symbols for profilers and debuggers</H2>
      <P>
        Every program and library <C>kavach build</C> writes has a symbol file beside it, with no flag:{" "}
        <C>game.pdb</C> beside <C>game.exe</C> on Windows, for Visual Studio, WinDbg, PIX, RenderDoc and Superluminal,
        and <C>game.debug</C> beside <C>game</C> on Linux, for perf, gdb and <C>addr2line</C>. With it, a profiler
        names each of the program&apos;s functions and the line each instruction came from:
      </P>
      <Terminal session={specBlockWith(CLI, "10.5", "game.debug")} />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>The executable holds only the symbol file&apos;s name, so it is as small as before, runs the same, and ships without the symbol file.</li>
        <li>A function is named as a crash report names it: <C>fib</C>. Where two functions share a name, or one has a name the system&apos;s code has (<C>main</C>), its number follows a dot: <C>main.0</C>.</li>
        <li>Line tables only: a debugger shows where the program is, steps through lines and stops at a line, but doesn&apos;t show values yet.</li>
        <li>A program built with Cranelift gets symbol names but no lines yet. macOS gets no symbol file yet.</li>
        <li>On Linux a tool looks beside the program, so a program packed with <C>--compress</C> needs the tool pointed at <C>game.debug</C> (gdb&apos;s <C>symbol-file</C>).</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={`docs/spec/${CLI}`} line={194} label="spec 10.5 · symbols" />
        <SrcRef file="docs/decisions/0213-symbols-beside-the-program.md" label="decision 0213" />
        <SrcRef file="compiler/link/src/symbols.rs" line={16} symbol="pub(crate) fn symbol_file" />
        <SrcRef file="tools/cli/tests/symbols.rs" line={45} symbol="built_programs_have_their_symbols_beside_them" label="tested" />
      </div>
      <H2>Very large programs, built in parts</H2>
      <P>
        A program of 100,000 lines of generated code or more is built in parts, at the same time, on every core. A
        test app built on a UI framework, on a server with many cores:
      </P>
      <Table header={buildSpeed.header} rows={buildSpeed.rows} />
      <P>It takes about twice the memory while building. With fewer cores it gains less, and smaller programs are built as before.</P>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/decisions/0319-a-large-program-built-in-parts.md" label="decision 0319" />
        <SrcRef file="benchmarks/run/README.md" label="the measurement" />
      </div>
      <H2>A smaller executable</H2>
      <Terminal commands session={"kavach build --compress hello.kav -o hello\n./hello"} />
      <P>
        <C>--compress</C> packs the executable without losing anything: it unpacks itself when it starts, and the
        build prints what it saved, such as <C>packed: 571 KB, 42% of 1346 KB</C>. <C>--compress=max</C> packs
        harder. Some antivirus tools distrust programs that unpack themselves, which is why packing is asked for,
        not done by default.
      </P>
      <H2>A program&apos;s version</H2>
      <P>
        Every executable carries its package&apos;s <C>name</C> and <C>version</C> from <C>kavach.toml</C>, the
        version and commit of the compiler that built it, and how it was built. <C>kavach version</C> prints them, so a
        program found on a server, or the program that trained a model, can be traced to its source and its build:
      </P>
      <Terminal session={versionShown} />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>
          The third line says when <C>kavach build</C> ran, in UTC; the system the program is for, as{" "}
          <C>&lt;processor&gt;-&lt;system&gt;</C> (<C>x86_64-windows</C>, <C>aarch64-macos</C>); and the options that
          change what is built: <C>--release</C>, <C>--tracy</C>, <C>--watch-nan</C>, <C>--compress</C> and{" "}
          <C>KAVACH_BACKEND=cranelift</C>. Without them, the line ends after the system.
        </li>
        <li>
          With <C>SOURCE_DATE_EPOCH</C> set to a number of seconds since 1970, as tools for repeatable builds set it, that
          moment is written instead of the clock&apos;s, so building the same source again gives the same text.
        </li>
        <li><C>kavach run</C> keeps no executable, so a program run that way has the first two lines only.</li>
        <li>A program built from one file has the file&apos;s name and no version.</li>
        <li>
          With <C>version_flag = true</C> under <C>[build]</C> in <C>kavach.toml</C>, the program answers{" "}
          <C>--version</C> itself: given that one argument, it prints the same lines and ends with exit code 0,
          before <C>main</C> runs. This holds however it runs: <C>kavach run -- --version</C>, <C>run --native</C> and
          the built executable.
        </li>
        <li>Without the setting, <C>--version</C> is an argument like any other, for the program to read.</li>
        <li>
          A program carries which run-time operations its compiler knew, and which copy of Kavach built it. Linked
          with the run-time library of another Kavach, such as an old copy left in a shared build folder, it stops at
          its start with exit code 2 and a message saying so, instead of calling the wrong operations.
        </li>
      </ul>
      <H2>An icon and a manifest on Windows</H2>
      <P>
        On Windows, <C>kavach build</C> gives the executable a manifest: it runs as the user who starts it, with no
        administrator prompt; it is sharp on high-DPI screens; and it may use paths longer than 260 characters. With{" "}
        <C>icon</C> under <C>[build]</C>, the executable also has that icon, which Explorer and the taskbar show:
      </P>
      <SpecCode file={CLI} number="10.5" text={"icon = "} name="kavach.toml" lang="toml" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>The path is relative to <C>kavach.toml</C>. A file that isn&apos;t a PNG, or one larger than 256 × 256, is an error that says so, from every command that reads the project (<C>check</C>, <C>run</C>, <C>test</C> and <C>build</C>).</li>
        <li>Kavach writes the Windows resources itself, so no Windows SDK is needed.</li>
        <li>Other systems give a program its icon outside the executable, as a <C>.desktop</C> file on Linux or an app bundle on macOS, which <C>kavach build --bundle</C> writes. A plain <C>kavach build</C> there checks the setting but doesn&apos;t use it.</li>
        <li>The version information Explorer shows beside the icon, and app bundles: <Link href="/docs/tools/shipping-an-app/">Shipping an App</Link>.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={`docs/spec/${CLI}`} label="spec 10.5 · a program's version" />
        <SrcRef file="tools/cli/tests/packed.rs" label="packed executables, tested" />
        <SrcRef file="tools/cli/tests/windows_resources.rs" line={187} symbol="a_built_program_has_its_icon_and_a_manifest" label="icon and manifest, tested" />
        <SrcRef file="docs/decisions/0120-windows-icon-and-manifest.md" label="decision 0120" />
        <SrcRef file="tools/cli/tests/version.rs" line={59} symbol="a_program_says_what_built_it_and_answers_version_only_when_asked_to" label="its test, in every way of running" />
        <SrcRef file="runtime/native/src/rt_std.rs" line={491} symbol="a_program_for_other_operations_is_stopped_with_a_reason" label="the run-time library's check" />
      </div>
      <H2>No console window on Windows</H2>
      <P>
        A program that shows a window doesn&apos;t want a console window beside it. With <C>console = false</C> under{" "}
        <C>[build]</C>, <C>kavach build</C> makes it a Windows window program, which starts with no console window:
      </P>
      <SpecCode file={CLI} number="10.5" text={"console = "} name="kavach.toml" lang="toml" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>What it prints goes nowhere, as nothing shows it.</li>
        <li>
          A panic still ends it, and goes to the{" "}
          <Link href="/docs/standard-library/desktop-apps/#crash-reports">crash reports</Link> of <C>std.app</C> when
          the program asks for them.
        </li>
        <li>The default is <C>true</C>. Other systems have no such kind of program, so there the setting is checked, and used only in a Linux bundle&apos;s <C>.desktop</C> file.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={`docs/spec/${CLI}`} label="spec 10.5 · no console window" />
        <SrcRef file="tools/cli/tests/windows_resources.rs" line={215} symbol="console_false_makes_a_window_program" label="tested" />
      </div>
    </>
  ),
};
