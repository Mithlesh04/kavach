import Link from "next/link";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import type { LessonDoc } from "@/lib/chapter";
import { Ex, H2, Note, P } from "./parts";
import { Table } from "./spec-table";

// ---------- Optionals ----------

export const optionalsDoc: LessonDoc = {
  lead: "There is no null. A value that may be missing has a type ending in ?, and you must say what happens when it is.",
  simple: <>Sometimes a value may simply not be there, like a parcel that may or may not have arrived. Kavach marks such values with <C>?</C> and makes you decide what to do when one is missing, so an empty box never surprises you.</>,
  minutes: 5,
  before: ["types/records", "basics/if-let"],
  body: (
    <>
      <Ex name="types/optionals-basic" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>User?</C> is a <C>User</C> or <C>none</C>.</li>
        <li><C>?.</C> reads through: <C>found?.name</C> is the name, or <C>none</C> when there is no user.</li>
        <li><C>??</C> gives a value to use instead of <C>none</C>.</li>
        <li><C>if let</C> runs a block only when the value is there.</li>
      </ul>
      <Note>
        Using an optional as if it were surely there is a compile error. The &quot;null pointer exception&quot; of
        other languages can&apos;t happen.
      </Note>
    </>
  ),
};

export const optionalWhatDoc: LessonDoc = {
  lead: "T? means a T or none. Lookups that can find nothing give one.",
  simple: <><C>T?</C> is like a box that holds one thing or is empty. Looking up a name in a phone book gives such a box, because the name may not be listed.</>,
  minutes: 3,
  body: (
    <>
      <Ex name="types/optionals-lookups" />
      <P>Using the value without saying what to do when it is missing is refused:</P>
      <Ex name="types/optionals-must-check.fails" />
      <H2>A value where an optional is wanted</H2>
      <P>
        A <C>T</C> can be used wherever a <C>T?</C> is wanted: in a variable, as a lambda&apos;s result, and as the value
        of a <C>Shared&lt;T?&gt;</C>:
      </P>
      <Ex name="types/optional-fill" />
      <P>
        A <C>Shared&lt;Node&gt;</C> that is already made can&apos;t be stored where a <C>Shared&lt;Node?&gt;</C> is wanted.
        Every copy of a <C>Shared</C> sees one value, and through the new type, <C>none</C> could be put in it. Make it
        with the optional type from the start:
      </P>
      <Ex name="types/optional-fill-shared.fails" />
      <H2>An optional function</H2>
      <P>
        A function can be optional too, such as a button that may have nothing to do when pressed. Write the function
        type in parentheses, then the <C>?</C>: <C>(fn() -&gt; Int)?</C>. A named function, a lambda or <C>none</C>{" "}
        fits it:
      </P>
      <Ex name="types/optional-fn" />
      <P>
        Without the parentheses, <C>fn() -&gt; Int?</C> is something else: a function that is always there and gives
        an <C>Int?</C>. Messages show the two types the way you write them:
      </P>
      <Ex name="types/optional-fn-parens.fails" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/02-types/07-optionals.md" line={17} label="spec 2.7 · optional function types" />
        <SrcRef file="compiler/parser/src/types.rs" line={110} label="the parentheses, parsed" />
        <SrcRef file="compiler/checker/src/show.rs" line={13} label="shown in messages" />
        <SrcRef file="tests/conformance/02-types/a-function-fits-an-optional-function-type.kav" label="tested" />
        <SrcRef file="tests/conformance/02-types/an-optional-function-type-is-shown-in-parentheses.kav" label="messages, tested" />
      </div>
    </>
  ),
};

