import Link from "next/link";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import type { LessonDoc } from "@/lib/chapter";
import { loadProject } from "@/lib/samples";
import { Native } from "./other-languages";
import { H2, Note, P, SpecCode } from "./parts";
import { Table } from "./spec-table";

// ---------- Other Languages › System APIs from C ----------
//
// Spec 10.7 "System APIs from C" and decision 0154: the forms of C that a
// system's own interfaces use. Every sample runs with C's own library
// (memcpy, bsearch, llabs), so it runs on any machine; the real system
// calls (Windows' user32, Objective-C) are the spec's own code, shown and
// never run.

const utf16 = loadProject("interop/utf16.native", ["src/main.kav"]);
const through = loadProject("interop/through.native", ["src/main.kav"]);
const userData = loadProject("interop/user-data.native", ["src/main.kav"]);
const variable = loadProject("interop/c-variable.native", ["src/main.kav"]);
const union = loadProject("interop/c-union.native", ["src/main.kav"]);
const recordsBack = loadProject("interop/records-to-callbacks.native", ["src/main.kav"]);

const spec = "10-modules-and-packages/07-interop.md";
const base = "/docs/other-languages/system-apis-from-c";

export const systemApisDoc: LessonDoc = {
  lead: "A system's own interfaces, such as Windows' functions, COM and Objective-C's run time, use six more of C's forms. Kavach declares each in extern c and uses it inside unsafe, in native code.",
  simple: <>Every operating system has its own front desk: the functions programs call to open windows, read keys or talk to other programs. That desk speaks C, with a few habits of its own. These pages show each habit and how Kavach speaks it.</>,
  minutes: 3,
  before: ["other-languages/calling-c"],
  body: (
    <>
      <P>
        <Link href="/docs/other-languages/calling-c/">Calling C</Link> covers plain C: numbers, pointers, text,
        records and callbacks. System interfaces need six more forms. Each one works by the same rules: it is
        declared in <C>extern c</C>, used inside <C>unsafe</C>, and runs in native code.
      </P>
      <Table
        header={["Form", "In Kavach", "For example"]}
        rows={[
          ["UTF-16 text", "a `String` given for a `Ptr<UInt16>`", "Windows' `W` functions, such as `MessageBoxW`"],
          ["Calls through a pointer", "`Ptr<fn(A) -> R>` and `p.call(a)`", "a COM object's table of functions, `objc_msgSend`"],
          ["State for a callback", "`Shared<T>` as C's `void*`", "`EnumWindows`, GTK's signals, `bsearch`"],
          ["C variables", "`const name: Ptr<T>` in `extern c`", "C's `environ`, the address of `objc_msgSend`"],
          ["C unions", "`union Name { … }` in `extern c`", "Windows' `INPUT`, X11's `XEvent`"],
          ["Records given to callbacks", "a callback that takes records by value", "C libraries that hand a struct to your function"],
        ]}
      />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><Link href={`${base}/utf-16-text/`}>UTF-16 text</Link></li>
        <li><Link href={`${base}/calls-through-a-pointer/`}>Calls through a pointer</Link></li>
        <li><Link href={`${base}/state-for-a-callback/`}>State for a callback</Link></li>
        <li><Link href={`${base}/c-variables/`}>C variables</Link></li>
        <li><Link href={`${base}/c-unions/`}>C unions</Link></li>
        <li><Link href={`${base}/records-given-to-callbacks/`}>Records given to callbacks</Link></li>
      </ul>
      <Note>
        Kavach checks only what the declaration says. If a declaration&apos;s types are wrong for the function,
        the program does something undefined, as with any mistake inside <C>unsafe</C>. So keep each declaration
        next to the system&apos;s own documentation, and wrap each call in one safe Kavach function.
      </Note>
      <P>
        The samples on these pages call C&apos;s own library (<C>memcpy</C>, <C>bsearch</C>, <C>llabs</C>), so they
        run on any machine with <C>kavach run --native</C>. The calls to real system functions come from the spec
        and are shown, not run.
      </P>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/10-modules-and-packages/07-interop.md" line={106} label="spec 10.7 · System APIs from C" />
        <SrcRef file="docs/decisions/0154-c-for-system-apis.md" label="decision 0154" />
        <SrcRef file="tools/cli/tests/c_system.rs" label="every form, tested" />
      </div>
    </>
  ),
  quiz: [
    {
      type: "choice",
      prompt: <>A system function has a wrong type in its <C>extern c</C> declaration. What does Kavach do?</>,
      options: [
        "Nothing: it trusts the declaration, so the mistake is undefined behaviour inside unsafe",
        "It reads the system's headers and refuses the program",
        "It converts the values to the right types",
      ],
      answer: 0,
      explain: "Kavach can't see inside C. The declaration is the program's promise, which is why every call sits inside unsafe.",
    },
  ],
};

