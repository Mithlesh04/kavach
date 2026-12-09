import Link from "next/link";
import { CodeBlock } from "@/components/code-block";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import { Terminal } from "@/components/terminal";
import type { LessonDoc } from "@/lib/chapter";
import { loadProject, loadSample } from "@/lib/samples";
import { Ex, H2, Note, P, SpecCode, Syntax } from "./parts";

const croot = loadProject("interop/croot.native", ["kavach.toml", "src/main.kav"]);
const interpreted = loadProject("interop/interpreted.panics", ["src/main.kav"]);
const numbers = loadProject("interop/numbers.native", ["src/main.kav"]);
const text = loadProject("interop/text.native", ["src/main.kav"]);
const callback = loadProject("interop/callback.native", ["src/main.kav"]);
const records = loadProject("interop/records.native", ["src/main.kav"]);
const byValue = loadProject("interop/by-value.native", ["src/main.kav"]);
const offset = loadProject("interop/offset.native", ["src/main.kav"]);
const money = loadProject("interop/sprintf.native", ["src/main.kav"]);
const loadedUnsafe = loadProject("interop/loaded-unsafe.fails", ["src/main.kav"]);
const mathlib = loadSample("interop/mathlib.lib");
const cFiles = loadProject("interop/c-files.native", ["src/main.kav", "adder/src/lib.kav", "kavach.toml"]);
const cParts = loadProject("interop/c-files.native", ["adder/kavach.toml", "adder/c/adder.c"]);
const audit = loadProject("agents/audit-cmd", ["src/main.kav"]);
const auditUnsafe = loadProject("agents/audit-unsafe", ["src/main.kav"]);

/** A native project's main file, with what it printed. */
export function Native({ run }: { run: ReturnType<typeof loadProject> }) {
  return <CodeBlock code={run.files[0].code} file="src/main.kav" output={run.output} />;
}

// ---------- Calling C ----------

