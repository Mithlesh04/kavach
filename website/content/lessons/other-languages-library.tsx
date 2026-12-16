import Link from "next/link";
import { CodeBlock } from "@/components/code-block";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import type { LessonDoc } from "@/lib/chapter";
import { loadSample } from "@/lib/samples";
import { H2, Note, P, SpecCode } from "./parts";
import { Table } from "./spec-table";

// ---------- A Library for Any Language ----------
//
// Spec 10.10 and decision 0221: kavach build --lib, values as JSON, a
// panic in a function that can fail, capabilities in the header, and
// --bind. The headers are real (.lib samples). The bindings need Python,
// .NET, Java, Go, Node.js or Rust to run, so the page quotes the spec for them.

const LIB = "10-modules-and-packages/10-a-library-for-other-languages.md";
const mathlib = loadSample("interop/mathlib.lib");
const shop = loadSample("interop/shop.lib");
const points = loadSample("interop/points.lib");
const list = "m-0 flex list-disc flex-col gap-1.5 pl-5";

export const libraryDoc: LessonDoc = {
  lead: "kavach build --lib turns Kavach code into a shared library with a C header, and --bind writes ready bindings for Python, C#, Java, Go, Node.js and Rust.",
  simple: <>Like a spare part that fits many makes of car, <C>kavach build --lib</C> turns your Kavach code into a piece other languages can plug in and use. You can write just one part of a program in Kavach.</>,
  minutes: 7,
  before: ["tools/modules/pub"],
  body: (
    <>
      <CodeBlock code={mathlib.code} file={mathlib.file} />
      <P><C>kavach build --lib mathlib.kav</C> writes the library and this header, word for word:</P>
      <CodeBlock code={mathlib.output ?? ""} file="out/mathlib.h" lang="c" />
      <ul className={list}>
        <li>Each <C>pub(out)</C> function, the ones a library offers, becomes a C function named after the library: <C>mathlib_add</C>. What isn&apos;t <C>pub(out)</C> stays inside.</li>
        <li>Any language that can call C can call it: Python&apos;s <C>ctypes</C>, Node-API, JNI, cgo, P/Invoke.</li>
        <li>Text the library gives back is freed with <C>mathlib_free</C>; an error&apos;s reason comes from <C>mathlib_last_error</C>.</li>
      </ul>
      <Note>
        You don&apos;t have to rewrite a system to use Kavach in it: write the fast or safety-critical part in Kavach,
        and call it from the code you have. The repository&apos;s own tests do exactly this from Python, C#, Java,
        Go, Node.js and Rust.
      </Note>
      <H2>Values as JSON</H2>
      <P>
        Numbers, <C>Bool</C>, <C>Ptr</C> and <C>String</C> cross as C types. So does a record of numbers and <C>Bool</C>s, as a{" "}
        <a href="#records-as-c-structs">C struct</a>. Every other value, a record with text in it, a list, a dict, an
        optional or a union, crosses as UTF-8 JSON text, in the form <C>json.stringify</C> writes. The header
        names the Kavach types in a comment above the function:
      </P>
      <CodeBlock code={shop.code} file={shop.file} />
      <CodeBlock code={shop.output ?? ""} file="out/shop.h" lang="c" />
      <Table
        header={["Kavach", "Crosses as", "In shop.h"]}
        rows={[
          ["`Int`, `Float`, `Float32`, `Bool`", "`int64_t`, `double`, `float`, `bool`", "`int64_t under`"],
          ["`String` in, `String` out", "`const char*` in; `char*` out, freed with `shop_free`", "`const char* name`"],
          ["`[Item]`, and any other value", "JSON text, in and out", "`const char* items`, and a `char*` result"],
          ["`-> T ! E`", "an `int32_t` code; the value goes to a last parameter, `T* result`", "`int32_t shop_pick(…, int64_t* result)`"],
        ]}
      />
      <ul className={list}>
        <li>Text that isn&apos;t JSON of the parameter&apos;s type panics.</li>
        <li>A function with type parameters, a hook, or one taking or giving a function, or a <C>Ptr</C> inside another type, is not exported. A type with no JSON form, such as a <C>Task</C>, isn&apos;t either. The build lists each one with the reason; they stay usable from Kavach.</li>
        <li>An error&apos;s code is its variant, counting from 1, as the <C>#define</C> lines name them.</li>
      </ul>
      <H2>Records as C structs</H2>
      <P>
        A record whose fields are numbers, <C>Bool</C>s and records of the same kind crosses by value, with no JSON.
        The header declares it as a C <C>struct</C> named after the library and the record, with its fields in their
        order:
      </P>
      <CodeBlock code={points.code} file={points.file} />
      <CodeBlock code={points.output ?? ""} file="out/points.h" lang="c" />
      <ul className={list}>
        <li>A function that can fail writes the record through its <C>result</C> pointer, as <C>points_near</C> does.</li>
        <li>A record with text, a list, an optional, a <C>Ptr</C> or a secret field in it, one of a generic type, and one with no fields cross as JSON instead. So does a union.</li>
        <li>A record coming in is checked against its <Link href="/docs/errors/contracts/invariant/">invariants</Link>: one that breaks a rule panics.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={`docs/spec/${LIB}`} line={49} symbol="Records as C structs" label="spec 10.10 · records as C structs" />
        <SrcRef file="compiler/lower/src/library_struct.rs" line={144} symbol="typedef struct" label="the struct in the header" />
        <SrcRef file="docs/decisions/0228-records-by-value-and-rust-bindings.md" label="decision 0228" />
      </div>
      <H2>A panic in a function that can fail</H2>
      <P>
        In a function that can fail (<C>!</C>), a panic stops only that call, as a panic stops only its task. The call
        returns <C>SHOP_PANICKED</C> (-1), lets go of what it held, and <C>shop_last_error()</C> says what happened.
        Here <C>pick</C> reads past the end of the list:
      </P>
      <SpecCode file={LIB} number="10.10" text="SHOP_PANICKED" lang="c" />
      <P>In a function that can&apos;t fail, and in a library built with Cranelift, a panic still ends the whole process.</P>
      <H2>Capabilities</H2>
      <P>
        An exported function may use what its <C>uses</C> clause lists. The program that loads the library is its
        owner, as <C>main</C> is. The header shows them in a comment, <C>{"/* uses Console */"}</C> above{" "}
        <C>shop_hello</C>, and the bindings in their doc comments.
      </P>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={`docs/spec/${LIB}`} label="spec 10.10" />
        <SrcRef file="compiler/lower/src/library.rs" line={225} symbol="library" label="the header" />
        <SrcRef file="compiler/lower/src/library_json.rs" line={74} symbol="wrappers" label="values as JSON" />
        <SrcRef file="compiler/backend/llvm/src/library_guard.rs" label="a panic stops the call" />
        <SrcRef file="tools/cli/tests/library.rs" line={100} symbol="other_languages_call_a_kavach_library" label="tested" />
      </div>
      <H2>Bindings for each language</H2>
      <P>
        <C>kavach build --lib --bind python,csharp,java,go,node,rust</C> also writes one source file per language named,
        beside the library and its header. Each file loads the library, declares every export, copies text both ways,
        frees what the library gives, and turns JSON text into the language&apos;s own values:
      </P>
      <Table
        header={["--bind", "File", "Through", "Names", "Loads the library from"]}
        rows={[
          ["`python`", "`shop.py`", "`ctypes`", "`check_age`", "the bindings' own folder"],
          ["`csharp`", "`Shop.cs`, the class `Kavach.Shop`", "`DllImport`", "`CheckAge`", "where the system finds libraries"],
          ["`java`", "`Shop.java`", "the FFM API, Java 22 or later", "`checkAge`", "where the system finds libraries"],
          ["`go`", "`shop.go`, the package `shop`", "cgo", "`CheckAge`", "the package's folder, linked"],
          ["`node`", "`shop.js`", "the npm package `koffi`", "`checkAge`", "the bindings' own folder"],
          ["`rust`", "`shop.rs`, a Rust module", "Rust's standard library only", "`check_age`", "the folder the crate's `build.rs` names"],
        ]}
      />
      <ul className={list}>
        <li>An error becomes the language&apos;s own: an exception named after the error type, Go&apos;s <C>(T, error)</C>, or Rust&apos;s <C>Result&lt;T, Error&gt;</C>, holding the variant&apos;s name and the error&apos;s text. A panic becomes <C>Panicked</C>.</li>
        <li>Java and Rust have no values of their own for JSON, so their bindings keep the text.</li>
        <li>A record that crosses by value becomes the language&apos;s own struct, with the same fields.</li>
      </ul>
      <SpecCode file={LIB} number="10.10" text="import shop" name="main.py" lang="python" />
      <SpecCode file={LIB} number="10.10" text="mod shop;" name="main.rs" lang="rust" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={`docs/spec/${LIB}`} label="spec 10.10 · bindings" />
        <SrcRef file="interop/bind/src/lib.rs" line={54} symbol="bindings" label="what --bind writes" />
        <SrcRef file="tools/cli/tests/bindings.rs" line={210} symbol="python_calls_a_library_through_its_bindings" label="Python, tested" />
        <SrcRef file="tools/cli/tests/bindings.rs" line={370} symbol="csharp_calls_a_library_through_its_bindings" label="C#, tested" />
        <SrcRef file="tools/cli/tests/bindings.rs" line={431} symbol="java_calls_a_library_through_its_bindings" label="Java, tested" />
        <SrcRef file="tools/cli/tests/bindings.rs" line={325} symbol="go_calls_a_library_through_its_bindings" label="Go, tested" />
        <SrcRef file="tools/cli/tests/bindings.rs" line={265} symbol="node_calls_a_library_through_its_bindings" label="Node.js, tested" />
        <SrcRef file="tools/cli/tests/bindings.rs" line={475} symbol="rust_calls_a_library_through_its_bindings" label="Rust, tested" />
      </div>
      <H2>Kavach calling other languages</H2>
      <P>The other way round, Kavach reaches code in another language in one of three ways:</P>
      <ul className={list}>
        <li>A library with a C interface, whatever language wrote it (C, C++, Rust, Zig, Go built with <C>-buildmode=c-shared</C>): <Link href="/docs/other-languages/calling-c/">extern c</Link>.</li>
        <li>A program in any language: <Link href="/docs/standard-library/running-programs/">std.process</Link>, with JSON over its input and output.</li>
        <li>A service: <Link href="/docs/networks/http/">HTTP</Link> or <Link href="/docs/networks/grpc/">gRPC</Link>.</li>
      </ul>
      <P>
        There is no <C>extern python</C> or <C>extern js</C>. Python or JavaScript code in the same process is for a
        package built on <Link href="/docs/other-languages/calling-c/libraries-loaded-while-running/">extern c library</Link>,
        through CPython&apos;s C API or Node-API. Such a package needs <C>unsafe</C>, and its functions say{" "}
        <C>uses Foreign</C>, so callers see that they run code Kavach can&apos;t check.
      </P>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={`docs/spec/${LIB}`} label="spec 10.10 · calling other languages" />
        <SrcRef file="docs/spec/10-modules-and-packages/07-interop.md" label="spec 10.7 · Python and JavaScript" />
        <SrcRef file="docs/decisions/0221-calling-kavach-from-other-languages.md" label="decision 0221" />
        <SrcRef file="docs/decisions/0026-a-library-for-other-languages.md" label="decision 0026" />
      </div>
    </>
  ),
};
