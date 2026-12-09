import Link from "next/link";
import { CodeBlock } from "@/components/code-block";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import type { LessonDoc } from "@/lib/chapter";
import { loadProject } from "@/lib/samples";
import { Files, H2, Note, P } from "./parts";
import { Table } from "./spec-table";

// ---------- C files in a package, prebuilt libraries (spec 10.7) ----------

const SPEC = "docs/spec/10-modules-and-packages/07-interop.md";
const cFiles = loadProject("interop/c-files.native", ["src/main.kav", "adder/src/lib.kav", "kavach.toml"]);
const cParts = loadProject("interop/c-files.native", ["adder/kavach.toml", "adder/c/adder.c"]);
const cpp = loadProject("interop/cpp-files.native", ["shapes/kavach.toml", "shapes/c/sides.cpp", "shapes/include/shapes/sides.h"]);

// Every key of `[c]`, with its value in this page's samples.
const C_KEYS = [
  ["`sources`", "C files (`.c`) and C++ files (`.cpp`, `.cc`) the build compiles", "`[\"c/sides.cpp\"]`", "`110`, from the C++ sample"],
  ["`defines`", "`NAME` or `NAME=value`, as C's `-D`, for every file of the package", "`[\"STEP=40\"]`", "`42`, from the C sample"],
  ["`includes`", "Folders a `#include` of every file also looks in (`-I`, or `/I`)", "`[\"include\"]`", "`<shapes/sides.h>` found"],
  ["`flags`", "More compiler flags for one file of `sources`, after the build's own", "`{ \"c/sides.cpp\" = [\"-DSCALE=10\"] }`", "the sum times 10"],
  ["`libraries`", "A prebuilt static library for each system", "`{ \"x86_64-windows\" = \"lib/joltc.lib\" }`", "links JoltC's library for the system (checked only)"],
  ["`cpp`", "Links the C++ runtime, for a library written in C++", "`true`", "links the C++ runtime JoltC needs (checked only)"],
];

