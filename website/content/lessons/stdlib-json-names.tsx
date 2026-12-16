import Link from "next/link";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import type { LessonDoc } from "@/lib/chapter";
import { Ex, H2, P } from "./parts";
import { Table } from "./spec-table";

// ---------- JSON › JSON names ----------
//
// Spec 2.12 "JSON names" and "Several names for one field" (decisions 0290
// and 0306): `kind: String as "type"` names one field in JSON, `json camel`
// every field of a record.

const SPEC = "docs/spec/02-types/12-json.md";
const TESTS = "tests/conformance/02-types";

export const jsonNamesDoc: LessonDoc = {
  lead: "kind: String as \"type\" gives a field another name in JSON, and json camel before a record's { writes user_id as userId. In code the field keeps its own name.",
  simple: <>It is like a person with a nickname at one club. At home she is always Anna; on the club&apos;s lists she is &quot;A-1&quot;. You write down once which name the club uses, and every list comes out right.</>,
  minutes: 5,
  before: ["standard-library/json/decoding-into-a-type", "types/records"],
  body: (
    <>
      <P>
        Web data uses names a Kavach field can&apos;t have: <C>userId</C> (fields use <C>snake_case</C>),{" "}
        <C>type</C> (a keyword), <C>content-type</C>. So the type says what each one is called in JSON:
      </P>
      <Ex name="json/names" />
      <Table
        header={["You write", "What it means", "Field", "In JSON"]}
        rows={[
          ["`as \"type\"`, after a field's type", "This field has that name in JSON", "`kind: String as \"type\"`", "`type`"],
          ["`as \"userId\" | \"user_id\"`", "Reading takes any of the names, writing uses the first", "`user_id: Int as \"userId\" | \"user_id\"`", "`userId`"],
          ["`json camel`, before a record's `{`", "Every field of the record is in camelCase", "`event_id: String`", "`eventId`"],
        ]}
      />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>The other name is used both when reading and when writing. Nothing is renamed unless the type says so.</li>
        <li><C>as</C> goes before the default: <C>kind: String as &quot;type&quot; = &quot;unknown&quot;</C>.</li>
        <li>A field&apos;s own <C>as</C> wins over <C>json camel</C>.</li>
        <li>A name is text in quotes, not empty, and fixed when the program is compiled.</li>
        <li><C>json</C> and <C>camel</C> are keywords only there. Elsewhere they are ordinary names.</li>
      </ul>
      <P>A field written in camelCase is still refused, and the message says how to keep that name in JSON:</P>
      <Ex name="json/names-style.fails" />
      <H2>The camelCase rule</H2>
      <P>
        Each <C>_</C> between two parts of a name goes, and the first character after it becomes a capital.
        Everything else stays as it is:
      </P>
      <Ex name="json/names-camel" />
      <Table
        header={["Field", "In JSON", "Why"]}
        rows={[
          ["`id`", "`id`", "There is no `_` to take out"],
          ["`user_id`", "`userId`", "The `_` goes, and `i` becomes `I`"],
          ["`created_at_ms`", "`createdAtMs`", "Each `_` does the same"],
          ["`user_url`", "`userUrl`", "An acronym is a word like any other. For `userURL`, write `as \"userURL\"`"],
          ["`line_2`", "`line2`", "A digit has no capital"],
          ["`x_1_y`", "`x1Y`", "The `_` before `1` goes, and `y` becomes `Y`"],
          ["`a__b`", "`aB`", "Several `_` in a row count as one"],
          ["`_id`, `type_`", "`_id`, `type_`", "A `_` at the start or the end stays"],
        ]}
      />
      <H2>Several names for one field</H2>
      <P>
        Data may change its names over time, or come from two programs that write them differently. Give the field
        every name it may have. Reading takes any of them, and writing uses the first:
      </P>
      <Ex name="json/names-several" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>Data with two of the names at once is a problem, even when the values are equal, as nothing says which to keep.</li>
        <li>The field&apos;s own name is read only when it is in the list, as <C>user_id</C> is here.</li>
        <li>Under <C>json camel</C>, <C>as</C> replaces the camelCase name. Write that one too if it should stay.</li>
      </ul>
      <H2>Data with the old name</H2>
      <P>
        A field your type doesn&apos;t have is{" "}
        <Link href="/docs/standard-library/json/decoding-into-a-type/#fields-your-type-doesn-t-have">skipped</Link>.
        But when the data has a field&apos;s own name where its JSON name should be, a value would be lost without a
        word. So that is a problem, and the message says what to write:
      </P>
      <Ex name="json/names-own" />
      <P>
        <C>unknown: JsonUnknown.Ignore</C> skips it. When the data has the JSON name too, as in the last line, there is
        nothing to lose, and the other is skipped.
      </P>
      <H2>Messages</H2>
      <P>
        A problem uses the name in the data, the one you would look for there, and then says the field. When the data
        has a name that is nearly the field&apos;s, the message shows how to give it:
      </P>
      <Ex name="json/names-problems" />
      <H2>Records inside, and unions</H2>
      <P>
        <C>json camel</C> is for the record it is on. A record inside it has its own names. A union variant&apos;s
        field takes <C>as</C> too, and the variant keeps its own name:
      </P>
      <Ex name="json/names-inside" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>json camel</C> goes on a record only, not on a union.</li>
        <li>An <Link href="/docs/types/anonymous-records/">anonymous record</Link> has no other names. Declare a type to give them.</li>
        <li>
          <Link href="/docs/types/types-made-from-other-types/">A type made from a record</Link>, such as{" "}
          <C>User without password</C>, keeps its JSON names.
        </li>
        <li>A <C>secret</C> field is still written <C>&quot;&lt;secret&gt;&quot;</C>, under its JSON name.</li>
      </ul>
      <P>Two fields of one record or variant can&apos;t have the same name in JSON:</P>
      <Ex name="json/names-same.fails" />
      <H2>Where JSON names are used</H2>
      <Table
        wrapFirst
        header={["Place", "The name it uses"]}
        rows={[
          ["`json.decode`, `json.decode_value`, `json.items`", "Any of the JSON names"],
          ["`json.stringify`, `json.of`, `json.schema`, `json.describe`", "The first JSON name"],
          ["`json.decode_fields` (a database row) and `json.decode_texts` (a form, a CSV row)", "Any of the JSON names, in `names`"],
          ["`http.get_json`, `read_json` and JSON responses", "Any for reading, the first for writing"],
          ["`ask<T>`", "The first in the schema the model gets; any in its answer"],
          ["Values that cross to another language as JSON, and a plugin's values", "Any for reading, the first for writing"],
          ["`std.table`", "The first heads the column in a CSV and in `columns()`; a CSV that is read may use any; `t[\"name\"]` takes the field's own name"],
          ["`print`, the audit log, log fields, `members()`, `cli.parse`", "The field's own name"],
          ["An agent's journal and `spawn process`", "The field's own name, so giving a type JSON names doesn't break a run that waits to go on"],
          ["gRPC", "None: Protocol Buffers sends a field's number"],
        ]}
      />
      <P>
        In the schema, a field with several names is listed under the first, with all of them in{" "}
        <C>&quot;x-names&quot;</C>, a note for a program that reads the schema. <C>ask&lt;T&gt;</C> leaves that note
        out.
      </P>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={SPEC} label="spec 2.12 · JSON names" />
        <SrcRef file="docs/decisions/0290-json-names-of-fields.md" label="decision 0290" />
        <SrcRef file="docs/decisions/0306-unknown-fields-are-the-developers-choice.md" label="decision 0306" />
        <SrcRef file="compiler/parser/src/json_names.rs" label="how the names are read" />
        <SrcRef file={`${TESTS}/as-names-a-field-in-json.kav`} label="as, tested" />
        <SrcRef file={`${TESTS}/json-camel-names-every-field-in-camel-case.kav`} label="json camel, tested" />
        <SrcRef file={`${TESTS}/json-camel-is-for-the-record-it-is-on.kav`} label="records inside, tested" />
        <SrcRef file={`${TESTS}/a-field-takes-several-json-names.kav`} label="several names, tested" />
        <SrcRef file={`${TESTS}/two-json-names-of-a-field-at-once-are-a-problem.kav`} label="two at once, tested" />
        <SrcRef file={`${TESTS}/a-fields-own-name-in-the-data-is-a-problem.kav`} label="own name, tested" />
        <SrcRef file={`${TESTS}/json-problems-name-the-data-then-the-field.kav`} label="messages, tested" />
        <SrcRef file={`${TESTS}/a-variants-field-takes-a-json-name.kav`} label="variants, tested" />
        <SrcRef file={`${TESTS}/two-fields-with-one-json-name-are-an-error.kav`} label="one name twice, tested" />
        <SrcRef file={`${TESTS}/a-schema-has-the-json-names.kav`} label="schema, tested" />
        <SrcRef file="tests/conformance/14-standard-library/http-json-calls-use-json-names.kav" label="HTTP, tested" />
        <SrcRef file="tests/conformance/14-standard-library/grpc-messages-ignore-json-names.kav" label="gRPC, tested" />
        <SrcRef file="tests/conformance/09-concurrency/spawn-process-passes-records-with-json-names.kav" label="spawn process, tested" />
      </div>
    </>
  ),
};
