import Link from "next/link";
import { CodeBlock } from "@/components/code-block";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import { Terminal } from "@/components/terminal";
import type { LessonDoc } from "@/lib/chapter";
import { loadProject } from "@/lib/samples";
import { OpTable, operatorGroups } from "./operator-tables";
import { Ex, H2, Note, P } from "./parts";

const symbolsFix = loadProject("operators/symbols-fix", ["src/main.kav"]);

// ---------- Operators ----------

export const operatorsDoc: LessonDoc = {
  lead: "Operators compute with values: + adds, == compares, and combines two conditions, ?? picks a default.",
  simple: <>Operators are the small symbols and words that do the work between values, like the keys on a calculator: <C>+</C> adds, and <C>==</C> asks &quot;are these the same?&quot;. This page lists all of them, each with an example.</>,
  minutes: 6,
  before: ["basics/variables"],
  body: (
    <>
      <P>
        Every operator in Kavach, group by group: what it is called, what it does in plain words, and an example
        with its result. The results below were printed by the real compiler.
      </P>
      {operatorGroups.map((g) => (
        <OpTable key={g.title} {...g} />
      ))}
      <Note>
        Comparisons chain with any mix of <C>== != &lt; &lt;= &gt; &gt;=</C> and any number of values: each part
        compares its two neighbours, every value is worked out once, and the chain stops at the first part that is
        false. Brackets group as usual: <C>(a == b)</C> is worked out first, to <C>true</C> or <C>false</C>, and that
        answer is then compared as one value. Whole chains join with <C>and</C>, <C>or</C> and <C>not</C>, with no
        brackets needed, since comparisons go first: <C>a == b == c or d == e == d</C>. There is no <C>===</C> or{" "}
        <C>!==</C>: <C>==</C> and <C>!=</C> already compare contents, and no variable is converted to be compared.
      </Note>
      <P>
        Because a bracket gives a <C>Bool</C>, comparing it with a number is refused: <C>(a &lt; b) &lt; c</C> would
        ask whether <C>true</C> is less than <C>3</C>.
      </P>
      <Ex name="operators/group-chain.fails" />
      <Note>
        Logic is written in words, <C>and</C>, <C>or</C>, <C>not</C>, so a condition reads like a sentence. When
        operators mix, <Link href="/docs/basics/operators/precedence/">precedence</Link> decides which goes first;
        when in doubt, use brackets.
      </Note>
      <P>
        Your own types can have <C>+</C>, <C>-</C>, <C>&lt;</C> and the others too, by implementing an interface:
        see <Link href="/docs/types/operators-for-your-types/">Operators for Your Types</Link>. <C>a @ b</C> is the
        product of two <Link href="/docs/types/matrices/">matrices</Link>.
      </P>
    </>
  ),
};

