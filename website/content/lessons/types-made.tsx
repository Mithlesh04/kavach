import Link from "next/link";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import type { LessonDoc } from "@/lib/chapter";
import { Ex, H2, P } from "./parts";
import { Table } from "./spec-table";
import { WhatIsTested } from "./tested-table";

// ---------- Types Made from Other Types ----------
//
// Spec 2.24 (decision 0185): `User without password` and `User only id,
// name` make a new record type from an existing one, and `u.without(…)`,
// `u.only(…)` the value; `partial User` makes every field one that may
// be left out.

const SPEC = "docs/spec/02-types/24-types-made-from-types.md";
const TESTS = "tests/conformance/02-types";

export const madeTypesDoc: LessonDoc = {
  lead: "User without password and User only email, password make a new type from a record's fields, and stay in step with it: add a field to User, and User without password has it too.",
  simple: <>Think of a form with a box for a password. To show the form to others, you cover that box: the rest is the same form. A type made with <C>without</C> is that covered copy, and it changes whenever the original form does.</>,
  minutes: 6,
  before: ["types/records", "types/anonymous-records"],
  body: (
    <>
      <Ex name="made/basics" />
      <Table
        header={["Form", "What it means", "Example", "Result"]}
        rows={[
          ["`R without a, b`", "The type `R` with every field but `a` and `b`", "`User without password`", "Fields `id`, `name`, `email`"],
          ["`R only a, b`", "The type `R` with just `a` and `b`", "`User only email, password`", "Fields `email`, `password`"],
          ["`v.without(a, b)`", "The value `v` with those fields left out", "`anna.without(password)`", "`(id: 1, name: \"Anna\", email: \"anna@example.com\")`"],
          ["`v.only(a, b)`", "The value `v` with only those fields", "`anna.only(id)`", "`(id: 1)`"],
        ]}
      />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>
          The words are built into the language and need no <C>use</C>. They are TypeScript&apos;s <C>Omit</C> and{" "}
          <C>Pick</C>.
        </li>
        <li>
          The result is an <Link href="/docs/types/anonymous-records/">anonymous record</Link>, so{" "}
          <C>User only id, name</C> is the same type as <C>(id: Int, name: String)</C> written out. A{" "}
          <C>secret</C> field or a JSON name makes it another type: see{" "}
          <Link href="#secret-fields">below</Link>.
        </li>
        <li>The type is worked out when compiling, so it costs nothing while the program runs.</li>
        <li>
          A <C>secret</C> field stays secret, and still prints as <C>&lt;secret&gt;</C>. A field left out with{" "}
          <C>without</C> is not in the value at all, which is a stronger promise.
        </li>
        <li><C>without</C> and <C>only</C> are keywords only inside a type. Elsewhere they are ordinary names.</li>
      </ul>
      <H2>Dropping a field is always written</H2>
      <P>
        A whole <C>User</C> doesn&apos;t fit where a <C>User without password</C> is expected, even though it has every
        field the type needs. So the place where a password is dropped is always in the code. The help line says{" "}
        <C>write `u.without(password)`</C>:
      </P>
      <Ex name="made/whole-record.fails" />
      <P>Each name must be a field of the record, and the message lists the fields it has:</P>
      <Ex name="made/unknown-field.fails" />
      <P>A name written twice, and a <C>without</C> that leaves no field, are compile errors too.</P>
      <H2>Secret fields</H2>
      <P>
        That a field is <C>secret</C> is part of the made type. So <C>User only password</C> doesn&apos;t fit where a
        plain <C>(password: String)</C> is expected, and a secret can&apos;t lose its mark on the way:
      </P>
      <Ex name="made/secret.fails" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>The other way is refused too: a value whose <C>password</C> is plain doesn&apos;t fit <C>User only password</C>. A literal written there does, as <C>l</C> in the first example.</li>
        <li><C>x with changes</C> can&apos;t put a secret field of the changes in a field of <C>x</C> that isn&apos;t secret.</li>
        <li>
          A field of any type can be <C>secret</C>, a number, a list or a function too:{" "}
          <Link href="/docs/agents/secrets/secret-of-any-type/">Secret of Any Type</Link>.
        </li>
        <li>Messages show the mark, as <C>(secret password: String)</C>. You can&apos;t write it in a type yourself.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={`${TESTS}/a-secret-field-fits-no-plain-one.kav`} label="secret to plain, tested" />
        <SrcRef file={`${TESTS}/a-plain-field-fits-no-secret-one.kav`} label="plain to secret, tested" />
        <SrcRef file={`${TESTS}/changes-put-no-secret-in-a-plain-field.kav`} label="with, tested" />
        <SrcRef file="docs/decisions/0292-a-secret-field-is-part-of-the-type.md" label="decision 0292" />
      </div>
      <H2>Defaults, optional fields, and where to write it</H2>
      <P>
        The record&apos;s methods, invariants and interfaces don&apos;t come along. But a kept field with a
        default value may still be left out of a literal, and so may a field written <C>nick?: String</C>:
      </P>
      <Ex name="made/defaults" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>Where a <C>,</C> could end the type, as in a parameter list, a form that names two or more fields goes in brackets: <C>(User without age, password)</C>.</li>
        <li>An optional of such a type goes in brackets too: <C>(User without password)?</C>.</li>
        <li>On a generic record, give its type arguments: <C>Pair&lt;Int, String&gt; without right</C> is <C>(left: Int)</C>.</li>
        <li>On a type parameter, <C>T without name</C> is a compile error: its fields aren&apos;t known.</li>
        <li><C>u.without(…)</C> on a <Link href="/docs/types/frozen-values/">frozen</Link> value gives a value that isn&apos;t frozen, as <C>with</C> does.</li>
      </ul>
      <H2>In JSON</H2>
      <P>
        JSON writes and reads the made type as the anonymous record it is. A field the type doesn&apos;t have is
        skipped, as always, so decoding into <C>User without password</C> can&apos;t let a password in. To hear of
        one, ask for <C>JsonUnknown.Refuse</C>:
      </P>
      <Ex name="made/json" />
      <P>
        The record&apos;s <Link href="/docs/standard-library/json/json-names/">JSON names</Link> come along. They are
        part of the type, so <C>User only user_id</C> here isn&apos;t the same type as <C>(user_id: Int)</C> written
        out, which has no other names. A literal fits both:
      </P>
      <Ex name="made/json-names" />
      <SrcRef file={`${TESTS}/types-made-from-a-record-keep-its-json-names.kav`} label="JSON names, tested" />
      <P>Its JSON schema, from <C>json.schema</C>, lists only the kept fields.</P>
      <H2>Coming from TypeScript</H2>
      <P>
        <C>Omit</C>, <C>Pick</C>, <C>Partial</C>, <C>Exclude</C> and <C>Extract</C> are not Kavach types. Write one,
        and the help line shows the Kavach form, here <C>write `User without password`</C>:
      </P>
      <Ex name="made/typescript.fails" />
      <H2>Members of a union</H2>
      <P>
        On a union, <C>without</C> and <C>only</C> take members: <C>Item without Bool</C> is a{" "}
        <C>String | Int</C>. On a union declared with variants, they take variants, and a value is still of the
        union. After <C>if e is DbError.NotFound</C>, the <C>else</C> holds <C>DbError without NotFound</C>, and the{" "}
        <C>if</C> branch holds <C>DbError only NotFound</C>:
      </P>
      <Ex name="made/union" />
      <H2>Every field optional: partial</H2>
      <P>
        <C>partial User</C> is <C>User</C> with every field one that may be left out, for changes sent to update a
        record. Reading a field gives an optional. <C>x with changes</C> copies <C>x</C> with each field the changes
        gave a value or cleared, and a field left out keeps its value:
      </P>
      <Ex name="made/partial" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>A field is left out, given a value, or cleared with <C>none</C>, as in JSON Merge Patch. Only a field that is optional in the record can be cleared.</li>
        <li>Printing leaves out the fields left out, and <C>changes.has(nick)</C> says whether a field was given or cleared.</li>
        <li><C>()</C> leaves every field out. Start from it when fields are given one by one:</li>
      </ul>
      <Ex name="made/partial-empty" />
      <SrcRef file={`${TESTS}/an-empty-partial-is-written-as-empty-parens.kav`} label="(), tested" />
      <P>
        A made value prints and is written to JSON with its fields in the order the record declares them, as the
        table above shows.
      </P>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={SPEC} label="spec 2.24 · types made from other types" />
        <SrcRef file={SPEC} line={105} label="spec 2.24 · narrowing" />
        <SrcRef file={SPEC} line={109} label="spec 2.24 · partial" />
        <SrcRef file="docs/decisions/0185-types-made-from-other-types.md" label="decision 0185" />
        <SrcRef file="compiler/checker/src/made_types.rs" line={138} symbol="fn made_type" label="the type forms" />
        <SrcRef file="compiler/checker/src/made_values.rs" line={17} symbol="fn made_value" label="without and only on a value" />
        <SrcRef file={`${TESTS}/types-made-from-types.md`} label="the tests" />
      </div>
      <WhatIsTested number="2.24" />
    </>
  ),
};
