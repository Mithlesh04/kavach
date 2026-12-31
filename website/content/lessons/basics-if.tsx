import Link from "next/link";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import type { LessonDoc } from "@/lib/chapter";
import { Ex, Files, H2, Note, P, Syntax } from "./parts";

// ---------- If...Else ----------

export const ifDoc: LessonDoc = {
  lead: "if runs a block only when its condition is true; else gives the other way.",
  simple: <>An if is a fork in the road: if it is raining, take an umbrella; otherwise, wear sunglasses. The program asks a yes-or-no question and goes one way or the other.</>,
  minutes: 4,
  before: ["basics/operators", "basics/booleans"],
  body: (
    <>
      <H2>Syntax</H2>
      <Syntax code={"if condition {\n    // when condition is true\n} else {\n    // otherwise\n}"} />
      <H2>Example</H2>
      <Ex name="if/else-if" />
      <P>The conditions are tried top to bottom, and only the first true one runs its block.</P>
      <Note>
        The condition must be a <C>Bool</C>. <C>if stock</C> is an error; write what you mean, such as{" "}
        <C>if stock &gt; 0</C>.
      </Note>
      <H2>= is not ==</H2>
      <P>
        <C>=</C> sets a variable, and only as a statement of its own. In a condition it is an error that says what to
        write instead. The same holds for <C>while</C>:
      </P>
      <Ex name="if/equals.fails" />
      <H2>A branch that can never run</H2>
      <P>Conditions are tried in order, so a wider one first hides a narrower one after it. The compiler warns:</P>
      <Ex name="if/never-true.warns" />
      <P>
        In the <Link href="/docs/tools/editor-setup/">editor</Link>, the quick fix &quot;Remove this branch&quot; takes
        out the <C>else if</C> and its block. An <C>else</C> after it stays, joined to the branch before.
      </P>
    </>
  ),
  tryIt: {
    task: <>Given a number <C>n</C>, print whether it is even or odd.</>,
    answer: <Ex name="if/even-odd" />,
  },
  quiz: [
    {
      type: "type-output",
      prompt: <>What does this print?</>,
      code: 'const stock = 0\nif stock == 0 {\n    print("Sold out")\n} else if stock < 5 {\n    print("Few left")\n} else {\n    print("In stock")\n}',
      answer: "Sold out",
      explain: "The first true condition wins; the others aren't even looked at.",
    },
  ],
};

export const ifOnlyDoc: LessonDoc = {
  lead: "if on its own: the block runs when the condition is true, and is skipped when it isn't.",
  simple: <>Like a note that says &quot;if the milk is finished, buy more&quot;: when it is true, you do it; when it isn&apos;t, you just carry on with the rest of your day.</>,
  minutes: 2,
  body: (
    <>
      <Ex name="if/if" />
      <P>Change <C>34</C> to <C>20</C> and only <C>Done</C> is printed.</P>
    </>
  ),
};

export const elseIfDoc: LessonDoc = {
  lead: "else if tries another condition; the final else catches everything left.",
  simple: <>Like sorting post: if it is for this town, one tray; else if it is for this country, another tray; else, the tray for abroad. The first rule that fits wins, and the last tray takes the rest.</>,
  minutes: 2,
  body: <Ex name="if/else-if" />,
};

