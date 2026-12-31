import Link from "next/link";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import type { LessonDoc } from "@/lib/chapter";
import { Ex, H2, P, Syntax } from "./parts";

// ---------- Lambdas ----------

export const lambdasDoc: LessonDoc = {
  lead: "A lambda is a small function without a name, written where it is used: x => x * 2.",
  simple: <>A lambda is a small, nameless function written right where you need it, like a sticky note with one instruction on it: &quot;double it&quot;.</>,
  minutes: 4,
  before: ["functions/functions"],
  body: (
    <>
      <Ex name="functions/sub-lambda" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>x =&gt; x * 2</C> takes <C>x</C> and gives <C>x * 2</C>. Its types come from where it is used.</li>
        <li>Lambdas shine as arguments: <C>prices.map(p =&gt; p + 10)</C> adds 10 to every price.</li>
        <li>A lambda keeps a copy of the outside values it uses: changing <C>limit</C> later doesn&apos;t change <C>over</C>.</li>
        <li>It keeps nothing else: a lambda that uses no outside value holds none, so storing it in a <C>Shared</C> made beside it makes no cycle.</li>
        <li>A lambda has no contracts. To give it a <C>require</C>, name the function.</li>
      </ul>
      <P>When nothing decides a parameter&apos;s type and the body needs it, write it, in parentheses:</P>
      <Ex name="functions/lambda-type-unknown.fails" />
      <P>
        Because it is a copy, a lambda that changes an outside variable changes only its own copy. Other languages
        would print 2 here; Kavach prints 0, and warns where it happens:
      </P>
      <Ex name="functions/lambda-copy.warns" />
      <P>
        A change to the copy, with <C>=</C>, <C>+=</C> or a method that changes a value (<C>push</C>, <C>pop</C>,{" "}
        <C>add</C>, <C>remove</C>), lasts only for that call: each call starts again from the copy taken when the lambda was
        made. So each sum below is just its own item, each call&apos;s log is <C>[0]</C> and one item, and the real{" "}
        <C>total</C> and <C>log</C> never change:
      </P>
      <Ex name="functions/lambda-change.warns" />
      <P>To count from inside, give the new value back from the lambda, or share it on purpose with <C>Shared</C>.</P>
      <P>A native build does the same: a lambda that pops an outside list pops its own copy, and the list outside keeps every item.</P>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="tests/conformance/03-functions/a-lambda-popping-a-captured-list-changes-its-copy.kav" label="pop, tested" />
      </div>
      <H2>try inside a lambda</H2>
      <P>
        A <C>try</C> or <C>fail</C> inside a lambda belongs to the lambda: it ends that call of the lambda with the
        error, so the lambda is a function that can fail. The error never jumps out of the function the lambda was
        written in, since the lambda may be called long after that function has returned.
      </P>
      <Ex name="functions/lambda-try" />
      <P>
        Each call of <C>doubled</C> is a call that can fail, so it gets a <C>catch</C>. Given to a method such as{" "}
        <C>map</C>, such a lambda makes the <C>map</C> call the one that can fail:{" "}
        <Link href="/docs/errors/try/">try</Link> shows how.
      </P>
      <P>A call that can fail, written in a lambda with no <C>try</C>, is an error that says where the error would go:</P>
      <Ex name="functions/lambda-no-try.fails" />
      <H2>return inside a lambda</H2>
      <P>
        A <C>return</C> inside a lambda belongs to the lambda too: it ends that call of the lambda with its value, as
        in Rust, Swift and JavaScript, and the function the lambda was written in goes on:
      </P>
      <Ex name="functions/lambda-return" />
      <P>
        The <C>return</C> gives the lambda&apos;s result type, and the last value must fit it, as a value fits where it
        goes. After a <C>return none</C>, a last value of type <C>Int</C> fills an <C>Int?</C>, so the lambda gives{" "}
        <C>Int?</C>:
      </P>
      <Ex name="functions/lambda-return-none" />
      <P>A last value that doesn&apos;t fit is an error that names both types:</P>
      <Ex name="functions/lambda-return-type.fails" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="tests/conformance/03-functions/a-lambdas-return-is-its-own.kav" label="tested" />
        <SrcRef file="tests/conformance/03-functions/a-lambdas-return-matches-its-value.kav" label="its type, tested" />
        <SrcRef file="tests/conformance/02-types/a-value-fills-an-optional-in-a-lambda-and-a-key.kav" label="fills an optional, tested" />
      </div>
    </>
  ),
};

export const writingLambdaDoc: LessonDoc = {
  lead: "One parameter: x => …. Several: (a, b) => …. A longer body goes in braces.",
  simple: <>On the left of the arrow are the values the note receives; on the right, what to do with them. Longer instructions go between braces.</>,
  minutes: 2,
  body: (
    <>
      <Syntax code={"x => x * 2\n(a, b) => a + b\nmsg => {\n    debug(msg)\n    msg.len()\n}"} />
      <Ex name="functions/sub-lambda" />
      <P>
        A lambda&apos;s parameter types come from where it is used. Where nothing says, or to make them clear, write
        them in brackets, as in a function:
      </P>
      <Ex name="functions/lambda-typed" />
      <SrcRef file="docs/spec/03-functions.md" label="spec 3.3 · lambdas" />
    </>
  ),
};

export const dotDoc: LessonDoc = {
  lead: "In an argument, .something is short for a lambda over one value: .upper() means x => x.upper().",
  simple: <><C>.upper()</C> is a shorter way to say &quot;take each one and make it upper case&quot;, for when the instruction is that simple.</>,
  minutes: 3,
  body: (
    <>
      <Ex name="functions/dot" />
      <P>
        <C>.paid</C> reads the <C>paid</C> field of each order, and <C>.len() &gt; 4</C> asks of each name whether
        it is longer than 4. No parameter to name, nothing to misread.
      </P>
    </>
  ),
};