export const arithmeticDoc: LessonDoc = {
  lead: "+ - * / work as in school; % is the remainder and ** the power.",
  simple: <>These are the sums from school, written with the symbols on a keyboard: <C>*</C> for times and <C>/</C> for divide. One surprise: dividing two whole numbers gives a whole number, so <C>7 / 2</C> is <C>3</C>.</>,
  minutes: 3,
  body: (
    <>
      <Ex name="operators/arithmetic.warns" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>Two <C>Int</C>s divide to an <C>Int</C>: <C>7 / 2</C> is <C>3</C>. Use a float, <C>7.0 / 2</C>, for <C>3.5</C>.</li>
        <li>Written with two numbers that don&apos;t divide evenly, as <C>7 / 2</C> is here, it also gets a warning: it rarely means what it says. Write <C>7.div_floor(2)</C> when the whole part is what you want.</li>
        <li>Beside a <C>Decimal</C> and in generic code, an uneven written division is an error, as it could mean two numbers: see <Link href="/docs/basics/data-types/mixing-numbers/#a-written-division">Mixing numbers</Link>.</li>
        <li><C>Float(a / b)</C> of two <C>Int</C>s gives a warning: the fraction is lost before the conversion. Write <C>Float(a) / Float(b)</C>.</li>
        <li><C>2 ** 10</C> is 2 to the power 10.</li>
        <li>A whole-number result too big for its type stops the program; it never wraps to a wrong number. Arithmetic on number literals alone, with no type written, is the exception: <C>const big = 2 ** 100</C> is a <Link href="/docs/basics/data-types/bigint/"><C>BigInt</C></Link> with the exact value.</li>
      </ul>
      <P>
        <C>**</C> works on whole numbers and floats, both sides of one type. On a <C>Decimal</C> it is refused,
        and the message says to multiply instead. That includes numbers that are <C>Decimal</C>s only because of
        where they go, as in <C>const kilo: Decimal = 2 ** 10</C>:
      </P>
      <Ex name="operators/decimal-power.fails" />
      <H2>Negative numbers: two ways to divide</H2>
      <Ex name="operators/floor.warns" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>/</C> and <C>%</C> round toward zero, as C and Java do: <C>-7 / 2</C> is <C>-3</C>, and <C>-7 % 3</C> is <C>-1</C>.</li>
        <li><C>div_floor</C> rounds down, and <C>mod</C> gives a remainder with the sign of the number you divide by, as Python&apos;s <C>{"//"}</C> and <C>%</C> do: <C>-4</C> and <C>2</C>.</li>
        <li>Use <C>mod</C> for anything that wraps around, such as days of the week: 3 days before day 1 is day <C>5</C>, never <C>-2</C>.</li>
      </ul>
      <H2>A minus before a literal</H2>
      <P>
        A minus written right before a number literal belongs to it, so a method called on it gets the negative
        number: <C>-7.abs()</C> is <C>7</C>. Before a name, <C>-</C> comes after the call: <C>-x.abs()</C> is{" "}
        <C>-(x.abs())</C>. <C>**</C> is the one exception, as in mathematics: <C>-2 ** 2</C> is <C>-4</C>.
      </P>
      <Ex name="operators/minus-literal" />
      <P>An unsigned number has no negative, so a minus before one is refused:</P>
      <Ex name="operators/unsigned-minus.fails" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/01-basics/08-operators.md" label="spec 1.8 · a minus and a literal" />
        <SrcRef file="docs/spec/01-basics/08-operators.md" label="spec 1.8 · unsigned minus" />
      </div>
    </>
  ),
};

export const assignmentDoc: LessonDoc = {
  lead: "= gives a variable a new value; += and the others change it in place.",
  simple: <>Assigning puts a new value into a variable, like refilling a jar you are allowed to open, a <C>let</C>. <C>score += 5</C> is the short way to say &quot;add 5 to what is already there&quot;.</>,
  minutes: 2,
  body: (
    <>
      <Ex name="variables/change" />
      <P><C>score += 5</C> means <C>score = score + 5</C>. Only a <C>let</C> can be assigned to: a variable, or a field, list item or <Link href="/docs/collections/dicts/">dict entry</Link> of one, as <C>totals[&quot;Anna&quot;] += 2.25</C>.</P>
    </>
  ),
};