export const cUtf16Doc: LessonDoc = {
  lead: "A String given for a Ptr<UInt16> parameter goes to C as UTF-16 text, ending in a zero unit. p.text() on a Ptr<UInt16> reads UTF-16 text back.",
  simple: <>Windows writes text with 16-bit pieces, where most programs use 8-bit ones. Kavach turns your text into Windows&apos; kind for the call, and turns Windows&apos; kind back into Kavach text.</>,
  minutes: 3,
  body: (
    <>
      <P>
        Windows&apos; own functions take text as UTF-16, a C <C>const wchar_t*</C>: they are the functions whose
        names end in <C>W</C>. Declare that parameter as <C>Ptr&lt;UInt16&gt;</C>, and pass a <C>String</C>. Here
        C&apos;s <C>memcpy</C> copies the UTF-16 copy into memory the program keeps:
      </P>
      <Native run={utf16} />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>ë</C> is one unit, 235. <C>😀</C> takes two units (55357 and 56832), as UTF-16 does for characters past 65535. Then comes the zero unit.</li>
        <li>The copy is valid only during the call. A text with a zero character in it panics.</li>
        <li>The same parameter still takes a <C>Ptr&lt;UInt16&gt;</C>: a buffer the function fills, as <C>units</C> is here.</li>
        <li><C>units.text()</C> copies UTF-16 text back, up to the first zero unit. It gives <C>none</C> for a null pointer.</li>
        <li>A function of a <Link href="/docs/other-languages/calling-c/libraries-loaded-while-running/">library loaded while running</Link> (<C>extern c library</C>) takes no <C>String</C> there yet: giving one is a compile error. Give it a <C>Ptr&lt;UInt16&gt;</C>.</li>
      </ul>
      <H2>Use case: Windows&apos; W functions</H2>
      <P>
        <C>MessageBoxW</C> takes two texts, and <C>GetWindowTextW</C> fills a buffer you give it. One declaration
        serves both ways. This is the spec&apos;s code, for Windows only, and it shows a dialog, so it isn&apos;t run
        here:
      </P>
      <SpecCode file={spec} number="10.7" text="MessageBoxW" name="main.kav" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/10-modules-and-packages/07-interop.md" line={110} label="spec 10.7 · UTF-16 text" />
        <SrcRef file="docs/decisions/0154-c-for-system-apis.md" line={22} label="decision 0154" />
        <SrcRef file="compiler/checker/src/c_functions.rs" line={195} symbol="c_utf16" />
        <SrcRef file="compiler/lower/src/lower_c.rs" line={255} symbol="c_text16" />
        <SrcRef file="runtime/native/src/rt_ptr.rs" line={68} symbol="PtrReadText16" />
        <SrcRef file="tools/cli/tests/c_system.rs" line={109} symbol="text_goes_to_c_as_utf16_and_comes_back" label="tested" />
        <SrcRef file="tests/conformance/10-modules/c-strings-go-as-utf16-only-to-uint16-pointers/src/main.kav" label="only to Ptr<UInt16>, tested" />
      </div>
    </>
  ),
};