export const callingCDoc: LessonDoc = {
  lead: "extern c declares the functions of a C library; Kavach calls them directly. Every call is unsafe, so you wrap it once in a safe function.",
  simple: <>A C library is a box of ready tools from another language. Kavach can use them but can&apos;t check them, like borrowed tools nobody has inspected, so you wrap each one once in a safe Kavach function, and the rest of the program uses that.</>,
  minutes: 5,
  before: ["memory/unsafe"],
  body: (
    <>
      <Syntax code={'extern c "library" {\n    fn c_name(param: CType) -> CType\n}'} />
      <CodeBlock code={croot.files[0].code} file="kavach.toml" lang="toml" />
      <Native run={{ ...croot, files: [croot.files[1]] }} />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>&quot;m&quot;</C> is C&apos;s math library and <C>&quot;c&quot;</C> the C library itself; <C>&quot;z&quot;</C> would be zlib (<C>libz</C>, or <C>z.lib</C> on Windows).</li>
        <li>A C call can do anything to memory, so it goes inside <C>unsafe {"{ … }"}</C>, and the package says <C>unsafe = true</C>.</li>
        <li>A C call needs no capability, unlike a call into Python or JavaScript (<C>Foreign</C>). C can do anything, so a dependency allowed <C>unsafe</C> is treated as granting every capability: see <Link href="/docs/tools/packages/">Packages</Link>.</li>
        <li><C>cube_root</C> wraps the call: the rest of the program calls a safe Kavach function.</li>
      </ul>
      <H2>Types across the border</H2>
      <div className="overflow-x-auto">
        <table className="w-full border-collapse text-[15px]">
          <thead>
            <tr className="border-b border-line text-left text-soft">
              <th className="py-2 pr-4 font-bold">Kavach</th>
              <th className="py-2 font-bold">C</th>
            </tr>
          </thead>
          <tbody>
            {[
              ["Int, UInt64", "int64_t, uint64_t"],
              ["Int32, Int16, Int8, UInt32 …", "the C integer of the same size"],
              ["Float", "double"],
              ["Bool", "bool"],
              ["String (a parameter)", "const char*: a copy ending in a zero byte, valid during the call"],
              ["Bytes (a parameter)", "const uint8_t*: a copy of the bytes, valid during the call; another argument says how many"],
              ["Ptr<T>", "T*: a pointer, also to a struct"],
              ["a record of these types", "a struct, by value, as C passes one (x86-64 and Arm64)"],
              ["fn(…) -> … (a parameter)", "a function pointer, to a named Kavach function"],
              ["Ptr<UInt16> (a parameter)", "const wchar_t* on Windows: also takes a String, as a UTF-16 copy"],
              ["Ptr<fn(…) -> …>", "the address of a C function, called with .call"],
              ["Shared<T>", "void*: state C hands back to a callback"],
              ["no ->", "void"],
            ].map(([k, c]) => (
              <tr key={k} className="border-b border-line align-top">
                <td className="py-2 pr-4"><C>{k}</C></td>
                <td className="py-2 text-muted">{c}</td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
      <P>
        C functions run in native code: <C>kavach build</C> and <C>kavach run --native</C>. The interpreter stops at
        the first call of one, or at the first pointer read, with a panic (exit code 101) that says how to run the
        program. Here is the program above, run with plain <C>kavach run</C>:
      </P>
      <Terminal session={`$ kavach run src/main.kav\n${interpreted.output ?? ""}`} />
      <div><SrcRef file="docs/spec/10-modules-and-packages/07-interop.md" label="spec 10.7 · calling C" /></div>
    </>
  ),
  quiz: [
    {
      type: "choice",
      prompt: <>Why must a call to a C function be inside <C>unsafe</C>?</>,
      options: ["C can do anything to memory, and Kavach can't check it", "C functions are slow", "C has no types"],
      answer: 0,
      explain: "Kavach checks its own code; C's it can't. unsafe marks the place, and kavach audit lists every one.",
    },
  ],
};

export const cNumbersDoc: LessonDoc = {
  lead: "Numbers and Bools cross to C exactly as C passes them, with no conversion.",
  simple: <>Numbers and true-or-false values mean the same thing in Kavach and in C, like coins that work in both countries. So they pass across as they are, with nothing to convert.</>,
  minutes: 2,
  body: <Native run={numbers} />,
};

export const cTextDoc: LessonDoc = {
  lead: "A String goes to C as a copy ending in a zero byte. Text C gives back comes as a Ptr<UInt8>, and .text() copies it.",
  simple: <>C marks the end of text with a zero, like a full stop at the end of a sentence. Kavach hands C a copy with that mark added, and <C>.text()</C> copies C&apos;s text back into Kavach text.</>,
  minutes: 3,
  body: (
    <>
      <Native run={text} />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>strlen</C> counts bytes, as C does: <C>नमस्ते</C> is 6 characters but 18 bytes in UTF-8.</li>
        <li>The copy C gets is valid only during the call: C must not keep it.</li>
        <li><C>.text()</C> gives <C>none</C> for a null pointer, as <C>getenv</C> returns for a variable that isn&apos;t set.</li>
        <li>If the library says its text must be freed, freeing it is up to your program.</li>
      </ul>
      <H2>Text in Windows&apos; code page</H2>
      <P>
        Windows&apos; C library (<C>getenv</C>, <C>strerror</C>) and its older <C>A</C> functions give text in the
        system&apos;s ANSI code page, such as Windows-1252, not UTF-8. There <C>é</C> is one byte, and{" "}
        <C>.text()</C> panics on it. <C>.text_ansi()</C> converts it as Windows does. This is the spec&apos;s code; it
        reads a real user&apos;s folder, so it isn&apos;t run here:
      </P>
      <SpecCode file="10-modules-and-packages/07-interop.md" number="10.7" text="text_ansi" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>A byte the code page has no character for becomes a stand-in character, never a panic. A null pointer gives <C>none</C>.</li>
        <li>On Linux, macOS and other systems, whose C text is UTF-8, it is the same as <C>.text()</C>.</li>
        <li>Like every pointer method, it is used inside <C>unsafe</C>.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/10-modules-and-packages/07-interop.md" line={133} label="spec 10.7 · ANSI text" />
        <SrcRef file="compiler/checker/src/builtin_methods.rs" line={170} symbol="text_ansi" />
        <SrcRef file="runtime/native/src/rt_ptr.rs" line={38} symbol="PtrReadTextAnsi" />
        <SrcRef file="tools/cli/tests/c_system.rs" line={160} symbol="ansi_text_is_read_through_the_code_page" label="Windows' code page, tested" />
        <SrcRef file="tests/conformance/06-memory/pointer-ansi-text-needs-unsafe.kav" label="needs unsafe, tested" />
      </div>
    </>
  ),
};

export const cCallbacksDoc: LessonDoc = {
  lead: "A C function can call back into Kavach: pass the name of a Kavach function whose type matches C's function pointer.",
  simple: <>Sometimes a C function needs to ask you something while it works, like a sorting machine asking &quot;which of these two comes first?&quot;. You give it the name of a Kavach function it can call for the answer.</>,
  minutes: 3,
  body: (
    <>
      <Native run={callback} />
      <P>
        C&apos;s <C>qsort</C> calls <C>by_value</C> to compare two items. The callback must be a named function that
        can&apos;t fail: a lambda can&apos;t be passed, because C has nowhere to keep what it captures.
      </P>
      <P>
        A callback gives back a number, a boolean, a <C>Ptr</C> or nothing. It may take{" "}
        <Link href="/docs/other-languages/system-apis-from-c/records-given-to-callbacks/">records by value</Link>, and
        state the program keeps comes to it as a{" "}
        <Link href="/docs/other-languages/system-apis-from-c/state-for-a-callback/">Shared</Link>.
      </P>
    </>
  ),
};

export const cRecordsDoc: LessonDoc = {
  lead: "A record of C types is laid out as a C struct, and reaches C through a Ptr: Ptr<Point> is C's struct point*.",
  simple: <>A record is like a form with boxes. Kavach lays the boxes out exactly where C expects them, so C can read the form, and you hand C the form&apos;s address instead of the form itself.</>,
  minutes: 3,
  body: (
    <>
      <Native run={records} />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>Each field sits where C would put it: at the next offset that is a multiple of its size.</li>
        <li><C>ps + 1</C> is the address of the second <C>Point</C>, and <C>*second</C> reads it, as in C.</li>
        <li>A record read back through a <C>Ptr</C> is checked against its <C>invariant</C>s, like a new one.</li>
      </ul>
      <H2>Records by value</H2>
      <P>
        A record of C types also goes to C and comes back by value, as a C <C>struct</C> does. C&apos;s{" "}
        <C>lldiv</C> gives back a <C>struct</C> of two numbers, so it is declared to give a <C>LongDiv</C>:
      </P>
      <Native run={byValue} />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>It is passed as the system&apos;s C passes a <C>struct</C>: in registers, on the stack, or through a hidden pointer.</li>
        <li>This works on x86-64 (Windows, Linux, macOS on Intel) and on Arm64 (Linux, Windows, macOS on Apple silicon), by Arm&apos;s rules. A record of 2 to 4 <C>Float32</C>s alone is a compile error on Arm64 for now, and so is any record by value elsewhere.</li>
      </ul>
      <SrcRef file="tools/cli/tests/c_libraries.rs" line={191} symbol="records_go_to_a_c_library_by_value" label="by value, tested" />
      <H2>Counting in bytes</H2>
      <P>
        <C>p + n</C> counts whole values. Some C memory is laid out in bytes instead, such as records of different
        sizes one after another. Two methods work on the address itself, inside <C>unsafe</C>:
      </P>
      <Native run={offset} />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>p.offset(n)</C> is the address <C>n</C> bytes further on, back for a negative <C>n</C>, as the same <C>Ptr&lt;T&gt;</C>.</li>
        <li><C>p.cast&lt;U&gt;()</C> is the same address as a <C>Ptr&lt;U&gt;</C>, as C&apos;s <C>(U*)p</C>: the memory read as another type. <C>U</C> must be a type a <C>Ptr</C> may point at.</li>
        <li><C>bytes[4]</C> is <C>2</C> on a little-endian machine, which x86-64 and Arm64 are: the low byte comes first.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/06-memory.md" line={365} label="spec 6.4 · offset and cast" />
        <SrcRef file="compiler/checker/src/builtin_methods.rs" line={164} symbol="offset" />
        <SrcRef file="compiler/lower/src/lower_ptr.rs" line={91} symbol="cast" />
        <SrcRef file="tools/cli/tests/c_system.rs" line={152} symbol="pointers_move_by_bytes_and_change_type" label="tested" />
        <SrcRef file="tests/conformance/06-memory/pointer-offset-needs-unsafe.kav" label="offset needs unsafe, tested" />
        <SrcRef file="tests/conformance/06-memory/pointer-cast-needs-unsafe.kav" label="cast needs unsafe, tested" />
        <SrcRef file="tests/conformance/06-memory/pointer-cast-points-only-at-c-types/src/main.kav" label="cast to C types only, tested" />
      </div>
    </>
  ),
};

export const cDotsDoc: LessonDoc = {
  lead: "A C function whose parameters end in ..., as printf's do, takes more arguments after its own: numbers, Ptrs and Strings.",
  simple: <>Some C functions, like <C>printf</C>, take as many values as you give them, with a format that says what each one is. Kavach passes them as C expects, but you must make each number the size the format says.</>,
  minutes: 3,
  body: (
    <>
      <P>C&apos;s <C>sprintf</C> writes cents as money. This ran with <C>kavach run --native</C>:</P>
      <Native run={money} />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>Each argument after <C>...</C> goes as its type is, after C&apos;s promotions: <C>Int8</C>, <C>Int16</C>, <C>UInt8</C> and <C>UInt16</C> become a C <C>int</C>, and a <C>Float32</C> a <C>double</C>.</li>
        <li>A number literal there is an <C>Int</C> (<C>int64_t</C>) or a <C>Float</C> (<C>double</C>). So write <C>Int32(42)</C> where C reads an <C>int</C> (<C>%d</C>), and use <C>%lld</C> for an <C>Int</C>.</li>
        <li>Only numbers, <C>Ptr</C>s and <C>String</C>s go after <C>...</C>; a record there is a compile error.</li>
      </ul>
      <Note>
        Spec 10.7&apos;s example uses <C>snprintf</C>, which also takes the buffer&apos;s size. Windows&apos; C library
        has <C>snprintf</C> only in its headers, so there <C>kavach run --native</C> says it can&apos;t call it, before
        running. <C>kavach build</C> links it. <C>sprintf</C>, <C>printf</C> and the rest of the family are found in
        the system&apos;s <C>msvcrt.dll</C>.
      </Note>
      <P>A Kavach function has no <C>...</C>: it takes more values in a list.</P>
      <Ex name="interop/dots-only-c.fails" />
      <SrcRef file="tests/conformance/10-modules/c-dots-take-numbers-pointers-and-text/src/main.kav" label="what goes after ..., tested" />
    </>
  ),
};

export const cLoadedDoc: LessonDoc = {
  lead: "extern c library Name { … } declares a library the program loads itself while running, for plugins and libraries that may be missing. Name.open(path) loads it.",
  simple: <>Most C libraries are joined to the program when it is built. A plugin is different: the program finds it while running, and it may not be there at all. So the program opens it, and is told plainly if it can&apos;t.</>,
  minutes: 3,
  body: (
    <>
      <SpecCode file="10-modules-and-packages/07-interop.md" number="10.7" text={"extern c library"} name="main.kav" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>The library isn&apos;t linked. <C>Adder</C> is a type, and <C>Adder.open(path)</C> loads the library at <C>path</C>; a file name alone is looked for as the system does.</li>
        <li>It finds each function of the block in the library, and each is then a method of the value: <C>lib.add(2, 3)</C>.</li>
        <li>It fails with a <C>LibraryError</C>, whose text says which library couldn&apos;t be loaded and why, or which function it lacks.</li>
        <li>A loaded library stays loaded until the program ends.</li>
      </ul>
      <P>Loading runs the library&apos;s own start-up code, so <C>open</C> and each call go inside <C>unsafe</C>:</P>
      <CodeBlock code={loadedUnsafe.files[0].code} file="src/main.kav" output={loadedUnsafe.output} outcome="refused" />
      <P>
        A function of a loaded library takes what a function of <C>extern c &quot;name&quot;</C> takes: text, records
        by value, <Link href="/docs/other-languages/calling-c/callbacks/">callbacks</Link>,{" "}
        <Link href="/docs/other-languages/system-apis-from-c/utf-16-text/">UTF-16 text</Link> and <C>Shared</C>s.
      </P>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="tools/cli/tests/c_libraries.rs" line={65} symbol="a_program_loads_a_library_while_running" label="tested" />
        <SrcRef file="tools/cli/tests/c_libraries.rs" line={287} symbol="a_loaded_library_takes_callbacks_and_utf16_text" label="callbacks and UTF-16, tested" />
        <SrcRef file="tests/conformance/10-modules/loaded-library-calls-need-unsafe/src/main.kav" label="unsafe, tested" />
      </div>
    </>
  ),
};

// ---------- Calling C › C files in a package ----------
//
// Spec 10.7 "C files in a package" (decision 0182): `[c] sources` and
// `defines` in a package's kavach.toml; the build compiles them once into
// .kavach/tmp/c/ and links them; `kavach run --native` loads them as one
// shared library.

export const cSourcesDoc: LessonDoc = {
  lead: "A package can carry C source files. [c] in its kavach.toml lists them, and the build compiles and links them into the program, so a package can wrap a C library that systems don't have.",
  simple: <>Some C libraries, such as SQLite on Windows, aren&apos;t on every machine. Instead of asking each user to install one, a package can bring the library&apos;s C files along, and Kavach compiles them for you, once.</>,
  minutes: 4,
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
        <li><C>sources</C> are <C>.c</C> files, relative to <C>kavach.toml</C> and inside the package&apos;s folder. A <C>#include &quot;…&quot;</C> finds a header beside the file, as C does.</li>
        <li>Each of <C>defines</C> is <C>NAME</C> or <C>NAME=value</C>, for every C file of the package.</li>
        <li>C code is unchecked, so a package with <C>[c] sources</C> needs <C>unsafe = true</C>. Nothing checks what the C does against the entry&apos;s <C>can</C>: allowing <C>unsafe</C> grants every capability.</li>
        <li>No system library named <C>adder</C> is looked for: the C files are linked into the program.</li>
      </ul>
      <H2>Compiling the C files</H2>
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>On Windows, MSVC&apos;s <C>cl.exe</C> compiles them, from the Build Tools that linking needs anyway. Elsewhere, <C>CC</C> when it is set, then <C>cc</C>, then <C>clang</C>, then <C>zig cc</C>: the first that runs. With none, the build stops and says what to install.</li>
        <li>The objects go in the project&apos;s <C>.kavach/tmp/c/</C> and stay there. A later build compiles a file again only when it, a <C>.h</C> file in its folder, its defines or the compiler changed.</li>
        <li><C>kavach build</C>, <C>kavach build --lib</C> and the program <C>kavach test</C> builds for <Link href="/docs/errors/testing/tests-that-reach-c/">tests that reach C</Link> link the objects into the program.</li>
        <li><C>kavach run --native</C> links no program, so it links the objects into one shared library (a <C>.dll</C>, <C>.so</C> or <C>.dylib</C>) and loads it before running. The library is kept in <C>.kavach/tmp/c/</C> too, so a later run loads it again with nothing compiled, until a C file, a header beside it, a define or the compiler changes.</li>
        <li><C>kavach run</C> without <C>--native</C> stops at the first C call, as for any C function.</li>
      </ul>
      <Note>
        On Windows, the shared library of <C>kavach run --native</C> has its own C library, so memory its C code
        allocates is freed by its own functions. It exports only the functions the program calls, so a C variable of
        the files is found by <C>kavach build</C>, not yet by <C>kavach run --native</C> there.
      </Note>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/10-modules-and-packages/07-interop.md" line={253} symbol="C files in a package" label="spec 10.7 · C files in a package" />
        <SrcRef file="docs/decisions/0182-packages-carry-c-sources.md" label="decision 0182" />
        <SrcRef file="compiler/driver/src/c_sources.rs" line={34} symbol="pub fn of_project" label="reading [c]" />
        <SrcRef file="compiler/link/src/c_files.rs" line={60} symbol="fn objects" label="compiling, kept once" />
        <SrcRef file="compiler/link/src/c_files.rs" line={85} symbol="pub fn shared_library" label="run --native's library" />
        <SrcRef file="tools/cli/tests/c_sources.rs" line={108} symbol="fn a_packages_c_file_is_compiled_and_linked" label="build and test, tested" />
        <SrcRef file="tools/cli/tests/c_sources.rs" line={154} symbol="fn run_native_loads_a_packages_c_files" label="run --native, tested" />
        <SrcRef file="tools/cli/tests/c_sources.rs" line={194} symbol="fn c_files_need_unsafe" label="unsafe, tested" />
      </div>
    </>
  ),
};

// ---------- A Library for Any Language ----------

export const libraryDoc: LessonDoc = {
  lead: "kavach build --lib turns Kavach code into a shared library with a C header, which Python, Node.js, Java, Go and C# can load like any other.",
  simple: <>Like a spare part that fits many makes of car, <C>kavach build --lib</C> turns your Kavach code into a piece other languages can plug in and use. You can write just one part of a program in Kavach.</>,
  minutes: 4,
  before: ["tools/modules/pub"],
  body: (
    <>
      <CodeBlock code={mathlib.code} file={mathlib.file} />
      <P><C>kavach build --lib mathlib.kav</C> writes the library and this header, word for word:</P>
      <CodeBlock code={mathlib.output ?? ""} file="out/mathlib.h" lang="c" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>Each <C>pub(out)</C> function, the ones a library offers, becomes a C function named after the library: <C>mathlib_add</C>. What isn&apos;t <C>pub(out)</C> stays inside.</li>
        <li>Any language that can call C can call it: Python&apos;s <C>ctypes</C>, Node-API, JNI, cgo, P/Invoke.</li>
        <li>Text the library gives back is freed with <C>mathlib_free</C>; an error&apos;s reason comes from <C>mathlib_last_error</C>.</li>
      </ul>
      <Note>
        You don&apos;t have to rewrite a system to use Kavach in it: write the fast or safety-critical part in Kavach,
        and call it from the code you have. The repository&apos;s own test does exactly this from Python.
      </Note>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="tools/cli/tests/library.rs" line={97} symbol="other_languages_call_a_kavach_library" />
        <SrcRef file="docs/decisions/0026-a-library-for-other-languages.md" label="decision 0026" />
      </div>
    </>
  ),
};

// ---------- kavach audit ----------

export const auditDoc: LessonDoc = {
  lead: "kavach audit lists the places a reviewer must look first: unsafe code, revealed secrets, and what each function can touch.",
  simple: <>Like a checklist for a building inspector, <C>kavach audit</C> points to the few places that need a person&apos;s eyes: where safety checks are off, where secrets are let out, and what each function can reach.</>,
  minutes: 3,
  before: ["agents/secrets/reveal", "memory/unsafe"],
  body: (
    <>
      <CodeBlock code={audit.files[0].code} file="src/main.kav" />
      <Terminal session={audit.output ?? ""} />
      <div className="overflow-x-auto">
        <table className="w-full border-collapse text-[15px]">
          <thead>
            <tr className="border-b border-line text-left text-soft">
              <th className="py-2 pr-4 font-bold">Section</th>
              <th className="py-2 font-bold">Lists</th>
            </tr>
          </thead>
          <tbody>
            {[
              ["unsafe code", "every unsafe block: raw memory and C calls, which Kavach can't check; and each dependency allowed unsafe, which may do anything whatever its can says"],
              ["revealed secrets", "every reveal(…), where a secret value is let out on purpose"],
              ["audited calls", "every call of an audited fn, which makes a checked value such as a sql\"…\" Query from text known only when the program runs"],
              ["capability use", "each function of the program and its dependencies, and the capabilities it uses: files, network, terminal, AI…"],
            ].map(([s, l]) => (
              <tr key={s} className="border-b border-line align-top">
                <td className="py-2 pr-4 whitespace-nowrap">{s}</td>
                <td className="py-2 text-muted">{l}</td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
      <P>
        Everything else the compiler has already checked. So a reviewer, or a security team, starts with this short
        list instead of reading the whole program: see <Link href="/docs/agents/secrets/reveal/">reveal</Link>,{" "}
        <Link href="/docs/memory/unsafe/">Unsafe</Link> and{" "}
        <Link href="/docs/tools/tagged-literals/#text-known-only-when-the-program-runs">audited fn</Link>.
      </P>
      <P>
        Capability use lists your program&apos;s functions and its dependencies&apos;, not the standard
        library&apos;s. What the standard library uses shows on the functions that call it: <C>fn main: Console</C>{" "}
        above is there because <C>main</C> prints.
      </P>
      <H2>Failing a build on unsafe code</H2>
      <P>
        With <C>--fail-on-unsafe</C>, the audit ends with exit code 1 when it lists any unsafe code, so a CI job can
        refuse it. Here a package calls C&apos;s <C>cbrt</C>:
      </P>
      <CodeBlock code={auditUnsafe.files[0].code} file="src/main.kav" />
      <Terminal session={auditUnsafe.output ?? ""} />
      <P>Without unsafe code, the same command lists the rest and ends with exit code 0.</P>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/10-modules-and-packages/05-command-line.md" label="spec 10.5 · kavach audit" />
        <SrcRef file="tools/cli/tests/audit.rs" symbol="audit_lists_what_the_program_has_and_can_fail_on_unsafe" line={101} label="tested" />
      </div>
    </>
  ),
};