export const comparisonDoc: LessonDoc = {
  lead: "== != < <= > >= compare two values and give a Bool. They chain, and == compares contents.",
  simple: <>A comparison asks a question about two values, like &quot;is this bag heavier than that one?&quot;, and the answer is always <C>true</C> or <C>false</C>. Two lists are equal when everything inside them is equal.</>,
  minutes: 4,
  body: (
    <>
      <Ex name="operators/comparison" />
      <P>There is one <C>==</C>, and it compares contents, so JavaScript&apos;s <C>===</C> isn&apos;t needed, and is refused with the fix:</P>
      <Ex name="habits/triple-eq.fails" />
      <P>
        <C>in</C> belongs to <C>for</C> alone. To ask whether a list holds a value, write <C>xs.contains(x)</C>, as
        the message says:
      </P>
      <Ex name="operators/in-outside-for.fails" />
      <SrcRef file="docs/spec/01-basics/08-operators.md" label="spec 1.8 · in belongs to for" />
      <H2>Chains</H2>
      <P>
        <C>18 &lt;= age &lt; 65</C> means <C>18 &lt;= age and age &lt; 65</C>, as in mathematics, and{" "}
        <C>age</C> is worked out only once. Any mix of comparisons chains, as long as you like:
      </P>
      <Ex name="operators/chain" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>a == b == 5</C> is <C>a == b and b == 5</C>: all three are equal.</li>
        <li><C>a == b != c</C> is <C>a == b and b != c</C>.</li>
        <li>
          Only neighbours are compared. <C>a != c != b</C> is true although <C>a</C> and <C>b</C> are equal: it
          checks <C>a != c</C> and <C>c != b</C>, never <C>a</C> against <C>b</C>.
        </li>
        <li>The chain stops at the first part that is false, and each value is worked out once.</li>
        <li>A chain can hold any number of values: <C>e &lt; c &lt; a == b &lt; d &lt; f == g</C> has seven.</li>
        <li>
          Brackets group: <C>(a == b) != (c == d)</C> works out each bracket first, then compares the two answers.
        </li>
      </ul>
      <P>
        Your own types chain too. Each pair calls the type&apos;s own method, as it does outside a chain, so a type
        that is <C>Comparable</C> needs nothing more:
      </P>
      <Ex name="operators/chain-own-type" />
      <SrcRef file="tests/conformance/01-basics/a-chain-on-a-comparable-type-calls-its-compare.kav" label="own types in a chain, tested" />
      <P>
        One chain needs care. A <C>&lt;</C> after a name, closed by a <C>&gt;</C> right before a bracket, is a call with
        a type argument, as in <C>ask&lt;Decision&gt;(…)</C>. So <C>low &lt; mid &gt; (high)</C> isn&apos;t two
        comparisons. Leave the brackets out, or join two comparisons with <C>and</C>:
      </P>
      <Ex name="operators/angles-call.fails" />
      <SrcRef file="tests/conformance/01-basics/a-value-between-angles-is-read-as-a-type-argument.kav" label="tested" />
      <H2>Contents, not places</H2>
      <P>
        <C>==</C> looks inside: two lists are equal when their items are, two dicts when their entries are, in any
        order.
      </P>
      <P>
        <C>let b = a</C> copies nothing yet. Both names use one list in memory until one of them changes it, and
        only then is it copied (<Link href="/docs/memory/automatic-memory/how-it-stays-fast/">how it stays fast</Link>).
        While they still share it, <C>a == b</C> is <C>true</C> at once, without looking at a single item:
      </P>
      <Ex name="operators/equal-shared" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>The first <C>a == b</C> is the quick check: one list, so it is equal to itself.</li>
        <li><C>b.push(4)</C> gives <C>b</C> its own copy, so <C>a</C> keeps <C>[2, 3]</C>.</li>
        <li>
          <C>a == [2, 3]</C> is two lists in two places, so their items are compared. The quick check only saves
          time: equal contents are always equal, wherever they live.
        </li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/01-basics/08-operators.md" label="spec 1.8 · equality" />
        <SrcRef file="docs/decisions/0039-equality-is-deep-and-fast.md" label="decision 0039" />
        <SrcRef file="compiler/interp/src/value.rs" line={220} symbol="ptr_eq" label="the quick check, run" />
        <SrcRef file="runtime/native/src/equality.rs" line={45} symbol="if a == b" label="the quick check, native" />
      </div>
      <H2>Functions can&apos;t be compared</H2>
      <P>
        <C>==</C> and <C>!=</C> on two functions are refused, and so is comparing records, unions, lists, dicts,
        sets, tuples and optionals that hold a function. No answer would be reliable: the same lambda written twice is
        two functions, and the compiler may merge or copy functions:
      </P>
      <Ex name="operators/compare-functions.fails" />
      <P>
        Compare what names each function instead, such as an <C>id</C> field. Comparing with <C>none</C> still
        works: it asks whether a function is there, not which one it is:
      </P>
      <Ex name="operators/compare-functions-by-id" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/01-basics/08-operators.md" label="spec 1.8 · functions can't be compared" />
        <SrcRef file="compiler/checker/src/operators.rs" line={176} label="the check" />
        <SrcRef file="tests/conformance/01-basics/functions-cant-be-compared.kav" label="tested" />
        <SrcRef file="tests/conformance/01-basics/values-holding-functions-cant-be-compared.kav" label="values holding one, tested" />
        <SrcRef file="tests/conformance/01-basics/a-function-may-be-compared-with-none.kav" label="with none, tested" />
      </div>
      <H2>Lists in order</H2>
      <P>
        <C>&lt;</C> works on lists, rings and <C>Bytes</C> too. They compare item by item, as text compares letter by
        letter: the first pair that differs decides, and when one runs out first, it is the smaller. The answer is one{" "}
        <C>Bool</C>, never a list of them, as in some array libraries:
      </P>
      <Ex name="operators/list-order" />
      <P>
        So a list of lists, or of tuples, sorts, and has a <C>min</C> and a <C>max</C>. A set or a dict has no order
        (compare <C>s.to_list().sort()</C> instead), nor has an optional:
      </P>
      <Ex name="operators/set-order.fails" />
      <SrcRef file="tests/conformance/01-basics/lists-bytes-and-rings-have-an-order.kav" label="tested" />
      <H2>How comparisons behave</H2>
      <OpTable
        title="Case, text order and other cases worth knowing"
        sample="operators/t-behave"
        chain
        formHeader="Comparison"
        rows={[
          ["==", "Case counts", "Capital and small letters are different letters", '"Anna" == "anna"'],
          ["==", "Ignoring case", "Bring both sides to small letters first", '"Anna".lower() == "anna".lower()'],
          ["<", "Text order", "Text compares letter by letter, as in a dictionary", '"apple" < "banana"'],
          ["<", "Capitals first", "Letters compare by their character code, so every capital comes before every small letter", '"Zebra" < "apple"'],
          ["<", "Digits in text", "Text compares character by character, so \"10\" comes before \"9\"", '"10" < "9"'],
          ["<", "Numbers by value", "Numbers compare as numbers", "10 < 9"],
          ["<", "Characters", "One character against another, by its code", "'a' < 'b'"],
          ["==", "Same look, different text", "é as one character and as e plus an accent are different text: text is not normalized", '`\\u{e9}` == `e\\u{301}`'],
          ["==", "Missing values", "none equals none", "missing == none"],
          ["==", "Records", "Equal when all their fields are equal", 'User(name: "Anna") == User(name: "Anna")'],
        ]}
      />
      <P>
        A whole number written in the code compares with a float, as in <C>x &lt; 3</C>. A variable is never converted
        for it: an <C>Int</C> against a <C>Float</C> is refused, with the fix:
      </P>
      <Ex name="operators/int-float.fails" />
      <P>
        An <Link href="/docs/types/optionals/">optional</Link> compares with a plain value of its type: <C>found == 5</C>{" "}
        is <C>true</C> only when <C>found</C> holds 5, and <C>false</C> when it is <C>none</C>:
      </P>
      <Ex name="operators/optional-equals" />
    </>
  ),
  deeper: (
    <P>
      Two comparisons rarely mean what they say, and get a warning: <C>==</C> between floats worked out while the
      program runs (rounding makes them differ in the last bits; use <C>a.near(b)</C>), and{" "}
      <C>x % 2 == 1</C>, which misses negative odd numbers because <C>-3 % 2</C> is <C>-1</C> (write{" "}
      <C>x % 2 != 0</C>).
    </P>
  ),
};

