import Link from "next/link";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import type { LessonDoc } from "@/lib/chapter";
import { Ex, Files, H2, Note, P } from "./parts";
import { WhatIsTested } from "./tested-table";

// ---------- Unknown ----------
//
// Spec 2.23 (decision 0179): `Unknown` holds one value of any type. Any
// value goes in, keeping its whole type; nothing reads it until `is` or a
// `match` type arm checks that type. TypeScript's `unknown`, not `any`.

const SPEC = "docs/spec/02-types/23-unknown.md";
const TESTS = "tests/conformance/02-types";
const list = "m-0 flex list-disc flex-col gap-1.5 pl-5";

export const unknownDoc: LessonDoc = {
  lead: "Unknown holds one value of any type. Any value goes in, but nothing can be done with it until is or match checks its type.",
  simple: <>An <C>Unknown</C> is a sealed parcel: anything fits inside, and the label on it says what it is. You can pass the parcel along, but to use what is inside you first read the label, with <C>is</C> or <C>match</C>.</>,
  minutes: 6,
  before: ["types/unions/inline-unions", "types/interface-values"],
  body: (
    <>
      <Ex name="unknown/describe" />
      <ul className={list}>
        <li><C>Unknown</C> is built in, so it needs no <C>use</C>.</li>
        <li>It is TypeScript&apos;s <C>unknown</C>, not its <C>any</C>: the compiler never lets you use the value without checking its type first.</li>
        <li>Use it where other code decides a value&apos;s type: a cache, an event&apos;s payload, a plugin&apos;s settings.</li>
      </ul>
      <Note>
        When the types are a few known ones, an <Link href="/docs/types/unions/inline-unions/">inline union</Link> such
        as <C>String | Int</C> says more, and its <C>match</C> must cover them all. Data from outside, in JSON&apos;s
        shape, is a <Link href="/docs/standard-library/json/json-values/">Json</Link>. Code that works the same way on
        every type is <Link href="/docs/types/generics/">generic</Link>.
      </Note>
      <H2>Putting a value in</H2>
      <P>
        Any value fits where an <C>Unknown</C> is expected: a typed <C>const</C> or <C>let</C>, an argument, a field, a
        returned value, an item of a list or dict. Nothing is written for it. The value keeps its whole type, as it had
        it when it went in:
      </P>
      <Ex name="unknown/keeps-type" />
      <ul className={list}>
        <li>An inline union&apos;s value goes in as the member it holds, and an <Link href="/docs/types/interface-values/">interface value</Link> as the value it holds, as <C>reflect.type_of</C> gives them.</li>
        <li>An optional keeps its whole type: an <C>Int?</C> stays an <C>Int?</C>, even while it holds a number. So does an optional inline union, <C>(String | Int)?</C>.</li>
        <li>Inside a generic function, or a generic type&apos;s method, a value of type <C>T</C> goes in with the type the running call gives <C>T</C>.</li>
        <li>A value with no type yet, such as <C>[]</C> or <C>none</C> alone, is a compile error that asks for its type: <C>const empty: [Int] = []</C>.</li>
        <li><C>Unknown</C> is never inferred: it is used only where it is written. Branches of different types are still a compile error.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={`${TESTS}/an-unknown-keeps-the-whole-type-of-its-value.kav`} label="whole type, tested" />
        <SrcRef file={`${TESTS}/an-inline-union-goes-into-an-unknown-as-its-member.kav`} label="inline union, tested" />
        <SrcRef file={`${TESTS}/an-interface-value-goes-into-an-unknown-as-its-value.kav`} label="interface value, tested" />
        <SrcRef file={`${TESTS}/an-optional-inline-union-goes-into-an-unknown-whole.kav`} label="optional union, tested" />
        <SrcRef file={`${TESTS}/a-generic-value-goes-into-an-unknown-as-its-calls-type.kav`} label="generic, tested" />
        <SrcRef file={`${TESTS}/an-unknown-is-never-inferred.kav`} label="never inferred, tested" />
      </div>
      <P>
        Inside generic code, &quot;the type the running call gives <C>T</C>&quot; is exact: a{" "}
        <Link href="/docs/types/distinct-types/">distinct type</Link> such as <C>NetId</C> stays a <C>NetId</C>, not
        the <C>Int</C> it holds, through calls from other generic functions too:
      </P>
      <Ex name="unknown/generic-distinct" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={SPEC} line={43} symbol="Inside a generic function or a generic type's method" label="spec 2.23 · generic code" />
        <SrcRef file="compiler/checker/src/unknown_finds.rs" line={49} symbol="fn find_generic_unknowns" label="each type a call gives" />
        <SrcRef file="compiler/lower/src/lower_unknown.rs" line={108} symbol="fn with_types" label="in native code" />
        <SrcRef file={`${TESTS}/a-generic-function-keeps-a-distinct-type-in-an-unknown.kav`} label="distinct type, tested" />
        <SrcRef file={`${TESTS}/a-generic-method-keeps-a-distinct-type-in-an-unknown.kav`} label="in a method, tested" />
      </div>
      <P>
        A list of another type is not a list of <C>Unknown</C>: an <C>[Unknown]</C> may later get any value, an{" "}
        <C>[Int]</C> only numbers. A whole <C>[Int]</C> still fits <C>Unknown</C> as one value, and a list written out
        where <C>[Unknown]</C> is expected fits item by item:
      </P>
      <Ex name="unknown/list.fails" />
      <H2>What works without a check</H2>
      <P>
        <C>print</C>, text with <C>{"{…}"}</C>, <C>==</C> and <C>reflect.type_of</C> work on the value it holds. Two
        values are equal when they hold the same type and equal values; nothing is converted, so <C>1</C> and{" "}
        <C>1.0</C> are not equal:
      </P>
      <Ex name="unknown/without-check" />
      <P>
        Everything else is a compile error: a field, a method, an index, an operator such as <C>+</C>, a call, a{" "}
        <C>for</C>, a conversion such as <C>Int(x)</C>, and passing it where another type is expected. The help line
        shows how to check the type first:
      </P>
      <Files name="unknown/method" first={["src/main.kav"]} />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="compiler/checker/src/unknown.rs" line={227} symbol="fn unknown_help" label="the help line" />
        <SrcRef file={`${TESTS}/unknowns-compare-by-type-and-value.kav`} label="==, tested" />
        <SrcRef file={`${TESTS}/unknown-equality-never-converts.kav`} label="never converts, tested" />
        <SrcRef file={`${TESTS}/an-unknown-is-used-only-after-a-check.kav`} label="only after a check, tested" />
        <SrcRef file={`${TESTS}/an-unknown-fits-no-other-type.kav`} label="fits no other type, tested" />
      </div>
      <H2>Checking its type: is</H2>
      <P>
        <C>x is T</C> works as on an inline union: inside <C>if x is T {"{ … }"}</C>, <C>x</C> is a <C>T</C>. Several
        types joined by <C>|</C> give that inline union. In the <C>else</C>, <C>x</C> is still an <C>Unknown</C>:
      </P>
      <Ex name="unknown/is" />
      <P>
        The check is exact. It compares the whole type the value went in with, a list&apos;s item type included. An{" "}
        <C>Int?</C> is not an <C>Int</C>, even while it holds a number:
      </P>
      <Ex name="unknown/exact" />
      <ul className={list}>
        <li>A function keeps its whole type, its <C>uses</C> part too, so a check never lets it past a limit its type didn&apos;t have.</li>
        <li>A type private to another module can&apos;t be named there, so it can&apos;t be checked there.</li>
        <li>Not yet: an interface as <C>T</C> (<C>x is Describe</C>), and a variant (<C>x is Shape.Circle</C>): check <C>x is Shape</C> first.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="compiler/checker/src/unknown.rs" line={135} symbol="fn unknown_test" label="the check" />
        <SrcRef file={`${TESTS}/is-narrows-an-unknown.kav`} label="is, tested" />
        <SrcRef file={`${TESTS}/a-check-on-an-unknown-is-exact.kav`} label="exact, tested" />
        <SrcRef file={`${TESTS}/a-check-on-an-unknown-keeps-a-functions-limit.kav`} label="a function's limit, tested" />
        <SrcRef file={`${TESTS}/else-does-not-narrow-an-unknown.kav`} label="else, tested" />
        <SrcRef file={`${TESTS}/an-unknown-is-not-checked-against-an-interface-yet.kav`} label="no interface yet, tested" />
      </div>
      <H2>Checking its type: match</H2>
      <P>
        In a <C>match</C>, the arms are type arms, with or without a guard. Other patterns, such as <C>42</C>, are
        compile errors: take the type first, then match on the value it gives.
      </P>
      <Ex name="unknown/match" />
      <P>Any type may be inside, so a <C>_ =&gt;</C> arm is needed:</P>
      <Ex name="unknown/match-wildcard.fails" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="compiler/checker/src/coverage.rs" line={38} symbol="is_unknown" label="the _ arm, the check" />
        <SrcRef file={`${TESTS}/a-match-on-an-unknown-takes-type-arms.kav`} label="type arms, tested" />
        <SrcRef file={`${TESTS}/a-match-on-an-unknown-needs-a-wildcard-arm.kav`} label="_ arm, tested" />
        <SrcRef file={`${TESTS}/a-value-pattern-on-an-unknown-is-an-error.kav`} label="other patterns, tested" />
      </div>
      <H2>As a key</H2>
      <P>
        A dict&apos;s key or a set&apos;s item may be an <C>Unknown</C>. Keys are equal as <C>==</C> says, so{" "}
        <C>1</C> and <C>1.0</C> are two keys:
      </P>
      <Ex name="unknown/keys" />
      <SrcRef file={`${TESTS}/an-unknown-can-be-a-dict-key.kav`} label="keys, tested" />
      <H2>JSON</H2>
      <P><C>json.of</C> and <C>json.stringify</C> write the value an <C>Unknown</C> holds:</P>
      <Ex name="unknown/json" />
      <P>
        Reading has no type to read with, so <C>json.decode</C> into a type that holds an <C>Unknown</C> is a compile
        error, and so are <C>json.schema</C>, <C>ask&lt;T&gt;</C> and <C>cli.parse&lt;T&gt;</C>. The help line says to
        write <C>Json</C> there:
      </P>
      <Ex name="unknown/json-decode.fails" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="compiler/checker/src/json.rs" line={17} symbol="UNKNOWN_JSON" label="the message" />
        <SrcRef file={`${TESTS}/json-writes-what-an-unknown-holds.kav`} label="writing, tested" />
        <SrcRef file={`${TESTS}/json-does-not-decode-into-an-unknown.kav`} label="reading, tested" />
      </div>
      <H2>Other rules</H2>
      <ul className={list}>
        <li>A <Link href="/docs/agents/secrets/">secret</Link> stays secret inside an <C>Unknown</C>, and so does what a check takes out of it. A record&apos;s <C>secret</C> field prints as <C>&lt;secret&gt;</C> from inside one too.</li>
        <li><C>Unknown</C> is not a member of an inline union: <C>Int | Unknown</C> is a compile error that says to write <C>Unknown</C>. <C>Unknown?</C> is an optional <C>Unknown</C>.</li>
        <li>An <C>Unknown</C> given where one is expected is passed as it is, never one inside another.</li>
        <li>It implements no interface, so it doesn&apos;t meet a bound such as <C>T: Display</C>. A type parameter without a bound takes it: <C>Box&lt;Unknown&gt;</C>.</li>
        <li>It costs a little: the value carries its type while the program runs, and may be kept one step away, so a list of <C>Unknown</C> is bigger and slower to read than a list of one type.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={`${TESTS}/a-secret-stays-secret-in-an-unknown.kav`} label="secrets, tested" />
        <SrcRef file={`${TESTS}/a-secret-field-is-hidden-inside-an-unknown.kav`} label="secret fields, tested" />
        <SrcRef file={`${TESTS}/unknown-is-not-a-member-of-an-inline-union.kav`} label="not a member, tested" />
        <SrcRef file={`${TESTS}/an-optional-unknown-may-be-none.kav`} label="Unknown?, tested" />
        <SrcRef file={`${TESTS}/an-unknown-is-passed-as-it-is.kav`} label="passed as it is, tested" />
        <SrcRef file={`${TESTS}/unknown-implements-no-interface.kav`} label="no interfaces, tested" />
        <SrcRef file={`${TESTS}/a-type-parameter-takes-an-unknown.kav`} label="Box<Unknown>, tested" />
      </div>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={SPEC} line={1} symbol="2.23 Unknown" label="spec 2.23 · Unknown" />
        <SrcRef file="docs/decisions/0179-the-unknown-type.md" label="decision 0179" />
        <SrcRef file="compiler/checker/src/unknown.rs" line={24} symbol="fn fits_unknown" label="what goes in" />
        <SrcRef file="compiler/resolver/src/prelude.rs" line={80} symbol="Unknown" label="a built-in name" />
        <SrcRef file="compiler/checker/src/ty.rs" line={324} symbol="pub const UNKNOWN" label="the type" />
      </div>
      <WhatIsTested number="2.23" />
    </>
  ),
};
