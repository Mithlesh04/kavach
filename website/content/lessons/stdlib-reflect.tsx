import Link from "next/link";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import type { LessonDoc } from "@/lib/chapter";
import { specTables } from "@/lib/spec-tables";
import { Ex, Files, H2, P, SpecCode } from "./parts";
import { Table } from "./spec-table";

// ---------- Reflection ----------
//
// Spec 14.32: what a type or a module offers, its members. The calls
// table and the types block come from the spec itself.

const FILE = "14-standard-library/32-reflect.md";

function CallsTable() {
  const t = specTables(FILE, "14.32")[0];
  if (!t || !t.rows[0][0].includes("members()")) throw new Error("spec 14.32: the first table no longer lists members()");
  return <Table header={t.header} rows={t.rows} wrapFirst />;
}

export const reflectDoc: LessonDoc = {
  lead: "std.reflect tells a program what a type or a module offers: its members, each a field, method, function, type or constant, with its parameters, what it gives, and where it comes from. reflect.type_of(x) gives any value's type.",
  simple: <>A type&apos;s members are the things you can write after a dot: <C>order.total</C>, <C>name.upper()</C>. Reflection hands a program that list, so a tool, plugin or library can adapt to code it has never seen.</>,
  minutes: 5,
  before: ["types/records", "types/extend"],
  body: (
    <>
      <P>
        <C>T.members()</C> lists a type&apos;s fields and methods, sorted by name. Each is a <C>Member</C>: its{" "}
        <C>name</C>, its <C>kind</C>, its <C>params</C> and its <C>result</C>:
      </P>
      <Ex name="reflect/members" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>members()</C>, <C>has_member</C> and module <C>members()</C> need no <C>use</C>: the compiler gives them to every type and module.</li>
        <li><C>use std.reflect.{"{MemberKind}"}</C> is only for naming the types, as <C>MemberKind.Method</C> here. They are declared in <C>stdlib/reflect/reflect.kav</C>.</li>
        <li>A field&apos;s <C>result</C> is its type, and it has no <C>params</C>. A method&apos;s <C>params</C> leave out <C>self</C>.</li>
        <li>Every list is worked out while compiling, so asking costs nothing at run time.</li>
      </ul>
      <CallsTable />
      <H2>Where a member comes from</H2>
      <P>
        <C>origin</C> says whether Kavach gives a member (<C>BuiltIn</C>), the type declares it (<C>Declared</C>),
        or an <Link href="/docs/types/extend/"><C>extend</C></Link> adds it, with the module that adds it:
      </P>
      <Ex name="reflect/extended" />
      <P>
        The module is the file&apos;s name: <C>extended</C> for <C>extended.kav</C>. This finds every method a
        program added to a built-in type, for a tool that lists them or checks two modules don&apos;t clash.
      </P>
      <H2>Does it have this member?</H2>
      <P>
        <C>x.has_member(&quot;name&quot;)</C> answers for <C>x</C>&apos;s type, fields and methods alike, built in
        too: a list has <C>len</C>.
      </P>
      <Ex name="reflect/has-member" />
      <P>
        The name must be a text literal, as the compiler answers while compiling. A name from a variable is a
        compile error:
      </P>
      <Ex name="reflect/has-member-name.fails" />
      <P>
        On an <Link href="/docs/types/interface-values/">interface value</Link>, the answer is about the interface,
        not the value inside it. <C>s</C> holds a <C>Square</C>, which has <C>side</C>, but a <C>Shape</C> has only{" "}
        <C>area</C>:
      </P>
      <Ex name="reflect/interface" />
      <H2>Generic types and collections</H2>
      <P>
        A generic type&apos;s members show its type parameters by name: <C>Box&lt;T&gt;</C>&apos;s <C>get</C> gives{" "}
        <C>T</C>. For the collections, write <C>List</C>, <C>Dict</C>, <C>Set</C> or <C>Ring</C>: <C>T</C> is the
        item type, and <C>K</C> and <C>V</C> a dict&apos;s key and value. A collection also lists the methods only
        some items allow: <C>List.members()</C> has <C>join</C>, for lists of text, and <C>sort</C>, <C>min</C>{" "}
        and <C>max</C>, for items with an order. The compiler knows a built-in method&apos;s
        parameter types but not their names, so they are named <C>a</C>, <C>b</C> and on:
      </P>
      <Ex name="reflect/generic" />
      <H2>What a module offers</H2>
      <P>
        <C>m.members()</C> lists a module&apos;s <C>pub</C> functions, types and constants. A standard library
        module also lists the functions the compiler provides, with origin <C>BuiltIn</C>, beside those written in
        Kavach, with origin <C>Declared</C>: <C>math.members()</C> has <C>abs</C> and <C>sin</C> from the compiler,
        and <C>gcd</C> from <C>stdlib/math</C>. A capital letter in their types is a type the call
        settles: <C>F</C> is <C>Float</C> or <C>Float32</C>, <C>N</C> any number type, and <C>T</C> any type. A
        result of nothing is <C>Nothing</C>:
      </P>
      <Ex name="reflect/module" />
      <P>
        Your own modules work the same way. Here <C>src/shop.kav</C> declares a constant, a type and two functions;
        <C>with_tax</C> isn&apos;t <C>pub</C>, so the module doesn&apos;t offer it:
      </P>
      <Files name="reflect/own-module" first={["src/shop.kav", "src/main.kav"]} />
      <H2>Functions only the standard library may call</H2>
      <P>
        Much of the standard library is written in Kavach, on top of functions the runtime provides that work by a
        number or give raw text. The built-in catalog marks them <C>std</C>: those whose names end in <C>_id</C>{" "}
        (<C>process.start_id</C>, <C>window.open_id</C>, <C>log.metric_id</C>), <C>log.trace_id_text</C>,{" "}
        <C>log.traceparent_text</C>, <C>fs.stat</C> and <C>cli.stop_hold</C>. They are for the standard library
        only. A program calls the functions built on them, and a call to one anywhere else is refused:
      </P>
      <Ex name="reflect/std-only.fails" />
      <P>
        So they aren&apos;t members either, and the editor&apos;s completion doesn&apos;t offer them. A call to{" "}
        <C>fs.stat</C> is told to use <C>fs.info</C> instead. <C>fs.members()</C> lists <C>info</C> but not{" "}
        <C>stat</C>, and <C>cli.members()</C> lists <C>on_stop</C> but not <C>stop_hold</C>:
      </P>
      <Ex name="reflect/std-only-members" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/14-standard-library/01-organization.md" line={18} label="spec 14.1 · for the standard library only" />
        <SrcRef file="docs/spec/14-standard-library/32-reflect.md" line={82} label="spec 14.32 · not members" />
        <SrcRef file="docs/decisions/0168-one-built-in-catalog.md" label="decision 0168 · one built-in catalog" />
        <SrcRef file="compiler/checker/src/std_hooks.rs" line={15} symbol="fn std_hook_place" label="where a call is refused" />
        <SrcRef file="compiler/checker/src/stdlib.rs" line={132} symbol="fs.stat" label="fs.stat, refused" />
        <SrcRef file="compiler/checker/src/catalog.rs" line={114} symbol="fn catalog_functions" label="where members leave them out" />
        <SrcRef file="tests/conformance/14-standard-library/std-hooks-are-only-for-the-standard-library.kav" label="refused, tested" />
        <SrcRef file="tests/conformance/14-standard-library/reflect-std-members-leave-out-hooks.kav" label="not members, tested" />
      </div>
      <H2>A value&apos;s type: type_of</H2>
      <P>
        <C>reflect.type_of(x)</C> gives <C>x</C>&apos;s type, a <C>Type</C>. Its <C>name</C> is the whole type as
        code writes it, item types included, and its <C>kind</C> a <C>reflect.Kind</C>, for checks and{" "}
        <C>match</C>. A <C>Type</C> prints as its name, and compares with a type&apos;s name:
      </P>
      <Ex name="reflect/type-of" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>type_of</C> is a function of the module, so it needs <C>use std.reflect</C>; naming <C>Kind</C> needs <C>use std.reflect.{"{Kind}"}</C>.</li>
        <li>JavaScript&apos;s <C>typeof</C> gives loose text: <C>[]</C> and <C>null</C> are both <C>&quot;object&quot;</C>. A <C>Kind</C> is checked by the compiler, and the name keeps <C>[Int]</C>, which Python and Java lose.</li>
        <li><C>Kind</C> has one variant per built-in type, one per collection, and <C>Record</C>, <C>Union</C>, <C>Enum</C>, <C>Optional</C>, <C>Function</C>, <C>Interface</C> and a few more for the rest.</li>
      </ul>
      <P>
        Mostly the type is known while compiling. An <Link href="/docs/types/interface-values/">interface value</Link>{" "}
        or an <Link href="/docs/types/unions/inline-unions/">inline union</Link> gives the type of what it holds when
        the program runs:
      </P>
      <Ex name="reflect/type-of-runtime" />
      <P>
        Inside generic code, a value of type <C>T</C> gives the type the running call gave <C>T</C>, as Go&apos;s{" "}
        <C>reflect.TypeOf</C> and Rust&apos;s <C>type_name::&lt;T&gt;()</C> do. A{" "}
        <Link href="/docs/types/distinct-types/">distinct type</Link> keeps its own name:
      </P>
      <Ex name="reflect/type-of-generic" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={`docs/spec/${FILE}`} line={37} symbol="Inside generic code" label="spec 14.32 · type_of in generic code" />
        <SrcRef file="compiler/checker/src/type_of.rs" line={40} symbol="Generic(Ty" label="the answer for each call" />
        <SrcRef file="compiler/interp/src/reflect.rs" line={50} symbol="TypeOf::Generic" label="in the interpreter" />
        <SrcRef file="compiler/lower/src/lower_reflect.rs" line={65} symbol="TypeOf::Generic" label="in native code" />
        <SrcRef file="tests/conformance/14-standard-library/type-of-gives-a-kind-and-a-name.kav" label="kind and name, tested" />
        <SrcRef file="tests/conformance/14-standard-library/type-of-an-inline-union-gives-its-member.kav" label="an inline union, tested" />
        <SrcRef file="tests/conformance/14-standard-library/type-of-in-generic-code-gives-the-calls-type.kav" label="generic code, tested" />
      </div>
      <H2>The types</H2>
      <P>Every call gives these types, declared in <C>stdlib/reflect/reflect.kav</C>:</P>
      <SpecCode file={FILE} number="14.32" text={"pub type Member"} />
      <P>
        Types are written as in code: <C>[Int]</C>, <C>String?</C>, <C>fn(Int) -&gt; Bool</C>. A member that
        isn&apos;t <C>pub</C> is listed only inside its own package, where it can be used.
      </P>
      <P>
        Not yet: a few standard library functions the compiler types on its own, such as <C>json.decode&lt;T&gt;</C>,{" "}
        <C>net.connect</C> and <C>crypto.sha256</C>, and constants such as <C>math.pi</C>, in <C>m.members()</C>;
        and a member&apos;s documentation comment.
      </P>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={`docs/spec/${FILE}`} label="spec 14.32 · std.reflect" />
        <SrcRef file="stdlib/reflect/reflect.kav" label="reflect.kav" />
        <SrcRef file="compiler/checker/src/reflect.rs" label="compiler/checker/src/reflect.rs" />
        <SrcRef file="tests/conformance/14-standard-library/reflect-lists-members.kav" label="members, tested" />
        <SrcRef file="tests/conformance/14-standard-library/has-member-takes-a-literal.kav" label="has_member's literal, tested" />
        <SrcRef file="tests/conformance/10-modules/a-modules-members-are-what-it-offers/src/main.kav" label="your own module, tested" />
      </div>
    </>
  ),
};
