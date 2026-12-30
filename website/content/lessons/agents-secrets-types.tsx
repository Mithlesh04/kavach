import Link from "next/link";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import type { LessonDoc } from "@/lib/chapter";
import { loadSample } from "@/lib/samples";
import { Ex, H2, Note, P } from "./parts";
import { Table } from "./spec-table";

/** What each secret field of agents/secret-any-type holds, in the order it declares them. */
const HOLDS: [kind: string, meaning: string][] = [
  ["A number", "a PIN, a salary, a balance"],
  ["A `Bool`", "a yes or no nobody else should see"],
  ["A list", "every item is secret, and so is how many there are"],
  ["A dict", "every key and every value is secret"],
  ["A type of your own", "every field of it is secret, marked or not"],
  ["`Json`", "everything inside it is secret"],
  ["An optional", "even whether there is a value is secret"],
  ["A tuple", "each part is secret"],
  ["`Bytes`", "the data, and its length"],
  ["A function", "the function is hidden; what it returns is not"],
];

/** One row per secret field of the sample: its line, how the program reads it, and what that printed. */
function secretTypes() {
  const sample = loadSample("agents/secret-any-type");
  const fields = [...sample.code.matchAll(/^ {4}(secret \w+: .+)$/gm)].map((m) => m[1]);
  const reads = [...sample.code.matchAll(/^ {4}print\((.+)\)$/gm)].map((m) => m[1]).slice(1);
  const printed = (sample.output ?? "").split("\n").slice(1);
  if (![fields, reads, printed].every((l) => l.length === HOLDS.length))
    throw new Error("agents/secret-any-type: one field, one print and one line of output for each row");
  return HOLDS.map(([kind, meaning], i) => [kind, meaning, `\`${fields[i]}\``, `\`${reads[i]}\``, `\`${printed[i]}\``]);
}

export const secretTypesDoc: LessonDoc = {
  lead: "A value of any type can be secret: a number, a list, a dict, a record of your own, even a function. The whole value is secret, and so is each part of it.",
  simple: <>You can seal anything in the envelope, not only a letter: a number, a whole list or a box with other things in it. What you take out of a sealed box is still private.</>,
  minutes: 4,
  before: ["agents/secrets/secret-fields"],
  body: (
    <>
      <P>
        This account has a secret field of each kind. Printed whole, it shows <C>&lt;secret&gt;</C> for every one.
        The lines after it read one thing from each field, on purpose:
      </P>
      <Ex name="agents/secret-any-type" />
      <P>Field by field, with what the program above prints:</P>
      <Table header={["What is secret", "In plain words", "The field", "Read on purpose", "Gives"]} rows={secretTypes()} />
      <P>
        The same types can be <Link href="/docs/agents/secrets/secret-parameters/">secret parameters</Link>:{" "}
        <C>{"fn total(secret prices: [Int])"}</C>.
      </P>
      <H2>A part is secret too</H2>
      <P>
        One item of a secret list is a secret, and so is anything worked out from one. So both
        prints are refused, <C>a.codes[0]</C> and <C>next</C>:
      </P>
      <Ex name="agents/secret-any-part.fails" />
      <H2>What you can do with one</H2>
      <P>A secret is there to be used. You can compare it, return it and, where you mean to, show it:</P>
      <Ex name="agents/secret-any-compare" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>if a.pin == 1234</C> is allowed: a condition makes nothing secret, so what the branch prints is ordinary text.</li>
        <li><C>reveal(code)</C> shows a secret on purpose, and <C>kavach audit</C> lists each one: see <Link href="/docs/agents/secrets/reveal/">reveal</Link>.</li>
        <li><C>-&gt; secret String</C> says that the function returns a secret: see <Link href="/docs/agents/secrets/secret-results/">Secret Results</Link>.</li>
      </ul>
      <H2>A secret function hides itself, not its answer</H2>
      <P>
        A secret function prints as <C>&lt;secret&gt;</C>, and you can call it like any other. What it returns is
        ordinary data:
      </P>
      <Ex name="agents/secret-function" />
      <Note>
        The code was printed, with no error and no <C>reveal</C>. So don&apos;t rely on a <C>secret</C> function to
        protect what it returns. Keep the value itself in a <C>secret</C> field, or write a named function that
        returns <C>-&gt; secret T</C>. A function kept in a field can&apos;t do that: a lambda can&apos;t return a
        secret.
      </Note>
      <P>
        The one exception is a lambda written in the call of a list&apos;s <C>map</C>, <C>flat_map</C> or{" "}
        <C>parallel_map</C>: its last value may be a secret, and the whole list the call makes is a secret then.
        So even its length needs <C>reveal</C>:
      </P>
      <Ex name="agents/secret-map.fails" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/02-types/11-secret-fields.md" label="spec 2.11 · any type can be secret" />
        <SrcRef file="docs/spec/08-capabilities-and-agents/07-secrets.md" label="spec 8.7 · secrets" />
        <SrcRef file="tests/conformance/02-types/a-value-of-any-type-can-be-secret.kav" label="every type, tested" />
        <SrcRef file="tests/conformance/08-capabilities/lambdas-return-no-secrets.kav" label="lambdas, tested" />
      </div>
    </>
  ),
};
