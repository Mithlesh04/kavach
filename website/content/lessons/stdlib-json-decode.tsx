import Link from "next/link";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import type { LessonDoc } from "@/lib/chapter";
import { Ex, Files, H2, P } from "./parts";
import { Table } from "./spec-table";

// ---------- JSON › Decoding into a type ----------
//
// Spec 2.12: json.decode<T> reads JSON straight into a type, and
// json.decode_texts<T> reads a record from one text per field, as a CSV
// row gives them.

const JSON_SPEC = "02-types/12-json.md";

export const jsonDecodingDoc: LessonDoc = {
  lead: "json.decode<T> reads JSON text straight into your type T, and says exactly where it doesn't fit.",
  simple: <>Decoding is like a clerk checking a filled-in form against the right template. If a box holds the wrong kind of answer, the clerk tells you exactly which box, and what was expected.</>,
  minutes: 3,
  body: (
    <>
      <Ex name="json/decode-fields" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>A missing field takes its default (<C>city</C>) or <C>none</C> if it is optional (<C>nickname</C>).</li>
        <li>
          A field set to <C>null</C> is not missing: only an optional field takes it, as <C>none</C>. In any other
          field it is a problem, even one with a default. Only{" "}
          <Link href="/docs/agents/ask/typed-answers/"><C>ask&lt;T&gt;</C></Link> reads <C>null</C> as missing, as
          models write it for the fields they leave out.{" "}
          <SrcRef file="tests/conformance/02-types/json-decode-refuses-null-in-a-field-with-a-default.kav" label="tested" />
        </li>
        <li>A field your type doesn&apos;t have is skipped, so a service can add fields without breaking your program. You can <Link href="#fields-your-type-doesn-t-have">choose otherwise</Link>.</li>
        <li>A field may have another name in JSON, such as <C>userId</C> or <C>type</C>: see <Link href="/docs/standard-library/json/json-names/">JSON names</Link>.</li>
        <li>Decoding is strict about values: an integer field takes only a number written without a fraction or exponent that fits its type.</li>
        <li>A <C>BigInt</C> field takes a whole number of any size, a <C>Decimal</C> field any number exactly, and a <C>Float</C> field any number, as the nearest <C>Float</C>.</li>
      </ul>
      <P>A number that doesn&apos;t fit its field is refused like any other value that doesn&apos;t fit, never rounded:</P>
      <Ex name="json/too-big" />
      <P>
        Decoding goes on after a problem, so <C>JsonError.Invalid</C> lists every place the text doesn&apos;t fit, in
        order: where it is (<C>path</C>), and what the type wanted there (<C>expected</C>). A service can answer
        with all of them at once:
      </P>
      <Ex name="json/sub-mismatch" />
      <H2>Generic types</H2>
      <P>
        A generic record or union decodes with its type arguments put in for its parameters:{" "}
        <C>Box&lt;Yes&gt;</C> reads its <C>value</C> as a <C>Yes</C>, and <C>Box&lt;Int&gt;</C> as an <C>Int</C>:
      </P>
      <Ex name="json/decode-generic-type" />
      <SrcRef file="tests/conformance/02-types/json-decode-fills-in-a-generic-type.kav" label="tested" />
      <H2>Fields read from text</H2>
      <P>
        A CSV row, a form or a query string gives each field as text. <C>json.decode_texts&lt;T&gt;(names, texts)</C>{" "}
        makes a record straight from them, with no <C>Json</C> in between: each text is read as its field&apos;s type
        reads text. <C>json.encode_texts(value)</C> goes back, each field as <C>print</C> writes it:
      </P>
      <Ex name="json/decode-texts" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>A field not named takes its default, as <C>ok</C> does here, and the invariants are checked. A name that is no field of the type is refused.</li>
        <li>A number is read strictly, so <C>0,5</C> is a problem at the field&apos;s path, as in <C>decode</C>.</li>
        <li>An empty text is <C>none</C> for an optional field. A float takes <C>NaN</C>, <C>inf</C> and <C>-inf</C>, and a <C>Float32</C> keeps its own digits.</li>
        <li><C>std.table</C> reads and writes every CSV row this way.</li>
      </ul>
      <H2>Fields read from Json values</H2>
      <P>
        A database row gives each column as a value, not as text. <C>json.decode_fields&lt;T&gt;(names, values)</C>{" "}
        makes a record from them, with no object to build first: field <C>names[i]</C> is read from{" "}
        <C>values[i]</C>, as <C>json.decode_value&lt;T&gt;</C> reads an object with those fields:
      </P>
      <Ex name="json/decode-from-values" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>Defaults, problems, invariants and <C>unknown:</C> work as in <C>decode_value</C>: <C>note</C> takes its default here.</li>
        <li>A name given twice is a problem at that name, and nothing more is read, as a key given twice in JSON text is an error.</li>
        <li><C>names</C> and <C>values</C> must be lists of the same length. Two lengths are a bug in the program, so they panic.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="stdlib/json/json.kav" line={213} symbol="fn decode_fields" label="json.decode_fields, in std.json" />
        <SrcRef file="tests/conformance/02-types/json-decode-fields-reads-each-value-as-decode-value-does.kav" label="tested" />
        <SrcRef file="tests/conformance/02-types/json-decode-fields-refuses-a-name-given-twice.kav" label="a name twice, tested" />
        <SrcRef file="tests/conformance/02-types/json-decode-fields-of-lists-of-different-lengths-panics.kav" label="two lengths, tested" />
      </div>
      <H2>Invariants are checked too</H2>
      <P>
        A decoded value is checked against its type&apos;s <C>invariant</C>s, as any value is when it is made. Text
        from outside that breaks one is not a mistake in the program, so it is a problem in the list, not a panic:
      </P>
      <Ex name="json/decode-invariant" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>The problem&apos;s <C>path</C> is the record&apos;s: <C>[1]</C> is the second item.</li>
        <li>The invariants are checked once every value has the right shape. Until then, the problems are those of shape.</li>
      </ul>
      <H2>Types only their module may make</H2>
      <P>
        A record with a private or <C>pub(read)</C> field is{" "}
        <Link href="/docs/tools/modules/pub/">made only in its own module</Link>, so that module keeps control of what
        the field holds. Decoding makes a value, so it follows the same rule: outside the type&apos;s module,{" "}
        <C>json.decode</C>, <C>decode_value</C> and <C>decode_texts</C> of such a type are refused when compiling,
        wherever the type sits inside <C>T</C>. Otherwise text from outside could set <C>balance</C> to anything:
      </P>
      <Files name="json/decode-private.fails" first={["src/main.kav", "src/bank.kav"]} outcome="refused" />
      <P>The type&apos;s own module may decode it, check it, and hand the value out:</P>
      <Files name="json/decode-own-module" first={["src/bank.kav", "src/main.kav"]} />
      <P>
        The same holds for the other ways text becomes a record:{" "}
        <Link href="/docs/standard-library/command-line-programs/">cli.parse&lt;T&gt;</Link> and{" "}
        <Link href="/docs/agents/ask/">ask&lt;T&gt;</Link>.
      </P>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/10-modules-and-packages/01-modules.md" label="spec 10.1 · private fields" />
        <SrcRef file="tests/conformance/10-modules/decoding-makes-no-private-records/src/main.kav" label="refused, tested" />
        <SrcRef file="tests/conformance/10-modules/decoding-sets-no-pub-read-fields/src/main.kav" label="pub(read), tested" />
        <SrcRef file="tests/conformance/10-modules/decoding-in-the-types-own-module/src/main.kav" label="own module, tested" />
        <SrcRef file="tests/conformance/10-modules/parsing-makes-no-private-records/src/main.kav" label="cli.parse, tested" />
      </div>
      <H2>Fields your type doesn&apos;t have</H2>
      <P>
        Another program&apos;s JSON may gain fields over time, so a field the type doesn&apos;t have is skipped,
        wherever it is, and its value never reaches your program. To catch a misspelled or smuggled field instead,
        write <C>unknown: JsonUnknown.Refuse</C>, and each one is a problem at its path:
      </P>
      <Ex name="json/decode-unknown" />
      <Table
        header={["`unknown:`", "What happens to a field the type doesn't have"]}
        rows={[
          ["`JsonUnknown.CheckNames`, the default", "It is skipped. But a field's own name in the data, where its JSON name should be, is a problem"],
          ["`JsonUnknown.Ignore`", "It is skipped, whatever it is"],
          ["`JsonUnknown.Refuse`", "It is a problem at its path, expecting \"no field of this name\""],
        ]}
      />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>CheckNames</C> matters only for fields with a <Link href="/docs/standard-library/json/json-names/#data-with-the-old-name">JSON name</Link>: it catches data that still uses the old one.</li>
        <li><C>decode</C>, <C>decode_value</C>, <C>decode_fields</C> and <C>items</C> take <C>unknown:</C>. Readers that don&apos;t, such as <C>http.get_json</C>, <C>read_json</C> and <C>ask&lt;T&gt;</C>, use the default.</li>
        <li>A missing field that is required is a problem, whichever you choose. So a misspelled name is still caught there.</li>
        <li>A type&apos;s schema says <C>&quot;additionalProperties&quot;: false</C> all the same: it tells a sender what to write.</li>
      </ul>
      <H2>Dates and times</H2>
      <P>
        <C>std.time</C>&apos;s <C>Date</C>, <C>Time</C> and <C>DateTime</C> are ISO 8601 text in JSON, as their{" "}
        <C>iso()</C> writes them. A <C>DateTime</C> gets a <C>Z</C>: JSON holds it in UTC, so other programs read the
        right moment. An offset in the text is turned to UTC when it is read:
      </P>
      <Ex name="json/dates" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>Decoding reads the text as <Link href="/docs/standard-library/time/#times-as-text">time.parse_date</Link> and <C>time.parse_time</C> do, so digits of a second past milliseconds are dropped.</li>
        <li>A <C>DateTime</C> may end in <C>Z</C>, in an offset, or in neither. Anything else, such as PostgreSQL&apos;s <C>infinity</C>, is a problem that says what was expected.</li>
        <li>In a schema, a <C>DateTime</C> has <C>&quot;format&quot;: &quot;date-time&quot;</C>, and a <C>Time</C> a <C>&quot;pattern&quot;</C>, since JSON Schema&apos;s <C>time</C> format needs an offset.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="tests/conformance/02-types/json-dates-are-iso-text.kav" label="dates, tested" />
        <SrcRef file={`docs/spec/${JSON_SPEC}`} label="spec 2.12 · decoding" />
        <SrcRef file="tests/conformance/02-types/json-fields-the-type-lacks-are-skipped.kav" label="unknown fields, tested" />
        <SrcRef file="tests/conformance/02-types/json-decode-refuses-unknown-fields.kav" label="Refuse, tested" />
        <SrcRef file="docs/decisions/0306-unknown-fields-are-the-developers-choice.md" label="decision 0306" />
        <SrcRef file="tests/conformance/02-types/json-decode-lists-every-problem.kav" label="every problem, tested" />
        <SrcRef file="tests/conformance/02-types/json-decode-checks-invariants.kav" label="invariants, tested" />
        <SrcRef file="docs/decisions/0086-decoding-reports-every-problem.md" label="decision 0086" />
      </div>
    </>
  ),
};