export const cSourcesDoc: LessonDoc = {
  lead: "A package can carry C and C++ source files. [c] in its kavach.toml lists them, and the build compiles and links them into the program, so a package can wrap a C library that systems don't have.",
  simple: <>Some C libraries, such as SQLite on Windows, aren&apos;t on every machine. Instead of asking each user to install one, a package can bring the library&apos;s C files along, and Kavach compiles them for you, once.</>,
  minutes: 5,
  before: ["other-languages/calling-c"],
  body: (
    <>
      <P>
        The package <C>adder</C> carries one C file, and sets <C>STEP</C> for it as C&apos;s <C>-D</C> would:
      </P>
      <CodeBlock code={cParts.files[0].code} file="adder/kavach.toml" lang="toml" />
      <CodeBlock code={cParts.files[1].code} file="adder/c/adder.c" lang="c" />
      <P>
        Its <C>extern c</C> block is named after the package, <C>&quot;adder&quot;</C>, so it declares functions of
        those C files. A program that uses the package allows its unsafe code in the dependency entry:
      </P>
      <CodeBlock code={cFiles.files[0].code} file="src/main.kav" also={cFiles.files.slice(1)} output={cFiles.output} />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>sources</C> are relative to <C>kavach.toml</C> and inside the package&apos;s folder. A <C>#include &quot;…&quot;</C> finds a header beside the file, as C does.</li>
        <li>C code is unchecked, so a package with <C>[c] sources</C> needs <C>unsafe = true</C>. Nothing checks what the C does against the entry&apos;s <C>can</C>: allowing <C>unsafe</C> grants every capability.</li>
        <li>No system library named <C>adder</C> is looked for: the C files are linked into the program.</li>
      </ul>
      <H2>C++ files, include folders and flags</H2>
      <P>
        A <C>.cpp</C> or <C>.cc</C> file is compiled as C++17. The program calls only its C functions, declared{" "}
        <C>extern &quot;C&quot;</C> in the C++ code. Here a header lives in an include folder, and one file gets a flag
        of its own:
      </P>
      <CodeBlock code={cpp.files[0].code} file="shapes/kavach.toml" lang="toml" />
      <CodeBlock code={cpp.files[1].code} file="shapes/c/sides.cpp" lang="cpp" />
      <CodeBlock code={cpp.files[2].code} file="shapes/include/shapes/sides.h" lang="c" />
      <Files name="interop/cpp-files.native" first={["src/main.kav", "shapes/src/lib.kav", "kavach.toml"]} />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>A package with a C++ file links the C++ runtime by itself.</li>
        <li><C>includes</C> are folders inside the package. Every file in them is part of what decides a rebuild, so a changed header compiles the package again.</li>
        <li>A file&apos;s <C>flags</C> come after the build&apos;s own flags, the defines and the include folders, so they win. They go to the compiler as written: <C>cl.exe</C> takes <C>/</C> flags and many <C>-</C> ones, the others <C>-</C> ones. Write ones both take, such as <C>-DNAME</C>.</li>
        <li>A <C>flags</C> key that isn&apos;t one of <C>sources</C> is an error.</li>
      </ul>
      <Table header={["Key of `[c]`", "What it is", "In the samples", "What it does there"]} rows={C_KEYS} />
      <H2>Compiling the files</H2>
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>On Windows, MSVC&apos;s <C>cl.exe</C> compiles them, from the Build Tools that linking needs anyway, with <C>/O2 /MT</C> (and <C>/EHsc</C> for C++). Elsewhere, <C>CC</C> when it is set, then <C>cc</C>, then <C>clang</C>, then <C>zig cc</C>: the first that runs, with <C>-O2 -fPIC</C>. For C++, <C>CXX</C>, then <C>c++</C>, <C>clang++</C> and <C>zig c++</C>. With none, the build stops and says what to install.</li>
        <li>The objects go in the project&apos;s <C>.kavach/tmp/c/</C> and stay there. A later build compiles a file again only when it, a header in its folder (<C>.h</C>, <C>.hpp</C>, <C>.hh</C>), a file in an include folder, its defines, its flags or the compiler changed.</li>
        <li><C>kavach build</C>, <C>kavach build --lib</C> and the program <C>kavach test</C> builds for <Link href="/docs/errors/testing/tests-that-reach-c/">tests that reach C</Link> link the objects into the program.</li>
        <li><C>kavach run --native</C> links no program, so it links the objects into one shared library (a <C>.dll</C>, <C>.so</C> or <C>.dylib</C>) and loads it before running. The library is kept in <C>.kavach/tmp/c/</C> too, so a later run loads it again with nothing compiled, until a file, a header, a setting or the compiler changes.</li>
        <li><C>kavach run</C> without <C>--native</C> stops at the first C call, as for any C function.</li>
      </ul>
      <Note>
        On Windows, the shared library of <C>kavach run --native</C> has its own C library, so memory its C code
        allocates is freed by its own functions. It exports the functions the program calls and the C variables it
        reads.
      </Note>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={SPEC} line={253} symbol="C files in a package" label="spec 10.7 · C files in a package" />
        <SrcRef file="docs/decisions/0182-packages-carry-c-sources.md" label="decision 0182" />
        <SrcRef file="docs/decisions/0208-prebuilt-and-cpp-c-files.md" label="decision 0208" />
        <SrcRef file="compiler/driver/src/c_sources.rs" line={51} symbol="pub fn of_project" label="reading [c]" />
        <SrcRef file="compiler/link/src/c_compile.rs" line={17} symbol="const MSVC_CPP" label="compiling C++" />
        <SrcRef file="compiler/link/src/c_files.rs" line={88} symbol="fn objects" label="compiling, kept once" />
        <SrcRef file="compiler/link/src/c_files.rs" line={131} symbol="pub fn shared_library" label="run --native's library" />
        <SrcRef file="tools/cli/tests/c_sources.rs" line={121} symbol="fn a_packages_c_file_is_compiled_and_linked" label="build and test, tested" />
        <SrcRef file="tools/cli/tests/c_sources.rs" line={167} symbol="fn run_native_loads_a_packages_c_files" label="run --native, tested" />
        <SrcRef file="tools/cli/tests/c_sources.rs" line={207} symbol="fn c_files_need_unsafe" label="unsafe, tested" />
        <SrcRef file="tools/cli/tests/c_sources.rs" line={274} symbol="fn a_packages_cpp_files_are_compiled_and_linked" label="C++, tested" />
      </div>
    </>
  ),
};

