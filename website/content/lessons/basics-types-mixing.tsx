import Link from "next/link";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import type { LessonDoc } from "@/lib/chapter";
import { specTables } from "@/lib/spec-tables";
import { Ex, H2, P } from "./parts";
import { Table } from "./spec-table";

// ---------- Data Types › Mixing numbers ----------
//
// Which number types go together, and why a variable never changes its
// type (spec 1.7, 1.8, 2.1; decisions 0268 and 0269). Both big tables are
// the spec's own.

const SPEC = "docs/spec/02-types/01-built-in-types.md";
const BASICS = "tests/conformance/01-basics";
const TESTS = "tests/conformance/02-types";

/** Spec 2.1's table whose first header cell is `first`. */
const pairs = (first: string) => {
  const t = specTables("02-types/01-built-in-types.md", "2.1").find((x) => x.header[0] === first);
  if (!t) throw new Error(`${SPEC}: no table starting with ${first}`);
  return t;
};

const list = "m-0 flex list-disc flex-col gap-1.5 pl-5";

export const mixingDoc: LessonDoc = {
  lead: "A whole number you write fits where a float goes, so 1 + 1.50 works. A variable never changes its type by itself: you convert it, or give it the right type from the start.",
  simple: <>A number you type has no label yet, so Kavach gives it the label its place needs. Once a number is in a variable, the label is stuck on. Kavach never swaps it without asking, because with money a swapped label can cost a cent.</>,
  minutes: 8,
  before: ["basics/data-types/converting-types"],
  body: (
    <>
      <Ex name="datatypes/whole-beside-float" />
      <P>
        The <C>1</C>, the <C>2</C> and the <C>3</C> are written in the code, so the compiler sees their value and
        can check that the float holds it exactly. A whole number a float can&apos;t hold exactly is refused:
      </P>
      <Ex name="datatypes/whole-not-exact.fails" />
      <ul className={list}>
        <li>Only the number itself counts, with its minus, its <C>_</C> and brackets around it. What arithmetic gives doesn&apos;t: <C>7 / 2</C> is the <C>Int</C> 3, so <C>x + 7 / 2</C> is an error for a <C>Float</C> <C>x</C>.</li>
        <li>A <C>Decimal</C> and a <C>BigInt</C> take a written whole number too: <C>price * 2</C>.</li>
        <li>A list with no type holds no mix: <C>[1, 2.5]</C> is an error, and <C>const sizes: [Float] = [1, 2.5]</C> is fine.</li>
        <li>In a call of your own function with <C>T: Floating</C>, and in a <C>match</C> pattern, a float is still written with a point.</li>
      </ul>
      <H2>Why a variable never converts by itself</H2>
      <P>
        Money is often kept as whole cents in an <C>Int</C>, because whole numbers are exact. Floats are not. Here
        110 cents go up by 10%, once as a <C>Float</C> and once as a <C>Decimal</C>:
      </P>
      <Ex name="datatypes/cents-tax" />
      <P>
        The first answer is off by a tiny bit, though 110 itself fits a <C>Float</C> exactly. The harm comes from the
        multiplication after it. So if <C>cents * 1.1</C> turned <C>cents</C> into a <C>Float</C> for you, a wrong
        amount would come out with nothing in the code to show it. Kavach refuses the line, and the message shows
        the type to write where <C>cents</C> is made:
      </P>
      <Ex name="datatypes/cents-by-float.fails" />
      <P>
        It matters more the further away the type is. Say <C>cents</C> is a field declared in another file. The line{" "}
        <C>bill.cents * 1.1</C> looks the same whatever its type is. With silent conversions, it would give the right
        amount for one type and a wrong one for another, and reading the line wouldn&apos;t tell you which. In Kavach
        you get an error instead of a silent guess:
      </P>
      <Table
        header={["Type of `cents`", "`cents * 1.1`"]}
        rows={[
          ["`Decimal`", "`121.0`, exact"],
          ["`Float`", "`121.00000000000001`: whoever wrote `Float` chose that"],
          ["`Int`", "An error, so you choose: `Decimal` for money, `Float` where a tiny error is fine"],
        ]}
      />
      <P>
        The same helps when someone changes a type later: each line where that value meets a variable of another type
        becomes an error, not a slightly different total.
      </P>
      <P>
        A <C>Decimal</C> and a <C>Float</C> never mix either. Don&apos;t write <C>Decimal(rate)</C> at the end: the
        float may have lost digits by then. Make <C>rate</C> a <C>Decimal</C> where it is first made:
      </P>
      <Ex name="types/const-keeps-type.fails" />
      <Ex name="types/const-typed" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/decisions/0268-written-numbers-and-typed-variables.md" label="decision 0268 · why" />
        <SrcRef file={`${TESTS}/whole-cents-never-turn-into-a-float-unseen.kav`} label="cents, tested" />
        <SrcRef file={`${TESTS}/cents-converted-to-a-float-are-inexact.kav`} label="both answers, tested" />
        <SrcRef file={`${TESTS}/decimal-and-float-do-not-mix.kav`} label="Decimal and Float, tested" />
      </div>
      <H2>A name keeps the type of its first number</H2>
      <P>
        With no type written, a <C>let</C> or a <C>const</C> has the type of the number it is given:{" "}
        <C>let total = 0</C> is an <C>Int</C>, and <C>let rate = 0.1</C> a <C>Float</C>. No later line changes that:
      </P>
      <Ex name="datatypes/total-keeps-int.fails" />
      <P>For a total of prices, write the type at the start:</P>
      <Ex name="datatypes/total-decimal" />
      <P>
        So a line you add never changes what an earlier line gives. If <C>price * rate</C> further down could make{" "}
        <C>rate</C> a <C>Decimal</C>, the first <C>print</C> here would change its answer:
      </P>
      <Ex name="datatypes/later-line" />
      <ul className={list}>
        <li>This holds for every name that gets a written number: a loop&apos;s variable, a name in a pattern, a lambda&apos;s parameter.</li>
        <li>An empty list has no number yet. The first one settles it: after <C>found.push(7)</C>, <C>found</C> is a <C>[Int]</C>.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/01-basics/07-literals.md" label="spec 1.7 · with no written type" />
        <SrcRef file={`${BASICS}/an-untyped-let-keeps-its-literals-type.kav`} label="let, tested" />
        <SrcRef file={`${BASICS}/an-untyped-const-keeps-its-literals-type.kav`} label="const, tested" />
        <SrcRef file={`${BASICS}/a-later-line-never-changes-an-earlier-result.kav`} label="later lines, tested" />
        <SrcRef file={`${BASICS}/a-name-bound-to-a-written-number-keeps-its-type.kav`} label="other names, tested" />
      </div>
      <H2>A written division</H2>
      <P>
        On its own, <C>7 / 2</C> is 3, with <Link href="/docs/basics/operators/arithmetic/">a warning</Link>. Beside
        a <C>Decimal</C>, <C>18 / 100</C> could mean two numbers: 0, as for whole numbers, or 0.18. Kavach
        doesn&apos;t pick one for you. It is an error that shows the number to write:
      </P>
      <Ex name="datatypes/uneven-decimal.fails" />
      <P>In generic code, where <C>T</C> may be a whole number or a <C>Decimal</C>, it is an error too:</P>
      <Ex name="datatypes/uneven-generic.fails" />
      <P>These have one meaning, so they are fine:</P>
      <Ex name="datatypes/division-one-meaning" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/01-basics/08-operators.md" label="spec 1.8 · an uneven division" />
        <SrcRef file={`${BASICS}/uneven-written-division-beside-a-decimal-is-an-error.kav`} label="refused, tested" />
        <SrcRef file={`${BASICS}/a-written-division-with-one-meaning-is-allowed.kav`} label="allowed, tested" />
      </div>
      <H2>Two warnings about a lost fraction</H2>
      <P>
        Here the code compiles, but the fraction is gone before it is used. <C>total / people</C> divides two{" "}
        <C>Int</C>s first, and <C>Float(…)</C> gets what is left. Convert the two numbers, not the result:
      </P>
      <Ex name="datatypes/fraction-lost.warns" />
      <P>
        In a <Link href="/docs/basics/data-types/decimal/#fixed-places">Decimal with fixed places</Link>, every
        result is rounded to them. So <C>vat / 100</C> is rounded before it multiplies. Work it out in plain{" "}
        <C>Decimal</C>s, which keep every digit of a product, and round once at the end:
      </P>
      <Ex name="datatypes/rate-rounded.warns" />
      <P>
        The first line lost 2.50 euros: <C>vat / 100</C> became <C>0.08</C>. The second is right, 82.50 euros, and
        prints <C>82.5</C>. A fixed-places <C>Decimal</C> keeps the places its value has, and isn&apos;t padded to{" "}
        <C>places</C>. For a fixed number of places on screen, write <C>amount.text(places: 2)</C>.
      </P>
      <P>
        <C>net * vat / 100</C> gives no warning, but it rounds twice, the product and then the quotient, so it may be a
        cent off.
      </P>
      <SrcRef file={`${BASICS}/a-fraction-lost-before-it-is-used-warns.kav`} label="both, tested" />
      <H2>Every pair beside each other</H2>
      <P>
        Find the left side in the first column and the right side in the first row: the cell is the type of{" "}
        <C>left + right</C>, and of <C>-</C>, <C>*</C>, <C>/</C> and <C>%</C>. Comparisons are allowed for the same
        pairs. <C>2</C> is a whole number written in the code and <C>2.5</C> one written with a point. A type&apos;s
        name is a variable, or what a call or arithmetic gives:
      </P>
      <Table header={pairs("left \\ right").header} rows={pairs("left \\ right").rows} />
      <ul className={list}>
        <li><C>Int8</C> stands for every whole-number type but <C>Int</C> and <C>BigInt</C>. Two different ones are an error too.</li>
        <li><C>**</C> goes by the same table, but takes no <C>Decimal</C>.</li>
        <li>Two written numbers still take the type their place expects: <C>const d: Decimal = 1 + 1.50</C> is an exact <C>Decimal</C>.</li>
      </ul>
      <H2>Every value where a type is expected</H2>
      <P>
        The same for a value given where a type is written: a variable, a field, a parameter or a result.{" "}
        <C>1 + 1</C> stands for arithmetic on written numbers:
      </P>
      <Table header={pairs("given \\ expected").header} rows={pairs("given \\ expected").rows} />
      <P>
        The one type here that fits another is a <Link href="/docs/basics/data-types/ranged-integers/">range</Link>:
        its value is an <C>Int</C> already.
      </P>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={SPEC} label="spec 2.1 · the two tables" />
        <SrcRef file={`${TESTS}/a-whole-number-written-alone-fits-where-a-float-goes.kav`} label="written numbers, tested" />
        <SrcRef file={`${TESTS}/a-whole-number-variable-never-becomes-a-float.kav`} label="variables, tested" />
        <SrcRef file={`${TESTS}/a-whole-number-a-float-cannot-hold-exactly-is-an-error.kav`} label="exact or refused, tested" />
      </div>
    </>
  ),
  quiz: [
    {
      type: "choice",
      prompt: <>Given <C>const price: Float = 1.5</C> and <C>const n = 2</C>, which line compiles?</>,
      options: ["print(price * 2)", "print(price * n)", "Both"],
      answer: 0,
      explain: "The 2 is written in the code, so it fits beside a Float. n is an Int variable, so it needs Float(n).",
    },
    {
      type: "choice",
      prompt: <>A loop adds <C>Decimal</C> prices to a total. How should the total start?</>,
      options: ["let total = 0", "let total: Decimal = 0", "let total = 0.0"],
      answer: 1,
      explain: "With no type written, 0 makes an Int and 0.0 a Float, and neither takes a Decimal later.",
    },
  ],
};