export const cPointerCallsDoc: LessonDoc = {
  lead: "Ptr<fn(A, B) -> R> is the address of a C function of those types, and p.call(a, b) calls it, inside unsafe.",
  simple: <>Sometimes C gives you not a function but the address where one lives, like a phone number instead of a person. <C>.call</C> rings that number. You say what the function takes and gives, because nothing at the other end can tell you.</>,
  minutes: 3,
  body: (
    <>
      <P>
        A <C>Ptr</C> to a function type holds a C function&apos;s address. Its parameter and result types must be
        C&apos;s types, as for <C>extern c</C>. A table of such addresses is an ordinary record, read from memory
        like any other:
      </P>
      <Native run={through} />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>p.call(a, b)</C> calls the function as a declared C function is called: text is copied, records go by value, callbacks are named functions.</li>
        <li><C>const llabs: Ptr&lt;…&gt;</C> in <C>extern c</C> names the address of C&apos;s <C>llabs</C>: see <Link href={`${base}/c-variables/`}>C variables</Link>.</li>
        <li><C>Ptr.from_int(n)</C> makes one from an address, typed by where it goes; <C>p.address()</C> gives the address back.</li>
        <li><C>.call</C> is a method, not <C>p(a, b)</C>, so a call through raw memory stands out, as <C>.read</C> does.</li>
      </ul>
      <H2>Use case: COM objects</H2>
      <P>
        Every COM object on Windows starts with a pointer to its table of functions, and the first three are the
        same for all. The spec declares them as a record of function pointers:
      </P>
      <SpecCode file={spec} number="10.7" text="type Unknown" name="main.kav" />
      <P>
        Objective-C&apos;s <C>objc_msgSend</C> on macOS is called the same way, with each method&apos;s own types: see{" "}
        <Link href={`${base}/c-variables/`}>C variables</Link>.
      </P>
      <Note>Nothing checks that the function at the address has the types you wrote. As with <C>extern c</C>, the program says so.</Note>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/10-modules-and-packages/07-interop.md" line={133} label="spec 10.7 · calls through a pointer" />
        <SrcRef file="docs/decisions/0154-c-for-system-apis.md" line={38} label="decision 0154" />
        <SrcRef file="compiler/checker/src/builtin_methods.rs" line={152} symbol="call" />
        <SrcRef file="compiler/lower/src/lower_c.rs" line={159} symbol="c_call_through" />
        <SrcRef file="tools/cli/tests/c_system.rs" line={166} symbol="c_functions_are_called_through_their_addresses" label="tested" />
        <SrcRef file="tests/conformance/10-modules/c-pointer-calls-need-unsafe/src/main.kav" label="inside unsafe, tested" />
        <SrcRef file="tests/conformance/10-modules/c-function-pointers-take-c-types/src/main.kav" label="C types only, tested" />
      </div>
    </>
  ),
};

export const cStateDoc: LessonDoc = {
  lead: "A Shared<T> is C's void* user_data: C gets its address, and the callback, declared with a Shared<T> parameter, gets the same Shared back, typed.",
  simple: <>A C function that calls you back can&apos;t see your program&apos;s variables. So you hand it a note to pass along with every call. In Kavach the note is a <C>Shared</C> value, and your callback reads and changes it.</>,
  minutes: 4,
  before: ["memory/shared-state"],
  body: (
    <>
      <P>
        Most C functions that take a callback also take a <C>void*</C>, and give it to every call of the
        callback. A <C>Shared&lt;T&gt;</C> goes there. C&apos;s binary search, <C>bsearch</C>, gives its{" "}
        <C>key</C> to each compare call, so the key can be a <C>Shared</C> that counts the calls:
      </P>
      <Native run={userData} />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>As a parameter of a C function, of a function called through a <C>Ptr</C>, or of a callback, a <C>Shared&lt;T&gt;</C> is a <C>void*</C>: C gets the shared value&apos;s address.</li>
        <li>The callback gets the same <C>Shared</C> back, typed, and reads and changes it as any <C>Shared</C>.</li>
        <li>C holds no count of it. Keep the <C>Shared</C> in a variable that lives as long as C may call back with it, as <C>search</C> does here.</li>
        <li>A binary search of 8 items compares at most 4 of them. How many it takes depends on the C library, so the sample prints only that it stayed in range.</li>
      </ul>
      <H2>Getting it back from C</H2>
      <P>
        A C function may also give the <C>Shared</C> back, declared as <C>-&gt; Shared&lt;T&gt;?</C>. A null pointer
        is <C>none</C>. Windows keeps a window&apos;s state so: <C>SetWindowLongPtrW</C> stores it, and{" "}
        <C>GetWindowLongPtrW</C> gives it back. Nothing checks that C gives back the <C>Shared</C> it was given: the
        declaration says so.
      </P>
      <H2>Use case: counting windows</H2>
      <P>
        Windows&apos; <C>EnumWindows</C> calls a function once for each window, with the state you gave it. This is
        the spec&apos;s code, for Windows only; it reads the machine&apos;s windows, so it isn&apos;t run here:
      </P>
      <SpecCode file={spec} number="10.7" text="EnumWindows" name="main.kav" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/10-modules-and-packages/07-interop.md" line={149} label="spec 10.7 · state for a callback" />
        <SrcRef file="docs/decisions/0154-c-for-system-apis.md" line={59} label="decision 0154" />
        <SrcRef file="compiler/lower/src/lower_c.rs" line={201} symbol="c_shared" />
        <SrcRef file="compiler/lower/src/lower_c_entry.rs" line={27} symbol="c_entry" />
        <SrcRef file="tools/cli/tests/c_system.rs" line={263} symbol="callbacks_get_their_state_back" label="tested" />
        <SrcRef file="tests/conformance/10-modules/c-functions-give-back-state-as-optional/src/main.kav" label="Shared<T>? back, tested" />
      </div>
    </>
  ),
};