export const cPrebuiltDoc: LessonDoc = {
  lead: "A package can carry a compiled static library for each system instead of source files, for C code that is hard to build, or C++ behind C functions.",
  simple: <>Some libraries, like a physics engine, are big and come with their own build system. Instead of compiling them each time, the package author builds them once per system and ships the result; Kavach links the right one.</>,
  minutes: 3,
  before: ["other-languages/calling-c/c-files-in-a-package"],
  body: (
    <>
      <P>
        This package wraps JoltC, the C API of the Jolt physics engine, which is written in C++. It ships one static
        library for Windows and one for Linux:
      </P>
      <Files name="interop/prebuilt.shown" first={["jolt/kavach.toml", "src/main.kav", "jolt/src/lib.kav", "kavach.toml"]} terminal={false} />
      <P>
        This sample is only checked, never built or run: the site carries no real JoltC library. <C>kavach check</C>{" "}
        and the interpreter need no library, so the check passes without one.
      </P>
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>Each key of <C>libraries</C> is a system as <C>kavach version</C> names it: <C>x86_64-windows</C>, <C>x86_64-linux</C>, <C>aarch64-macos</C>. Its value is a <C>.lib</C> file on Windows and a <C>.a</C> file elsewhere, inside the package&apos;s folder. One file per system: merge a library of several into one first.</li>
        <li><C>extern c &quot;jolt&quot;</C>, named after the package, declares the library&apos;s functions, as for C files.</li>
        <li>The build links the library for the system it builds on: <C>kavach build</C>, <C>build --lib</C>, <C>kavach test</C>&apos;s program and <C>kavach run --native</C>. On a system the table lacks, the build stops and names the system and the ones the package has.</li>
        <li>A package with <C>libraries</C> needs <C>unsafe = true</C>, as one with C files does.</li>
        <li>Build the library as Kavach builds C files: with <C>/MT</C> on Windows, and position-independent (<C>-fPIC</C>) elsewhere. C++ built with <C>/MD</C> fails to link on Windows, and code built without <C>-fPIC</C> fails to link or to load elsewhere.</li>
        <li><C>cpp = true</C> links the C++ runtime, which a library written in C++ needs: <C>libstdc++</C> on Linux (so the program needs <C>libstdc++.so.6</C>, which every desktop has) and <C>libc++</C> on macOS.</li>
      </ul>
      <H2>The C runtime on Windows</H2>
      <P>
        A Windows program links the C runtime&apos;s start, <C>vcruntime</C> and the C++ runtime statically:{" "}
        <C>libcmt</C>, <C>libvcruntime</C> and <C>libcpmt</C>. So it needs no Visual C++ DLL. The Universal CRT
        (<C>ucrt</C>) stays the DLL that every Windows from 10 on has. Every C and C++ object in the program takes its C
        functions from that DLL. So on Windows a program has MSVC&apos;s C++ runtime already, and <C>cpp = true</C>{" "}
        only matters for <C>kavach run --native</C>&apos;s shared library.
      </P>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={SPEC} line={289} symbol="Prebuilt libraries" label="spec 10.7 · prebuilt libraries" />
        <SrcRef file="docs/decisions/0208-prebuilt-and-cpp-c-files.md" label="decision 0208" />
        <SrcRef file="compiler/driver/src/c_sources.rs" line={135} symbol="for (system, file) in &c.libraries" label="reading libraries" />
        <SrcRef file="compiler/link/src/c_files.rs" line={60} symbol="for package in c_files()" label="the library for this system" />
        <SrcRef file="compiler/link/src/c_files.rs" line={76} symbol="pub(crate) fn cpp_runtime" label="cpp = true" />
        <SrcRef file="compiler/link/src/link.rs" line={228} symbol="const WINDOWS_LIBS" label="Windows' C runtime" />
        <SrcRef file="tools/cli/tests/c_prebuilt.rs" line={173} symbol="fn a_packages_prebuilt_library_is_linked" label="linked, tested" />
        <SrcRef file="tools/cli/tests/c_prebuilt.rs" line={241} symbol="fn no_library_for_this_system_is_an_error" label="missing system, tested" />
      </div>
    </>
  ),
};