export const logicalDoc: LessonDoc = {
  lead: "and is true when both sides are; or when either is; not turns true to false.",
  simple: <>These join yes-or-no questions the way we do when we talk. &quot;Sunny and warm&quot; needs both to be true; &quot;rain or snow&quot; is true if either one comes.</>,
  minutes: 3,
  body: (
    <>
      <Ex name="operators/logical" />
      <P>The right side is worked out only when needed: in <C>a and b</C>, if <C>a</C> is false, <C>b</C> is skipped:</P>
      <Ex name="operators/short" />
      <H2>Words, not symbols</H2>
      <P>
        <C>!</C>, <C>&amp;&amp;</C> and <C>||</C>, from C, Java and JavaScript, are refused, and each message says
        which word to write. <C>kavach fix</C> writes them for you:
      </P>
      <CodeBlock code={symbolsFix.files[0].code} file="src/main.kav, before" />
      <Terminal session={symbolsFix.output ?? ""} />
    </>
  ),
};

export const precedenceDoc: LessonDoc = {
  lead: "* and / come before + and -, as in school. When in doubt, use parentheses.",
  simple: <>Like the rule from school that you multiply before you add, precedence decides which part of a sum goes first. Brackets are your way to say &quot;do this part first&quot;, and they make the order clear to anyone reading.</>,
  minutes: 3,
  body: (
    <>
      <Ex name="operators/precedence" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>2 + 3 * 4</C> is 14: the multiplication goes first.</li>
        <li><C>@</C>, the <Link href="/docs/types/matrices/">matrix</Link> product, goes with <C>*</C>, <C>/</C> and <C>%</C>: <C>a + b @ c</C> is <C>a + (b @ c)</C>.</li>
        <li><C>-2 ** 2</C> is <C>-4</C>, as in mathematics: the power goes before the minus.</li>
        <li><C>2 ** 3 ** 2</C> is <C>2 ** 9</C>: powers go right to left.</li>
      </ul>
      <P>
        <C>??</C> goes right to left too: <C>a ?? b ?? c</C> is <C>a ?? (b ?? c)</C>. So <C>b</C> may be an optional
        as well, and the first value that is there wins, like settings read from a flag, then a file, then a default:
      </P>
      <Ex name="operators/default-chain" />
      <SrcRef file="tests/conformance/01-basics/default-groups-to-the-right.kav" label="tested" />
      <H2>try and catch</H2>
      <P>
        <Link href="/docs/errors/try/">try</Link> binds as tightly as a minus sign, so <C>try count(t) + 1</C> is{" "}
        <C>(try count(t)) + 1</C>. <Link href="/docs/errors/catch/">catch</Link> binds the loosest of all, so it
        takes everything on its left:
      </P>
      <Ex name="operators/try-catch-order" />
      <P>
        So <C>count(&quot;x&quot;) + 1 catch 0</C> reads <C>(count(&quot;x&quot;) + 1) catch 0</C>. When{" "}
        <C>count</C> fails, the whole sum is <C>0</C>, not <C>1</C>. To use <C>0</C> for the call alone, put brackets
        around the call and its <C>catch</C>, as above:
      </P>
      <Ex name="operators/catch-loosest" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/01-basics/08-operators.md" label="spec 1.8 · precedence" />
        <SrcRef file="tests/conformance/01-basics/catch-is-the-loosest-operator.kav" label="catch, tested" />
      </div>
      <Note><C>kavach fmt</C> never removes parentheses that help a reader.</Note>
    </>
  ),
};

// ---------- Booleans ----------

export const booleansDoc: LessonDoc = {
  lead: "A Bool is true or false. Comparisons make them, and and, or, not combine them.",
  simple: <>A <C>Bool</C> is a yes-or-no answer, like a light switch: on or off. Only a real yes-or-no counts as a condition; Kavach won&apos;t guess that a zero or empty text means &quot;no&quot;.</>,
  minutes: 3,
  before: ["basics/operators"],
  body: (
    <>
      <Ex name="datatypes/bool" />
      <Ex name="operators/logical" />
      <H2>Only a Bool is a condition</H2>
      <P>Some languages treat <C>0</C>, empty text or <C>none</C> as false. Kavach doesn&apos;t, and says what to write instead:</P>
      <Ex name="bool/truthy.fails" />
    </>
  ),
};