export const cVariablesDoc: LessonDoc = {
  lead: "const name: Ptr<T> in an extern c block names a variable of the C library: name is its address, a Ptr<T>, used inside unsafe.",
  simple: <>A C library keeps some values in its own boxes, not behind functions. Kavach gives you the box&apos;s address, so you can look inside it, carefully.</>,
  minutes: 3,
  body: (
    <>
      <P>
        The name is the variable&apos;s address, so its type is written as a <C>Ptr</C>, and every <C>Ptr</C>{" "}
        operation works on it: <C>.read</C>, <C>.write</C>, <C>.address()</C>. Any symbol of the library works, a
        function&apos;s too, which gives the function&apos;s address. Here the address of C&apos;s <C>llabs</C> is
        given its types where it is used:
      </P>
      <Native run={variable} />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>It is no function: <C>name()</C> is a compile error.</li>
        <li>It is used only inside <C>unsafe</C>, as everything from C is.</li>
        <li>On Windows the address is read from the symbol&apos;s import slot (<C>__imp_name</C>), which the linker makes for a DLL&apos;s variable and a static library&apos;s alike.</li>
      </ul>
      <H2>Use case: environ and objc_msgSend</H2>
      <P>
        On Linux and macOS, C&apos;s <C>environ</C> holds the program&apos;s environment. On macOS,{" "}
        <C>objc_msgSend</C> is one function that every Objective-C method call goes through, each with that
        method&apos;s own types. The spec&apos;s code (not run here: it reads the environment, and needs macOS):
      </P>
      <SpecCode file={spec} number="10.7" text="const environ" name="main.kav" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/10-modules-and-packages/07-interop.md" line={172} label="spec 10.7 · C variables" />
        <SrcRef file="docs/decisions/0154-c-for-system-apis.md" line={79} label="decision 0154" />
        <SrcRef file="compiler/checker/src/c_functions.rs" line={45} symbol="check_c_variable" />
        <SrcRef file="compiler/lower/src/lower_c.rs" line={127} symbol="c_variable" />
        <SrcRef file="compiler/backend/cranelift/src/c_calls.rs" line={139} symbol="c_variable" />
        <SrcRef file="tools/cli/tests/c_system.rs" line={174} symbol="c_variables_are_read_through_their_addresses" label="tested" />
        <SrcRef file="tests/conformance/10-modules/c-variables-are-pointers/src/main.kav" label="a Ptr, tested" />
        <SrcRef file="tests/conformance/10-modules/c-variables-are-not-called/src/main.kav" label="not called, tested" />
        <SrcRef file="tests/conformance/10-modules/c-variables-need-unsafe/src/main.kav" label="inside unsafe, tested" />
      </div>
    </>
  ),
};

