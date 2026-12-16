import Link from "next/link";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import type { LessonDoc } from "@/lib/chapter";
import { Ex, Files, H2, Note, P } from "./parts";

// ---------- Unions › Inline unions ----------
//
// Spec 2.6 "Inline unions": a value that is one of a few types, written
// `String | Int` wherever a type goes, with no declaration. Spec 2.15
// adds `x is T`, which checks one member and narrows to it.

const TESTS = "tests/conformance/02-types";

export const inlineUnionsDoc: LessonDoc = {
  lead: "String | Int is a value that is a String or an Int. Write it wherever a type goes; no declaration is needed.",
  simple: <>Some boxes on a form take a word or a number: a cell in a spreadsheet, a setting in a file. <C>String | Int</C> is such a box. Whatever goes in keeps its own type, so you can always ask which one it is.</>,
  minutes: 5,
  before: ["types/unions", "basics/match"],
  body: (
    <>
      <Ex name="types/inline-union" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>A value of a member type fits as it is, with no wrapping: <C>&quot;2&quot;</C> and <C>2</C> go in the same list.</li>
        <li>Any type can be a member: text, every number type, <C>Bool</C>, lists, dicts, records, unions, <C>Json</C>, even functions. The order doesn&apos;t matter, so <C>String | Int</C> and <C>Int | String</C> are one type.</li>
        <li><C>match</C> takes it apart by type: <C>s: String =&gt;</C> names the value as a <C>String</C>.</li>
        <li><C>print</C>, text with <C>{"{…}"}</C> and <C>==</C> work as on the member it holds. Two values are equal when they hold the same member type and equal values.</li>
        <li><C>type Item = String | Int</C> gives it a name, once it is used in several places.</li>
      </ul>
      <Note>
        A <Link href="/docs/types/unions/declaring/">declared union</Link> names its cases, as <C>Shape.Circle</C>.
        An inline union needs no names: its cases are types that already exist. TypeScript writes the same thing as{" "}
        <C>string | number</C>. A value that may be of any type at all is an{" "}
        <Link href="/docs/types/unknown/">Unknown</Link>.
      </Note>
      <H2>Maybe nothing</H2>
      <P>
        <C>none</C> as a member makes the whole value <Link href="/docs/types/optionals/">optional</Link>:{" "}
        <C>String | Int | none</C> is <C>(String | Int)?</C>, written either way, and a <C>match</C> lists{" "}
        <C>none</C> as well:
      </P>
      <Ex name="types/inline-union-none" />
      <H2>Checking one member: is</H2>
      <P>
        <C>x is String</C> gives a <C>Bool</C>. Inside <C>if x is String {"{ … }"}</C>, and in the rest of a
        condition after <C>and</C>, <C>x</C> is a <C>String</C>, so its methods work. In the <C>else</C>, it is the
        members left, here an <C>Int</C>:
      </P>
      <Ex name="types/inline-union-is" />
      <P>
        <C>is</C> works on <Link href="/docs/types/interface-values/">interface values</Link> and on a declared
        union&apos;s variants too.
      </P>
      <P>
        A check the compiler can already answer is a warning, as it is always true. The warning names the value
        checked:
      </P>
      <Ex name="types/is-known.warns" />
      <P>
        On an optional, <C>is</C> is refused: <C>name is String</C> could mean &quot;holds a value&quot; or &quot;holds
        text&quot;. Compare with <C>none</C>, or use <C>if let</C> (see{" "}
        <Link href="/docs/types/optionals/">Optionals</Link>):
      </P>
      <Ex name="types/is-optional.fails" />
      <H2>Several members at once</H2>
      <P>
        A <C>match</C> arm or an <C>is</C> may take more than one member, joined by <C>|</C>. The name is then the
        smaller union, and the <C>else</C> has the members left:
      </P>
      <Ex name="types/inline-union-several" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={`${TESTS}/an-arm-takes-several-members.kav`} label="an arm, tested" />
        <SrcRef file={`${TESTS}/is-takes-several-members.kav`} label="is, tested" />
      </div>
      <H2>As a key</H2>
      <P>
        An inline union may be a dict&apos;s key or a set&apos;s item, as any value may. Keys compare as{" "}
        <C>==</C> does, so the same number as two members is two keys:
      </P>
      <Ex name="types/inline-union-key" />
      <SrcRef file={`${TESTS}/an-inline-union-can-be-a-key.kav`} label="keys, tested" />
      <H2>JSON</H2>
      <P>
        JSON writes the value as it is, <C>none</C> as <C>null</C>. <C>json.decode</C> reads each value as the
        first member, in the order written, that it fits:
      </P>
      <Ex name="types/inline-union-json" />
      <P>
        For records, the first member that has every field of the object wins. When none has them all, it is the first
        that fits with the other fields skipped:
      </P>
      <Ex name="types/inline-union-json-fields" />
      <SrcRef file={`${TESTS}/json-an-inline-union-prefers-the-member-with-every-field.kav`} label="every field first, tested" />
      <P>
        Two members that look the same in JSON, as <C>Int | Int32</C>, can&apos;t be told apart when reading, so{" "}
        <C>json.decode</C> refuses them when compiling. A <C>Json</C> member takes whatever the others don&apos;t.
      </P>
      <H2>What is refused</H2>
      <P>A <C>match</C> must cover every member:</P>
      <Ex name="types/inline-union-cover.fails" />
      <P>
        An inline union has no methods of its own. The error&apos;s help line shows how to check the member first,
        with <C>is</C> or <C>match</C>:
      </P>
      <Files name="types/inline-union-method" first={["src/main.kav"]} />
      <P>
        Each value&apos;s member is fixed where it is made, so a <C>match</C> never has to guess. A value that could
        be either member needs its type first:
      </P>
      <Ex name="types/inline-union-unknown.fails" />
      <P>
        A list of a member type is not a list of the union: a <C>[String]</C> may later get only text, while a{" "}
        <C>[String | Int]</C> may get numbers too. A list written out where the union is expected fits, item by item:
      </P>
      <Ex name="types/inline-union-list.fails" />
      <P>
        Branches that give different types are an error. If either type is meant, the help line says to write the
        union where the value goes, as <C>const shown: String | Int = if …</C>:
      </P>
      <Files name="types/inline-union-branches" first={["src/main.kav"]} />
      <P>
        A type parameter can&apos;t be a member, as each value&apos;s member must be known when compiling. Nor can a
        union hold itself through its own name. Each error&apos;s help line says to declare a union with variants
        instead, such as <C>type Tree = Leaf(value: Int) | Node(items: [Tree])</C>:
      </P>
      <Ex name="types/inline-union-type-param.fails" />
      <Ex name="types/inline-union-self.fails" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={`${TESTS}/a-type-parameter-cant-be-a-member.kav`} label="type parameter, tested" />
        <SrcRef file={`${TESTS}/an-inline-union-cant-hold-itself.kav`} label="holds itself, tested" />
      </div>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/02-types/06-unions.md" label="spec 2.6 · inline unions" />
        <SrcRef file="docs/spec/02-types/15-interface-values.md" label="spec 2.15 · is" />
        <SrcRef file="docs/decisions/0149-is-checks-a-type.md" label="decision 0149" />
        <SrcRef file={`${TESTS}/an-inline-union-holds-any-of-its-members.kav`} label="any member, tested" />
        <SrcRef file={`${TESTS}/none-in-an-inline-union-makes-it-optional.kav`} label="none, tested" />
        <SrcRef file={`${TESTS}/is-narrows-an-inline-union.kav`} label="is, tested" />
        <SrcRef file={`${TESTS}/an-is-check-known-while-compiling-warns.kav`} label="always true, tested" />
        <SrcRef file={`${TESTS}/is-on-an-optional-names-the-value.kav`} label="is on an optional, tested" />
        <SrcRef file={`${TESTS}/a-method-on-an-inline-union-helps-to-check-first.kav`} label="method help, tested" />
        <SrcRef file={`${TESTS}/branches-of-different-types-help-to-write-the-union.kav`} label="branches help, tested" />
        <SrcRef file={`${TESTS}/inline-unions-write-and-read-json.kav`} label="JSON, tested" />
        <SrcRef file={`${TESTS}/a-match-on-an-inline-union-covers-every-member.kav`} label="covers every member, tested" />
        <SrcRef file={`${TESTS}/an-inline-union-member-must-be-known.kav`} label="member known, tested" />
        <SrcRef file={`${TESTS}/a-type-name-for-an-inline-union.kav`} label="a name, tested" />
      </div>
    </>
  ),
};
