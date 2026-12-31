import Link from "next/link";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import type { LessonDoc } from "@/lib/chapter";
import { Ex, Files, H2, Note, P } from "./parts";
import { Limits } from "./limits";

// ---------- Data Types ----------

// Every built-in type (spec 2.1), then the types built from others; each
// row links to the page that teaches it.
const single: [string, string, string, string][] = [
  ["Int", "a whole number, 64 bits", "31, -7, 1_000_000", "/docs/basics/data-types/int/"],
  ["Int8 Int16 Int32", "a smaller whole number", "-128", "/docs/basics/data-types/sized-integers/"],
  ["UInt8 … UInt64", "a whole number that is never negative", "200", "/docs/basics/data-types/sized-integers/"],
  ["Int<bits: n>", "a whole number of exactly n bits; UInt<bits: n> for one never negative", "UInt<bits: 12>", "/docs/basics/data-types/any-bit-width/"],
  ["Int<range: a..=b>", "a whole number always from a to b", "Int<range: 1..=65535>", "/docs/basics/data-types/ranged-integers/"],
  ["Float", "a number with a fraction, 64 bits", "1.68", "/docs/basics/data-types/float-and-float32/"],
  ["Float32", "a 32-bit float, what GPUs compute fastest", "0.5", "/docs/basics/data-types/float-and-float32/"],
  ["Decimal", "an exact decimal of any size: Kavach's big decimal, for money", "499.99", "/docs/basics/data-types/decimal/"],
  ["BigInt", "a whole number of any size", "2 ** 100", "/docs/basics/data-types/bigint/"],
  ["Bool", "true or false", "true", "/docs/basics/data-types/bool/"],
  ["Char", "one character", "'A', '日'", "/docs/basics/data-types/char/"],
  ["String", "text", "\"Anna\"", "/docs/basics/strings/"],
  ["Bytes", "raw bytes, as in files and on the network", "\"hi\".bytes()", "/docs/standard-library/bytes/"],
  ["Json", "JSON whose shape is known only while running", "json.parse(text)", "/docs/standard-library/json/json-values/"],
];

const built: [string, string, string][] = [
  ["[T]", "a list of T", "/docs/collections/lists/"],
  ["{K: V}", "a dict from keys K to values V", "/docs/collections/dicts/"],
  ["Set<T>", "each T once", "/docs/collections/sets/"],
  ["(A, B)", "a tuple: a few values together", "/docs/collections/tuples/"],
  ["T?", "a T, or none", "/docs/types/optionals/"],
  ["type Name { … }", "a record of your own", "/docs/types/records/"],
  ["type Name = A | B", "a union: one of several cases", "/docs/types/unions/"],
  ["(name: T, …)", "an anonymous record", "/docs/types/anonymous-records/"],
  ["fn(A) -> B", "a function", "/docs/functions/functions-as-values/"],
  ["interface Name", "any type that keeps a promise", "/docs/types/interfaces/"],
];