export const cUnionsDoc: LessonDoc = {
  lead: "union Name { … } in an extern c block declares C's union: a type whose fields all start at the same place, so it holds one of them at a time.",
  simple: <>A C union is one box with several labels. Whatever you put in, every label reads the same bytes, each in its own way. C uses it when a value can be one of several kinds.</>,
  minutes: 4,
  body: (
    <>
      <P>
        Its fields are C&apos;s types: numbers, <C>Bool</C>, <C>Ptr</C>s, records of those, and unions. Its size is
        its largest field&apos;s, rounded up to a multiple of its largest alignment.
      </P>
      <Native run={union} />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>Number(real: 1.5)</C> makes one from one field. Bytes the other fields cover past it are zero.</li>
        <li>Reading a field reads the union&apos;s bytes as that field&apos;s type, so <C>n.whole</C> goes inside <C>unsafe</C>.</li>
        <li>A union isn&apos;t changed in place or copied <C>with</C> a new field: make a new one.</li>
        <li>It goes wherever a C record goes: inside a record (as in <C>Tagged</C>), through a <C>Ptr</C>, and by value.</li>
        <li><C>union</C> is a word only inside <C>extern c</C>. Kavach&apos;s own unions, which know their variant, are <Link href="/docs/types/unions/">different</Link>.</li>
      </ul>
      <H2>Use case: SendInput on Windows</H2>
      <P>
        Windows&apos; <C>INPUT</C> holds a key press or a mouse move in the same place. The spec&apos;s code presses a
        key, so it is shown, not run:
      </P>
      <SpecCode file={spec} number="10.7" text="union InputData" name="main.kav" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/10-modules-and-packages/07-interop.md" line={197} label="spec 10.7 · C unions" />
        <SrcRef file="docs/decisions/0154-c-for-system-apis.md" line={94} label="decision 0154" />
        <SrcRef file="compiler/checker/src/c_functions.rs" line={311} symbol="c_union_field" />
        <SrcRef file="compiler/checker/src/c_functions.rs" line={347} symbol="c_union_read" />
        <SrcRef file="compiler/lower/src/lower_c_layout.rs" line={88} symbol="c_union_value" />
        <SrcRef file="tools/cli/tests/c_system.rs" line={324} symbol="c_unions_share_their_bytes" label="tested" />
        <SrcRef file="tests/conformance/10-modules/c-unions-are-made-from-one-field/src/main.kav" label="one field, tested" />
        <SrcRef file="tests/conformance/10-modules/c-union-fields-are-read-inside-unsafe/src/main.kav" label="read inside unsafe, tested" />
        <SrcRef file="tests/conformance/10-modules/c-unions-are-not-changed-in-place/src/main.kav" label="not changed, tested" />
      </div>
    </>
  ),
};

export const cRecordsBackDoc: LessonDoc = {
  lead: "A callback may take records by value, as C passes structs. It still gives back only a number, a boolean, a Ptr or nothing.",
  simple: <>Some C libraries hand your callback a small filled-in form, not the address of one. Kavach reads the form as C passes it, and your function gets an ordinary Kavach record.</>,
  minutes: 3,
  before: ["other-languages/calling-c/callbacks", "other-languages/calling-c/records"],
  body: (
    <>
      <P>
        C calls a small function the compiler makes. It takes each record as C passes it (in registers, or as the
        address of C&apos;s copy), reads it into a Kavach record, and calls your callback. Here C&apos;s{" "}
        <C>memcpy</C> stands in for a C library that keeps the callback&apos;s address, and the call through it
        passes two records as C would:
      </P>
      <Native run={recordsBack} />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>Point</C> is 8 bytes, so C passes it in one register. <C>Pin</C> is 16 bytes: two registers on Linux and macOS, the address of a copy on Windows.</li>
        <li>A record C would pass on the stack (over 16 bytes on x86-64 Linux and macOS, or once registers run out) is a compile error for now.</li>
        <li>A callback that gives back a record is a compile error for now.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/10-modules-and-packages/07-interop.md" line={18} label="spec 10.7 · callbacks" />
        <SrcRef file="docs/decisions/0154-c-for-system-apis.md" line={117} label="decision 0154" />
        <SrcRef file="compiler/lower/src/lower_c_entry.rs" line={27} symbol="c_entry" />
        <SrcRef file="compiler/kir/src/c_abi.rs" line={123} symbol="passed" />
        <SrcRef file="tools/cli/tests/c_system.rs" line={361} symbol="callbacks_take_records_by_value" label="tested" />
        <SrcRef file="tests/conformance/10-modules/c-callbacks-give-back-plain-values/src/main.kav" label="plain values back, tested" />
      </div>
    </>
  ),
};