export const optionalReadDoc: LessonDoc = {
  lead: "Read an optional with ?? for a default, ?. to read through, or if let to act only when it is there.",
  simple: <>Three ways to open a box that might be empty: use a spare when it is empty (<C>??</C>), look inside only if something is there (<C>?.</C>), or do a job only when it is full (<C>if let</C>).</>,
  minutes: 3,
  body: (
    <>
      <Ex name="types/optionals-basic" />
      <P>
        There is also <C>.unwrap()</C>: the value, or a panic when it is <C>none</C>. Outside <C>test</C> blocks and{" "}
        <C>example</C> clauses it gets a warning, because the panic would say nothing of why:
      </P>
      <Ex name="types/unwrap.warns" />
      <Note>
        Handle <C>none</C> with <C>??</C>, <C>?.</C>, <C>if let</C> or <C>match</C>, or say why it can&apos;t happen
        with <C>?? panic(&quot;…&quot;)</C>. And on a value the compiler already knows is <C>none</C>,{" "}
        <C>.unwrap()</C> won&apos;t even compile: see <Link href="/docs/errors/kinds-of-errors/">Kinds of Errors</Link>.
      </Note>
      <H2>?? with an optional on the right</H2>
      <P>
        <C>a ?? b</C> with a <C>T</C> on the right gives a <C>T</C>. With a <C>T?</C> on the right it gives a{" "}
        <C>T?</C>: the first of the two that holds a value, and <C>none</C> only when both are. So <C>??</C> chains,
        and only a plain value at the end makes the whole a plain value:
      </P>
      <Ex name="types/optionals-chain" />
      <SrcRef file="tests/conformance/02-types/a-default-that-may-be-missing-gives-an-optional.kav" label="tested" />
      <H2>A check with no if let: any</H2>
      <P>
        <C>opt.any(test)</C> is <C>true</C> when there is a value and the test holds for it, and <C>false</C> for{" "}
        <C>none</C>:
      </P>
      <Ex name="types/optional-any" />
      <H2>?? and leave</H2>
      <P>
        When there is nothing useful to do without the value, leave. The right side of <C>??</C> may be{" "}
        <C>return</C>, <C>return value</C>, <C>break</C>, <C>continue</C> or <C>fail</C>. The whole is then a plain{" "}
        <C>T</C>, and the lines after it run only when there is one:
      </P>
      <Ex name="types/optionals-leave" />
      <Table
        header={["Written", "When the value is none", "Example", "Result"]}
        rows={[
          ["`a ?? return`", "Leaves the function, with a value or without one", "`greet(none)`", "prints nothing"],
          ["`a ?? fail E`", "The function fails with the error", "`double(ages, \"omar\") catch 0`", "`0`"],
          ["`a ?? continue`", "Goes on with the loop's next turn", "the total of `3`, `none` and `4`", "`7`"],
          ["`a ?? break`", "Leaves the loop", "`price ?? break`", "the loop ends"],
          ["`a ?? panic(\"…\")`", "Stops the program", "`name ?? panic(\"no name\")`", "a panic that says why"],
        ]}
      />
      <P>
        Each means what it means on a line of its own. Inside a <Link href="/docs/functions/lambdas/">lambda</Link>,{" "}
        <C>return</C> leaves the lambda. A <Link href="/docs/errors/catch/">catch</Link> may leave in the same ways.
      </P>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/02-types/07-optionals.md" label="spec 2.7 · leaving after ??" />
        <SrcRef file="docs/decisions/0281-leaving-after-a-default.md" label="decision 0281" />
        <SrcRef file="tests/conformance/02-types/a-default-may-return.kav" label="return, tested" />
        <SrcRef file="tests/conformance/02-types/a-default-may-fail.kav" label="fail, tested" />
        <SrcRef file="tests/conformance/02-types/a-default-may-break-or-continue.kav" label="break and continue, tested" />
      </div>
      <H2>Optionals don&apos;t nest</H2>
      <P>
        A <C>T??</C> is a <C>T?</C>. So reading an optional field through an optional value gives one <C>none</C>, not
        two: <C>e?.time</C>, where <C>time</C> is an <C>Int?</C>, is an <C>Int?</C>. It is <C>none</C> when there is
        no event, and when the event has no time:
      </P>
      <Ex name="types/optionals-flat" />
      <SrcRef file="tests/conformance/02-types/optionals-do-not-nest.kav" label="tested" />
      <H2>?. calls methods too</H2>
      <P>
        <C>x?.m(a)</C> is <C>none</C> when <C>x</C> is, and otherwise <C>x</C>&apos;s value&apos;s <C>m(a)</C>. The
        arguments aren&apos;t worked out when <C>x</C> is <C>none</C>. A chain reads into nested dicts:
      </P>
      <Ex name="types/optionals-method" />
      <SrcRef file="tests/conformance/02-types/question-dot-calls-methods.kav" label="tested" />
      <H2>One ?. for the whole chain</H2>
      <P>
        <C>?.</C> covers everything after it in the chain. In <C>user?.name.upper().len()</C>, all that follows{" "}
        <C>?.</C> runs on the user inside, and the whole is one optional. An index and a tuple&apos;s field belong to
        the chain too. Write <C>?.</C> again only where the next value may be missing as well, as <C>order</C> below:
      </P>
      <Ex name="types/optionals-whole-chain" />
      <P>
        A <C>?.</C> on a value that is never missing is a compile error, and the message shows the chain to write. Here{" "}
        <C>trim()</C> always gives a <C>String</C>, so the second <C>?.</C> has nothing to check:
      </P>
      <Ex name="types/optionals-extra-chain.fails" />
      <P>An operator such as <C>??</C>, <C>with</C> and <C>.unwrap()</C> end the chain: they work on the optional it gives.</P>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/decisions/0285-question-dot-covers-its-chain.md" label="decision 0285" />
        <SrcRef file="tests/conformance/02-types/question-dot-covers-the-rest-of-its-chain.kav" label="the whole chain, tested" />
        <SrcRef file="tests/conformance/02-types/unwrap-ends-a-question-dot-chain.kav" label="unwrap ends it, tested" />
        <SrcRef file="tests/conformance/02-types/a-question-dot-on-a-value-never-missing-is-an-error.kav" label="a ?. too many, tested" />
      </div>
      <H2>On a line of its own</H2>
      <P>
        On a line of its own, <C>x?.m(a)</C> calls <C>m</C> when <C>x</C> holds a value and does nothing when it is{" "}
        <C>none</C>. Handy for something that may be switched off, such as a logger:
      </P>
      <Ex name="types/optional-call-line" />
      <P>
        A method that changes its value (<C>push</C>, <C>insert</C>, <C>pop</C>, <C>add</C>, <C>remove</C>) can&apos;t go through{" "}
        <C>?.</C>, nor further along its chain. It would change a copy of what is inside, not the value itself, so it is refused:
      </P>
      <Ex name="types/optional-push.fails" />
      <P>Test first, then change the value where it is:</P>
      <Ex name="types/optional-push-test" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="tests/conformance/02-types/an-optional-call-on-its-own-line-runs.kav" label="on its own line, tested" />
        <SrcRef file="tests/conformance/02-types/an-optional-call-cannot-change-the-value-inside.kav" label="no change through ?., tested" />
      </div>
    </>
  ),
};