export const dataTypesDoc: LessonDoc = {
  lead: "Every value has a type: whole numbers are Int, text is String, true and false are Bool, and so on.",
  simple: <>A type is the kind of a value, like sorting things into boxes marked &quot;numbers&quot;, &quot;text&quot; and &quot;yes or no&quot;. Knowing the kind of every value lets Kavach stop you from mixing them up by mistake.</>,
  minutes: 4,
  before: ["basics/variables"],
  body: (
    <>
      <Ex name="datatypes/overview" />
      <P>You didn&apos;t write a single type: the compiler works each one out from the value.</P>
      <H2>Built-in types</H2>
      <div className="overflow-x-auto">
        <table className="w-full border-collapse text-[15px]">
          <thead>
            <tr className="border-b border-line text-left text-soft">
              <th className="py-2 pr-4 font-bold">Type</th>
              <th className="py-2 pr-4 font-bold">Holds</th>
              <th className="py-2 font-bold">Example</th>
            </tr>
          </thead>
          <tbody>
            {single.map(([t, what, ex, href]) => (
              <tr key={t} className="border-b border-line">
                <td className="py-2 pr-4"><Link href={href}><C>{t}</C></Link></td>
                <td className="py-2 pr-4 text-muted">{what}</td>
                <td className="py-2"><C>{ex}</C></td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
      <H2>Types built from other types</H2>
      <div className="overflow-x-auto">
        <table className="w-full border-collapse text-[15px]">
          <tbody>
            {built.map(([t, what, href]) => (
              <tr key={t} className="border-b border-line">
                <td className="py-2 pr-4"><Link href={href}><C>{t}</C></Link></td>
                <td className="py-2 text-muted">{what}</td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
      <H2>No null: none instead</H2>
      <P>
        Kavach has no <C>null</C> that any value could secretly be. A value that may be missing has a{" "}
        <C>?</C> in its type, as in <C>String?</C>, and is <C>none</C> when missing. The compiler then makes you
        handle that case, here with <C>??</C>, which gives a fallback: see{" "}
        <Link href="/docs/types/optionals/">Optionals</Link>.
      </P>
      <P>
        JSON does have <C>null</C>. Read as a <C>Json</C> value it is <C>Null</C>, and a key that isn&apos;t there
        reads as <C>Null</C> too. Decoded into your own type, it becomes <C>none</C>:
      </P>
      <Ex name="datatypes/null" />
      <P>Writing <C>null</C> (or <C>nil</C>, <C>None</C>, <C>undefined</C>) in Kavach code is an error that says what to write:</P>
      <Ex name="habits/null.fails" />
      <Note>
        Where a <C>Json</C> value is expected,{" "}
        <C>none</C> becomes JSON&apos;s <C>null</C>; more on <Link href="/docs/standard-library/json/json-values/">Json values</Link>.
      </Note>
      <Note>
        Kavach never turns one number type into another behind your back. An <C>Int</C> variable plus a{" "}
        <C>Float</C> is an error until you say which you want: see <Link href="/docs/basics/data-types/mixing-numbers/">Mixing numbers</Link>.
      </Note>
      <H2>Limits and sizes</H2>
      <Limits id="numbers" />
    </>
  ),
  quiz: [
    {
      type: "choice",
      prompt: <>Which type should hold a price like 499.99?</>,
      options: ["Decimal", "Float", "Int"],
      answer: 0,
      explain: "Decimal is exact. A Float rounds in binary, so cents can drift.",
    },
  ],
};

export const intDoc: LessonDoc = {
  lead: "Int is a whole number, positive or negative, up to about nine quintillion.",
  simple: <>An <C>Int</C> is a whole number, with no part after the point: the kind you use to count people or pages. If it ever grows past its limit, the program stops with a message instead of giving a wrong number.</>,
  minutes: 3,
  body: (
    <>
      <Ex name="datatypes/int.warns" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>_</C> groups digits so big numbers stay readable; it changes nothing.</li>
        <li><C>0xff</C> is hexadecimal, <C>0o644</C> octal (as file permissions are written) and <C>0b1010</C> binary.</li>
        <li>Dividing two <C>Int</C>s gives an <C>Int</C>: <C>7 / 2</C> is <C>3</C>, and the compiler warns, since that is rarely what was meant (see <Link href="/docs/basics/operators/arithmetic/">Arithmetic</Link>). <C>%</C> gives the remainder.</li>
      </ul>
      <P>An <C>Int</C> that goes past its limit stops the program with a message; it never wraps around to a wrong number.</P>
    </>
  ),
};

export const sizedDoc: LessonDoc = {
  lead: "Int8 to Int32 and UInt8 to UInt64 hold whole numbers in less space, or only positive ones.",
  simple: <>These are smaller boxes for whole numbers: a <C>UInt8</C> holds only 0 to 255. In some languages a full box rolls over to 0, like an old car&apos;s mileage counter; Kavach stops with a message instead.</>,
  minutes: 3,
  body: (
    <>
      <Ex name="datatypes/sized" />
      <P>A <C>UInt8</C> holds 0 to 255, an <C>Int8</C> -128 to 127. A number that can&apos;t fit is refused before the program runs, with the type to use instead:</P>
      <Ex name="datatypes/sized-too-big.fails" />
      <P>That holds however the number gets its type. Here the other branch makes the <C>if</C> an <C>Int32</C>:</P>
      <Ex name="datatypes/too-big-branch.fails" />
      <SrcRef file="tests/conformance/02-types/a-number-too-big-for-its-place-is-an-error.kav" label="tested" />
      <P>
        Going past the limit while the program runs stops it, at the exact step. C and Go would wrap 255 + 1 round
        to 0 and carry on with a wrong number; Kavach never does:
      </P>
      <Ex name="types/sub-overflow.panics" />
      <P>When the compiler knows where the count starts and how often the loop runs, it doesn&apos;t wait for the run:</P>
      <Ex name="types/sub-overflow-known.fails" />
      <P>
        Such an error names both ways out: widen first, so the sum is worked out in an <C>Int</C>, or{" "}
        <Link href="/docs/basics/data-types/any-bit-width/#arithmetic-at-the-width">wrap round</Link> on purpose.
        The editor offers the first as a quick fix, and <C>kavach fix</C> applies it where it leaves no error:
      </P>
      <Files name="types/overflow-help" first={["src/main.kav"]} />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>Arithmetic keeps its operands&apos; type wherever it is used, so moving <C>a + b</C> into a variable never changes its result.</li>
        <li><C>level += 1</C> keeps <C>level</C>&apos;s type, so its help says to declare <C>level</C> with a wider type, or to write <C>level = level.wrapping_add(1)</C>.</li>
        <li>A <Link href="/docs/basics/data-types/ranged-integers/">range type</Link> can&apos;t wrap, so it gets only the first way.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/01-basics/08-operators.md" label="spec 1.8 · two ways out" />
        <SrcRef file="tests/conformance/01-basics/a-small-overflow-has-two-ways-out.kav" label="tested" />
        <SrcRef file="tools/lsp/src/widen.rs" label="the editor's quick fix" />
      </div>
      <P>The smallest value has no positive twin, so even dividing it by -1 doesn&apos;t fit, and is caught the same way:</P>
      <Ex name="datatypes/narrow-div.panics" />
      <P>
        These are short names for widths of 8, 16, 32 and 64 bits. For any other width, such as a 12-bit register,
        see <Link href="/docs/basics/data-types/any-bit-width/">Any bit width</Link>; for a number between two ends,
        such as a port, see <Link href="/docs/basics/data-types/ranged-integers/">Ranged integers</Link>.
      </P>
    </>
  ),
};

export const floatDoc: LessonDoc = {
  lead: "Float is a number with a fraction, in 64 bits; Float32 is the 32-bit kind that GPUs compute fastest.",
  simple: <>A <C>Float</C> is a number with a part after the point, such as a height or a temperature. It is stored in a way that keeps most decimals a tiny bit off, so for money, use <C>Decimal</C> instead.</>,
  minutes: 3,
  body: (
    <>
      <Ex name="datatypes/float" />
      <P>
        A <C>Float</C> always prints with a point or an exponent (<C>1000000000.0</C>), so you can tell it from an{" "}
        <C>Int</C>. Floats are stored in binary, so most decimals are kept a tiny bit off; for money, use{" "}
        <Link href="/docs/basics/data-types/decimal/">Decimal</Link>.
      </P>
      <P>
        A whole number written in the code fits where a <C>Float</C> or <C>Float32</C> goes: <C>x / 2</C>,{" "}
        <C>area(2, 3)</C>. An <C>Int</C> variable doesn&apos;t: write <C>Float(n)</C>. See{" "}
        <Link href="/docs/basics/data-types/mixing-numbers/">Mixing numbers</Link>.
      </P>
      <P>
        A number literal must fit its type. A <C>Float32</C> reaches only about <C>3.4e38</C>, so a bigger literal is
        a compile error. A value worked out while the program runs that grows past it becomes <C>inf</C> instead:
      </P>
      <Ex name="datatypes/float32-fit.fails" />
      <P>
        <C>-0.0</C> is negative zero, as IEEE 754 has it. It equals <C>0.0</C>, but dividing by it gives{" "}
        <C>-inf</C>:
      </P>
      <Ex name="datatypes/negative-zero" />
      <H2>NaN and infinities</H2>
      <P>
        <C>0.0 / 0.0</C> is <C>NaN</C>, &quot;not a number&quot;, and <C>1.0 / 0.0</C> is <C>inf</C>. Three methods
        of <C>Float</C> and <C>Float32</C> say which a value is: <C>x.is_nan()</C>, <C>x.is_infinite()</C> for{" "}
        <C>inf</C> or <C>-inf</C>, and <C>x.is_finite()</C> for a number that is neither:
      </P>
      <Ex name="datatypes/float-checks" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>NaN</C> is the one value <C>==</C> never holds for, itself included, so <C>x == NaN</C> can&apos;t find one: ask <C>x.is_nan()</C>.</li>
        <li>To leave <C>NaN</C> out of a list, filter it: <C>xs.filter(x =&gt; not x.is_nan())</C>, as in <Link href="/docs/collections/grouping-and-statistics/">statistics</Link>.</li>
      </ul>
      <P>
        Write infinity as <C>infinity</C>, and minus infinity as <C>-infinity</C>. It is a <C>Float</C>, the same value
        as <C>math.inf</C>, with no <C>use</C> needed; where a <C>Float32</C> is expected, it is a <C>Float32</C>. It prints as <C>inf</C>, and comparing with it gets no rounding
        warning, as an infinity is exact:
      </P>
      <Ex name="datatypes/infinity" />
      <P>
        Whole numbers have no infinity. For &quot;no limit&quot; on an <C>Int</C>, use an{" "}
        <Link href="/docs/types/optionals/">optional</Link> that is <C>none</C>:
      </P>
      <Ex name="datatypes/infinity-int.fails" />
      <P>
        So converting <C>NaN</C> or an infinity to a whole number, or to a <C>Decimal</C>, panics. Under{" "}
        <C>try</C> or <C>catch</C>, the conversion to a whole number fails with a <C>SizeError</C> instead:
      </P>
      <Ex name="datatypes/nan-convert.panics" />
      <P>
        As a range&apos;s end, <C>0..infinity</C> counts with no end in a <C>for</C>:{" "}
        <Link href="/docs/basics/for-loop/over-a-range/#counting-with-no-end">counting with no end</Link>.
      </P>
      <SrcRef file="tests/conformance/01-basics/infinity-is-a-float.kav" label="infinity, tested" />
      <SrcRef file="tests/conformance/01-basics/a-whole-number-has-no-infinity.kav" label="no whole-number infinity, tested" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/14-standard-library/02-built-in-methods.md" label="spec 14.2 · is_nan, is_finite, is_infinite" />
        <SrcRef file="tests/conformance/14-standard-library/float-is-nan-finite-and-infinite.kav" label="tested" />
      </div>
      <H2>Its 64 bits</H2>
      <P>
        Binary formats store a <C>Float</C> as its 64 bits in IEEE 754 form. <C>x.bits()</C> gives them as a{" "}
        <C>UInt64</C>, and <C>Float.from_bits(n)</C> turns them back into the same <C>Float</C>:
      </P>
      <Ex name="datatypes/float-bits" />
      <H2>The same bits everywhere</H2>
      <P>
        A <C>Float</C> or <C>Float32</C> program gives the same results, to the last bit, on every machine, system
        and build, interpreted or native. So a game&apos;s simulation, or a test&apos;s expected number, doesn&apos;t
        change from Windows to Linux:
      </P>
      <Ex name="math/same-bits" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>Each <C>+ - * /</C> is rounded on its own, as IEEE 754 says: a multiply and an add are never fused into one step, and a sum keeps its order. So <C>a * b + 3.3</C> is <C>5.720000000000001</C> everywhere.</li>
        <li><C>std.math</C>&apos;s functions are Kavach&apos;s own code, the same on every system. <C>math.sin(1e22)</C> needs a careful reduction of its huge argument, which some C libraries cut short.</li>
        <li>Each is within one unit in the last place of the exact result: <C>math.exp(1.0)</C> is one unit above <C>math.e</C>.</li>
        <li>Only the GPU is apart: its own hardware works out <C>gpu fn</C>s.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/02-types/01-built-in-types.md" label="spec 2.1 · the same bits" />
        <SrcRef file="tests/conformance/02-types/floats-give-the-same-bits-everywhere.kav" label="tested" />
        <SrcRef file="tests/conformance/02-types/a-float32-literal-must-fit.kav" label="literals fit, tested" />
        <SrcRef file="docs/decisions/0122-floats-give-the-same-bits-everywhere.md" label="decision 0122" />
      </div>
    </>
  ),
};

export const decimalDoc: LessonDoc = {
  lead: "Decimal holds decimal numbers exactly, with as many digits as they need: it is Kavach's big decimal. Use it for money.",
  simple: <>A <C>Decimal</C> keeps a number exactly as you wrote it, to the last digit, like an accountant&apos;s ledger. That is why prices and bills belong in it: the sums never drift by a tiny amount.</>,
  minutes: 3,
  body: (
    <>
      <Ex name="datatypes/money" />
      <P>
        Write the type, <C>: Decimal</C>, and the number is kept exactly as written. A <C>Float</C> would compute{" "}
        <C>0.1 + 0.2</C> as <C>0.30000000000000004</C> when worked out while the program runs; a <C>Decimal</C> gives{" "}
        <C>0.3</C>:
      </P>
      <Ex name="types/sub-decimal" />
      <P>
        A <C>Decimal</C> keeps its scale, the places after its point. <C>+</C> and <C>-</C> keep the larger count
        of places of their two sides, and <C>*</C> keeps the sum of the two counts. A division that ends within 18
        places keeps the fewest that hold its result exactly (more <a href="#division">below</a>). <C>==</C> compares the values, not the places. <C>Decimal(x)</C> of a <C>Float</C> goes through
        the float&apos;s shortest text, so <C>Decimal(0.1)</C> is exactly <C>0.1</C>:
      </P>
      <Ex name="datatypes/decimal-scale" />
      <P>A <C>Decimal</C> literal keeps the places it is written with, through <C>Decimal(…)</C> too:</P>
      <Ex name="datatypes/decimal-keeps-places" />
      <P>
        A <C>Decimal</C>&apos;s exponent goes from -10,000 to 10,000, so a short text like <C>1e999999999</C>{" "}
        can&apos;t make a huge value. Text from outside past it fails to read; a literal past it is a compile error:
      </P>
      <Ex name="datatypes/decimal-literal-huge.fails" />
      <SrcRef file="docs/spec/02-types/01-built-in-types.md" label="spec 2.1 · places of a result" />
      <H2>Division</H2>
      <P>
        A division works out 18 places after the point, or as many as its numbers have when that is more. What comes
        after them is cut off, not rounded:
      </P>
      <Ex name="datatypes/decimal-division" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>Cutting off is what makes your own rounding right. Rounding twice, at 18 places and then to cents, could be a cent off; here only <C>round(2)</C> rounds.</li>
        <li>A number divided again and again reaches 0 in the end.</li>
        <li>An uneven division of written whole numbers beside a <C>Decimal</C>, as <C>price * (18 / 100)</C>, is an error that says to write <C>0.18</C>: see <Link href="/docs/basics/data-types/mixing-numbers/#a-written-division">Mixing numbers</Link>.</li>
      </ul>
      <SrcRef file="tests/conformance/02-types/a-decimal-division-keeps-18-places-or-its-operands.kav" label="tested" />
      <H2>Rounding</H2>
      <Ex name="datatypes/rounding" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>round(2)</C> rounds to 2 places, a half away from zero: <C>2.345</C> becomes <C>2.35</C>, <C>-2.345</C> becomes <C>-2.35</C>. This is how most people round by hand.</li>
        <li><C>round_even(2)</C> rounds a half to the even digit, &quot;banker&apos;s rounding&quot;: <C>2.345</C> becomes <C>2.34</C>, <C>2.355</C> becomes <C>2.36</C>. Over many sums, halves then go up as often as down, so totals don&apos;t drift upward. Banks and statistics use it.</li>
        <li>To show an amount with exactly 2 places, <C>4.50</C>, write <C>price.text(places: 2)</C>: see <Link href="/docs/basics/strings/numbers-as-text/">Numbers as text</Link>.</li>
      </ul>
      <H2>As big as it needs to be</H2>
      <P>
        There is no separate <C>BigDecimal</C> type to learn: a <C>Decimal</C> grows by itself. Up to about 38 digits
        it is kept in a fast 128-bit form, and beyond that it keeps every digit, with no change to your code.
      </P>
      <H2>Fixed places</H2>
      <P>
        <C>Decimal&lt;digits: 10, places: 2&gt;</C> holds at most 10 digits, 2 of them after the point, as SQL&apos;s{" "}
        <C>NUMERIC(10, 2)</C>: from −99,999,999.99 to 99,999,999.99. Arithmetic gives the same type, and a result
        with more places is rounded to 2, a half away from zero:
      </P>
      <Ex name="datatypes/decimal-places" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>digits</C> is from 1 to 65,535 and <C>places</C> from 0 to <C>digits</C>, each a literal or a constant.</li>
        <li>A value keeps the places it has, so <C>1.5</C> prints <C>1.5</C>, not <C>1.50</C>. In JSON it is the number it is.</li>
        <li>It is a type of its own: a plain <C>Decimal</C> and a <C>Decimal</C> with other numbers don&apos;t mix with it. It isn&apos;t even given where a plain <C>Decimal</C> is expected, though other types with numbers, such as <C>Bytes&lt;len: 32&gt;</C>, go where the type without them is. <C>Decimal(price)</C> converts back.</li>
      </ul>
      <P>
        A literal with more places or digits than the type has is a compile error: it is never rounded without a word.
        A literal beside an operator takes the type too, so <C>price * 0.185</C> is a compile error, as{" "}
        <C>0.185</C> has 3 places:
      </P>
      <Ex name="datatypes/decimal-places-literal.fails" />
      <P>So is a constant worked out from literals: <C>62 / 1000</C> is 0.062, which has 3 places. Multiply first, and the amount is rounded once, at the end:</P>
      <Ex name="datatypes/decimal-places-constant.fails" />
      <SrcRef file="tests/conformance/02-types/a-constant-is-not-rounded-to-its-decimal-places.kav" label="tested" />
      <P>
        A result with more digits before the point than the type has room for panics, as overflow does. When the
        compiler knows the values, as for <C>most + 1</C> with <C>most</C> a <C>const</C>, it always panics, so it is
        a compile error:
      </P>
      <Ex name="datatypes/decimal-places-overflow.panics" />
      <P>
        <C>Decimal&lt;digits: 10, places: 2&gt;(x)</C> converts any number, rounding the same way, and panics when{" "}
        <C>x</C> doesn&apos;t fit. Under <C>try</C> or <C>catch</C> it fails with a <C>SizeError</C> instead. Text is
        read as a <C>Decimal</C> first: <C>Decimal&lt;digits: 10, places: 2&gt;(try Decimal(text))</C>.
      </P>
      <P>
        <C>abs</C>, <C>min</C>, <C>max</C>, <C>clamp</C>, <C>round</C> and <C>round_even</C> give the same type, and so
        does a list&apos;s <C>sum</C>, which is checked once, at the end:
      </P>
      <Ex name="datatypes/decimal-places-methods" />
      <Ex name="datatypes/decimal-places-sum" />
      <P>
        Not built yet: one given to a generic function, and a list&apos;s <C>mean</C>, <C>median</C>, <C>var</C>,{" "}
        <C>std</C> and <C>describe</C>, and an option read by <C>cli.parse</C>. Convert with <C>Decimal(x)</C> first.
      </P>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="tests/conformance/02-types/decimal-places-round-each-result.kav" label="rounding, tested" />
        <SrcRef file="tests/conformance/02-types/a-literal-that-does-not-fit-decimal-places-is-an-error.kav" label="literals, tested" />
        <SrcRef file="tests/conformance/02-types/decimal-places-panic-past-their-digits.kav" label="overflow, tested" />
        <SrcRef file="tests/conformance/02-types/known-decimal-places-overflow-is-an-error.kav" label="known overflow, tested" />
        <SrcRef file="tests/conformance/02-types/try-into-decimal-places-fails-with-a-size-error.kav" label="SizeError, tested" />
        <SrcRef file="tests/conformance/02-types/decimal-places-have-abs-min-max-and-clamp.kav" label="abs, min, max, clamp, tested" />
        <SrcRef file="tests/conformance/02-types/decimal-places-round-to-the-same-type.kav" label="round, tested" />
        <SrcRef file="tests/conformance/02-types/a-sum-of-decimal-places-keeps-the-type.kav" label="sum, tested" />
        <SrcRef file="compiler/checker/src/decimal_places.rs" label="the checker's rules" />
      </div>
      <H2>Reading one from text</H2>
      <P>
        <C>Decimal(text)</C> reads a number from text, which can fail. Text from outside may be hostile, so the
        exponent has a limit: a number past <C>10^10_000</C> or below <C>10^-10_000</C> fails. Without it,{" "}
        <C>1e999999999</C>, 11 characters, would ask for a billion digits:
      </P>
      <Ex name="datatypes/decimal-text" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>
          The same limit holds for every <C>Decimal</C> read from outside: <C>cli.parse</C>, and the text fields{" "}
          <C>json.decode_texts</C> reads, as for numbers in <Link href="/docs/standard-library/json/">JSON</Link>.
        </li>
        <li>A literal in your program is read as you wrote it.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/02-types/01-built-in-types.md" label="spec 2.1 · Decimal" />
        <SrcRef file="tests/conformance/02-types/decimal-text-past-the-exponent-limit-fails.kav" label="tested" />
      </div>
    </>
  ),
};

export const bigintDoc: LessonDoc = {
  lead: "BigInt is a whole number of any size, worked out exactly.",
  simple: <>A <C>BigInt</C> is a whole number with no size limit, like a strip of paper that grows as long as the number needs. It is slower than <C>Int</C>, so use it only for really big numbers.</>,
  minutes: 3,
  body: (
    <>
      <Ex name="types/sub-bigint" />
      <P>
        A constant too big for an <C>Int</C>, like the first two above, is a <C>BigInt</C> by itself. Turn an{" "}
        <C>Int</C> into one with <C>BigInt(i)</C>. It is slower than <C>Int</C>, so use it only when numbers may
        really get that large.
      </P>
      <P>
        Where a type is written, a number of any size takes that type, in hex too, and must fit it:{" "}
        <C>{"const all: UInt<bits: 128> = 2 ** 128 - 1"}</C>.
      </P>
      <SrcRef file="tests/conformance/02-types/a-long-hex-or-binary-number-is-read-whole.kav" label="tested" />
    </>
  ),
};

export const boolDoc: LessonDoc = {
  lead: "Bool has two values, true and false. Comparisons give a Bool.",
  simple: <>A <C>Bool</C> is the answer to a yes-or-no question, like a light switch that is either on or off. &quot;Is the shop open?&quot; has the answer <C>true</C> or <C>false</C>.</>,
  minutes: 2,
  body: (
    <>
      <Ex name="datatypes/bool" />
      <P>The <Link href="/docs/basics/booleans/">Booleans</Link> page shows how to combine them.</P>
    </>
  ),
};

export const convertDoc: LessonDoc = {
  lead: "Convert a value with the name of the type you want: Float(n), Int(text), String(x).",
  simple: <>Sometimes you have a value of one kind and need another, such as the text &quot;2&quot; when you want the number 2. You ask for it by the type&apos;s name, and Kavach never changes a value&apos;s kind without being asked.</>,
  minutes: 4,
  body: (
    <>
      <P>Kavach never changes a variable&apos;s number type on its own. This is refused, with the fix in the message:</P>
      <Ex name="types/sub-no-mixing.fails" />
      <P>Say what you want with the type&apos;s name:</P>
      <Ex name="types/sub-convert" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>Float(n)</C> always works. <C>Int(2.7)</C> cuts the fraction off: <C>2</C>.</li>
        <li>
          Text may not be a number, so <C>Int(text)</C> can fail, and you must say what happens then:{" "}
          <C>catch _ =&gt; 0</C> uses 0. Errors have their own part of the course.
        </li>
        <li>When the text is written in the code, as in <C>Int(&quot;2&quot;)</C>, the compiler reads it itself.</li>
        <li>
          A value too big for the type you ask for panics when the program works it out, and fails with a{" "}
          <C>SizeError</C> under <C>try</C>. When the compiler knows it, as in <C>Int8(300)</C>, it always panics,
          so it is a compile error.{" "}
          <SrcRef file="tests/conformance/02-types/a-known-conversion-that-does-not-fit-is-an-error.kav" label="tested" />
        </li>
      </ul>
      <P>A <C>Bool</C> is not a number, so <C>Int(true)</C> is refused. Write <C>if ready {"{ 1 } else { 0 }"}</C>:</P>
      <Ex name="types/convert-bool.fails" />
      <P>Typed values say which way to go:</P>
      <Ex name="types/sub-mixing" />
      <P>
        Convert the numbers, not a division of them: <C>Float(a / b)</C> has lost the fraction already, and gives a
        warning. Why a variable never converts by itself, which pairs go together, and what a number written in the
        code may do: <Link href="/docs/basics/data-types/mixing-numbers/">Mixing numbers</Link>.
      </P>
    </>
  ),
};