export const ifValueDoc: LessonDoc = {
  lead: "An if is a value: it picks between two values in one line.",
  simple: <>Sometimes you don&apos;t want to do something, only to pick a word or a number, like choosing a &quot;child&quot; or &quot;adult&quot; ticket by age. An if can give that choice back as a value, in one line.</>,
  minutes: 2,
  body: (
    <>
      <Ex name="if/value" />
      <P>
        Each block&apos;s last line is its value. This replaces the <C>? :</C> operator of other languages, with
        words a beginner can read. Both branches must give the same type.
      </P>
      <H2>It needs an else</H2>
      <P>
        Without an <C>else</C>, an <C>if</C> has no value when its condition is false. So where its value is used, that
        is a compile error. The last line of a function with <C>-&gt;</C> counts too, even when the <C>if</C> ends in a{" "}
        <C>return</C>:
      </P>
      <Ex name="if/no-else.fails" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/04-control-flow.md" line={21} symbol="whose value is used needs an" label="spec 4.1 · an if as a value" />
        <SrcRef file="compiler/checker/src/branch_values.rs" line={18} symbol="fn check_else" label="the check" />
        <SrcRef file="tests/conformance/04-control-flow/an-if-whose-value-is-used-needs-else.kav" label="tested" />
      </div>
    </>
  ),
};

// ---------- If Let ----------

export const ifLetDoc: LessonDoc = {
  lead: "if let runs a block only when an optional value is there, and gives you the value inside.",
  simple: <>Like opening a parcel box that may be empty: if there is something inside, take it out and use it; if not, skip that part.</>,
  minutes: 3,
  before: ["basics/if-else"],
  body: (
    <>
      <Ex name="if/iflet" />
      <P>
        <C>ages[&quot;anna&quot;]</C> may find nothing, so its type is <C>Int?</C>: an <C>Int</C> or <C>none</C>.{" "}
        <C>if let age = …</C> runs the block only when there is a value, and inside it <C>age</C> is a plain{" "}
        <C>Int</C>.
      </P>
      <H2>Take the value apart</H2>
      <P>
        The value may be taken apart right there, as in a <C>const</C>: a tuple, a record or a list. Here the first
        pair, if there is one, gives two names:
      </P>
      <Ex name="if/iflet-apart" />
      <P>
        The pattern must fit every value of the type. One that may not match, such as one variant of a union, is
        refused: use <Link href="/docs/basics/match/">match</Link> for that:
      </P>
      <Ex name="if/iflet-variant.fails" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/04-control-flow.md" line={73} symbol="A pattern that fits every value of the type" label="spec 4.2 · if let" />
        <SrcRef file="tests/conformance/04-control-flow/if-let-takes-a-value-apart.kav" label="tested" />
        <SrcRef file="tests/conformance/04-control-flow/if-let-refuses-a-pattern-that-may-not-match.kav" label="refused patterns, tested" />
      </div>
      <Note>
        Optional values have their own page: <Link href="/docs/types/optionals/">Optionals</Link>.
      </Note>
    </>
  ),
};

// ---------- Match ----------

export const matchDoc: LessonDoc = {
  lead: "match compares a value against patterns, top to bottom, and runs the first that fits.",
  simple: <>Like a coin sorting machine: each coin rolls past the slots in order and drops into the first one it fits. A <C>match</C> does the same with a value, and makes sure every possible value has a slot.</>,
  minutes: 4,
  before: ["basics/if-else"],
  body: (
    <>
      <H2>Syntax</H2>
      <Syntax code={"match value {\n    pattern => result\n    pattern => result\n    _ => result      // anything else\n}"} />
      <H2>Example</H2>
      <Ex name="match/values" />
      <P>
        Like <C>if</C>, a <C>match</C> is a value. <C>_</C> matches anything, so it goes last.
      </P>
      <P>
        Arms are separated by a line end or a comma, so short arms fit on one line. A comma after the last arm is
        allowed too:
      </P>
      <Ex name="match/one-line" />
      <H2>Every case, or an error</H2>
      <P>A <C>match</C> must cover every possible value. Forget one, and the compiler names it:</P>
      <Ex name="match/missing.fails" />
      <H2>An arm that can never match</H2>
      <P>Arms are tried in order too. An arm after one that matches everything is dead code, and the compiler says so:</P>
      <Ex name="match/never-matches.warns" />
      <P>So is a value or a range that lies inside an earlier arm&apos;s range:</P>
      <Ex name="match/inside-range.warns" />
      <SrcRef file="tests/conformance/04-control-flow/an-arm-inside-an-earlier-range-never-matches.kav" label="tested" />
      <P>In the <Link href="/docs/tools/editor-setup/">editor</Link>, the quick fix &quot;Remove this arm&quot; takes out the arm&apos;s whole lines, comma included.</P>
      <H2>An arm that leaves</H2>
      <P>
        An arm may leave instead of giving a value: <C>return</C>, <C>fail</C>, <C>break</C> or <C>continue</C>. The{" "}
        <C>match</C> then has the value of the arm that was taken, and the code after it runs only when one that gives a
        value was:
      </P>
      <Ex name="match/leave" />
      <P>In a loop, <C>break</C> stops the loop and <C>continue</C> goes on to the next round:</P>
      <Ex name="match/leave-loop" />
      <P>200 stops the loop, so 7 is never added, and -3 is skipped: 5 + 10 is 15.</P>
      <H2>An arm that sets a variable</H2>
      <P>
        An arm may run an assignment, with <C>=</C>, <C>+=</C> or another of them, and needs no braces around it:
      </P>
      <Ex name="match/assign" />
      <P>
        Such an arm gives no value. So where the <C>match</C>&apos;s value is used, an arm like it is a compile error:
      </P>
      <Ex name="match/assign-value.fails" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/04-control-flow.md" label="spec 4.3 · match" />
        <SrcRef file="tests/conformance/04-control-flow/a-match-arm-may-leave.kav" label="an arm that leaves, tested" />
        <SrcRef file="tests/conformance/04-control-flow/a-match-arm-may-run-an-assignment.kav" label="an assignment, tested" />
        <SrcRef file="tests/conformance/04-control-flow/a-match-used-for-its-value-has-no-assignment.kav" label="no value, tested" />
      </div>
    </>
  ),
  tryIt: {
    task: <>Match a number from 1 to 3 to the words &quot;one&quot;, &quot;two&quot;, &quot;three&quot;, and &quot;many&quot; for anything else.</>,
    answer: <P>Four arms: <C>1 =&gt; &quot;one&quot;</C>, <C>2 =&gt; &quot;two&quot;</C>, <C>3 =&gt; &quot;three&quot;</C>, and <C>_ =&gt; &quot;many&quot;</C> last.</P>,
  },
};

export const matchValuesDoc: LessonDoc = {
  lead: "Match exact values: numbers, text, true and false.",
  simple: <>The simplest pattern is one exact value, like ordering from a menu by number: 1 means soup, 2 means rice. The value must be exactly that number, that text, or true or false.</>,
  minutes: 2,
  body: <Ex name="match/values" />,
};

export const patternsDoc: LessonDoc = {
  lead: "Patterns can be ranges, tuples, union variants, records, none, or _ for anything.",
  simple: <>A pattern can stand for a whole group of values, like a teacher&apos;s rule &quot;90 to 100 marks is an A&quot;. Other patterns look at the parts of a pair, or say &quot;anything at all&quot; with <C>_</C>.</>,
  minutes: 4,
  body: (
    <>
      <Ex name="match/patterns" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>90..=100</C> matches any number in the range.</li>
        <li><C>(0, y)</C> matches a pair whose first item is 0, and names the second <C>y</C>.</li>
        <li>A union variant matches its own case: <Link href="/docs/types/records/">records and unions</Link> show it.</li>
        <li><C>s: String</C> matches a member of an <Link href="/docs/types/unions/inline-unions/">inline union</Link> by its type, and <C>_: Int</C> without a name.</li>
      </ul>
      <P>A range is a pattern for every number type, fractions included: <C>0..10</C> matches 9.5 of a <C>Decimal</C>.</P>
      <Ex name="match/range-fractions" />
      <SrcRef file="tests/conformance/04-control-flow/a-range-pattern-takes-every-number-type.kav" label="tested" />
      <P>A range of characters works as a range of numbers does. Characters are ordered by their Unicode code points:</P>
      <Ex name="match/char-range" />
      <SrcRef file="tests/conformance/04-control-flow/a-range-of-characters-is-a-pattern.kav" label="tested" />
      <H2>Several patterns in one arm</H2>
      <P>
        Write <C>|</C> between patterns that lead to the same answer. The arm runs when any of them matches, and the
        first that does gives the names their values:
      </P>
      <Ex name="match/several-patterns" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>Every pattern of the arm binds the same names, each of one type. Write <C>_</C> for a part the arm doesn&apos;t need.</li>
        <li>A guard, <C>if …</C>, comes after the last pattern and counts for all of them.</li>
        <li><C>|</C> goes between whole patterns: <C>(1, x) | (2, x)</C>, not <C>(1 | 2, x)</C>. A name or <C>_</C> alone takes every value, so it goes in an arm of its own.</li>
      </ul>
      <Ex name="match/several-patterns-names.fails" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/04-control-flow.md" line={130} symbol="One arm may have several patterns" label="spec 4.3 · several patterns" />
        <SrcRef file="tests/conformance/04-control-flow/an-arm-may-have-several-patterns.kav" label="tested" />
        <SrcRef file="tests/conformance/04-control-flow/patterns-of-one-arm-bind-the-same-names.kav" label="same names, tested" />
      </div>
      <H2>Patterns on an optional</H2>
      <P>
        On an optional, a pattern such as a tuple&apos;s, a range or a record&apos;s matches a value that is there and
        fits it. A missing value needs an arm of its own, <C>none</C>:
      </P>
      <Ex name="match/optional-tuple" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/04-control-flow.md" line={168} symbol="Every other pattern on an optional" label="spec 4.3 · patterns on an optional" />
        <SrcRef file="tests/conformance/04-control-flow/a-pattern-on-an-optional-matches-a-present-value.kav" label="tested" />
        <SrcRef file="tests/conformance/04-control-flow/a-tuple-pattern-leaves-none-uncovered.kav" label="none needs its arm, tested" />
      </div>
      <H2>Variants inside variants</H2>
      <P>
        A pattern can look inside a variant&apos;s field. Two arms that differ in that field cover the variant when,
        between them, they cover the field&apos;s type. A <C>match</C> on an optional may list <C>none</C> and the
        variants of the value inside:
      </P>
      <Ex name="match/nested-variants" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>In <C>label</C>, the two <C>Box.Full</C> arms cover every <C>Shape</C>, so with <C>Box.Empty</C> the match covers every <C>Box</C>.</li>
        <li>In <C>describe</C>, <C>Shape.Circle(radius)</C> matches a present circle, and <C>none</C> a missing one.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="tests/conformance/04-control-flow/match-covers-nested-variants.kav" label="nested variants, tested" />
        <SrcRef file="tests/conformance/04-control-flow/match-on-an-optional-may-list-its-variants.kav" label="optionals, tested" />
      </div>
      <H2>Every mix of parts</H2>
      <P>
        To match two values at once, put them in a tuple. The arms cover it when, between them, they cover every mix
        of its parts. The same goes for a record&apos;s fields:
      </P>
      <Ex name="match/tuple-mix" />
      <P>Leave one mix out, and the compiler names it:</P>
      <Ex name="match/tuple-mix.fails" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="tests/conformance/04-control-flow/a-match-covers-tuples-between-its-arms.kav" label="every mix, tested" />
        <SrcRef file="tests/conformance/04-control-flow/a-match-names-the-tuple-it-misses.kav" label="the missing mix, tested" />
      </div>
      <H2>Fields by position or by name</H2>
      <P>
        A variant&apos;s fields are taken by position, <C>Shape.Rect(w, h)</C>, or by name with{" "}
        <C>field: pattern</C>, <C>Shape.Circle(radius: r)</C>. A bare name that is one of the fields&apos; names takes
        that field, wherever it stands, so <C>Shape.Rect(height)</C> binds the height:
      </P>
      <Ex name="match/field-names" />
      <P>
        One pattern uses one way. A field&apos;s name beside a name taken by place reads wrong, since{" "}
        <C>Shape.Rect(height, w)</C> would take the height twice, so it is a compile error. <C>_</C> is not a name, so{" "}
        <C>Shape.Rect(width, _)</C> is fine:
      </P>
      <Ex name="match/field-mix.fails" />
      <SrcRef file="docs/spec/04-control-flow.md" line={184} label="spec 4.3 · one way per pattern" />
      <H2>Records</H2>
      <P>
        A record is matched the way a variant is, with its type&apos;s name: <C>Customer(name, age)</C> names the
        fields it wants, and <C>Point(x: 0, y)</C> also checks one. Every <C>Customer</C> fits the shape, so the
        pattern matches unless a field inside it doesn&apos;t, or its guard fails:
      </P>
      <Ex name="match/record-pattern" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>Customer(name)</C> has no guard and no field to check, so it covers every <C>Customer</C>: no <C>_</C> is needed after it.</li>
        <li>A field left out is not looked at. <C>y: _</C> says the same out loud, and <C>x: right</C> gives a field another name.</li>
      </ul>
      <P>
        A record pattern works anywhere a pattern does: inside a variant&apos;s field, and on an optional, where it
        matches a present value and <C>none</C> the missing one:
      </P>
      <Ex name="match/record-pattern-nested" />
      <P>Another module&apos;s record is written with its module&apos;s name, as a variant of its union is:</P>
      <Files name="match/record-pattern-module" first={["src/main.kav", "src/orders.kav"]} />
      <P>Only the record&apos;s own fields can be named:</P>
      <Ex name="match/record-pattern-field.fails" />
      <P>And of another module&apos;s record, only the fields it may read. A private field stays private here too:</P>
      <Files name="match/record-pattern-private.fails" first={["src/main.kav", "src/accounts.kav"]} outcome="refused" />
      <P>A record pattern matches only values of its own type:</P>
      <Ex name="match/record-pattern-type.fails" />
      <P>An arm after one that covers the type can never run, and the compiler says so:</P>
      <Ex name="match/record-pattern-twice.warns" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/04-control-flow.md" label="spec 4.3 · a record pattern" />
        <SrcRef file="tests/conformance/04-control-flow/a-record-pattern-covers-its-type.kav" label="covers its type, tested" />
        <SrcRef file="tests/conformance/04-control-flow/a-record-pattern-tests-the-patterns-in-its-fields.kav" label="field patterns, tested" />
        <SrcRef file="tests/conformance/04-control-flow/a-record-pattern-works-inside-a-variant.kav" label="inside a variant, tested" />
        <SrcRef file="tests/conformance/04-control-flow/a-record-pattern-matches-a-present-optional.kav" label="optionals, tested" />
        <SrcRef file="tests/conformance/04-control-flow/a-record-pattern-names-another-modules-type/src/main.kav" label="another module, tested" />
        <SrcRef file="tests/conformance/04-control-flow/a-record-pattern-names-no-private-field/src/main.kav" label="private fields, tested" />
      </div>
    </>
  ),
};

export const guardsDoc: LessonDoc = {
  lead: "A guard, pattern if condition, adds a check to a pattern.",
  simple: <>A guard is an extra question on top of a pattern, like a doorman who first asks &quot;is this a ticket?&quot; and then &quot;is it for today?&quot;. Only when both answers are yes does that arm run.</>,
  minutes: 3,
  body: (
    <>
      <Ex name="match/guards" />
      <P>
        The square case is a <C>Rect</C> whose sides are equal. The plain <C>Rect</C> arm after it catches the
        rest, so every shape is still covered.
      </P>
    </>
  ),
};
