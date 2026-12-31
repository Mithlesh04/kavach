import Link from "next/link";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import type { LessonDoc } from "@/lib/chapter";
import { Ex, H2, Note, P } from "./parts";

const SPEC = "docs/spec/01-basics/08-operators.md";

// ---------- The pipe ----------

export const pipeDoc: LessonDoc = {
  lead: "x |> f(b) is the call f(x, b). It writes a chain of calls in the order the work is done.",
  simple: <>Some work goes through steps: trim the name, then shorten it, then print it. Written as calls, the last step comes first: <C>print(shorten(trim(name)))</C>. The pipe writes the steps in the order they happen, like a recipe.</>,
  minutes: 4,
  before: ["basics/operators"],
  body: (
    <>
      <P>
        The value on the left of <C>|&gt;</C> becomes the first argument of the call on its right, before the
        arguments in its parentheses. Each <C>|&gt;</C> goes on from the result of the one before:
      </P>
      <Ex name="operators/pipe" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>add(1, 2) |&gt; times(by: 5)</C> is <C>times(add(1, 2), by: 5)</C>.</li>
        <li>A line that starts with <C>|&gt;</C> goes on from the line before, so a long chain can be one step a line.</li>
        <li>It is that call in every way: the same checks, the same errors, the same order of work, and the same speed.</li>
      </ul>
      <P>It reads well where data goes through steps:</P>
      <Ex name="operators/pipe-steps" />
      <H2>What may follow it</H2>
      <P>
        A call, always with its parentheses: a function, one from a module (<C>|&gt; math.sqrt()</C>), a method of
        another value (<C>|&gt; cart.add()</C> is <C>cart.add(x)</C>), a type that makes or converts a value
        (<C>|&gt; String()</C>), or a function with type arguments (<C>|&gt; json.decode&lt;User&gt;()</C>). A name
        alone is an error that says what to write:
      </P>
      <Ex name="operators/pipe-name-alone.fails" />
      <P>
        A method of the value itself is called with <C>.</C>, as always: <C>&quot; a &quot;.trim()</C>, not{" "}
        <C>&quot; a &quot; |&gt; .trim()</C>. Only the first argument is filled. To pass the value as another one,
        name it in the call, or call the function as usual.
      </P>
      <H2>Errors along the way</H2>
      <P>
        <Link href="/docs/errors/try/">try</Link> goes before the call that can fail. A{" "}
        <Link href="/docs/errors/catch/">catch</Link> at the end takes the failure of the whole chain:
      </P>
      <Ex name="operators/pipe-try" />
      <H2>Precedence</H2>
      <P>
        Every operator but <C>catch</C> binds tighter than <C>|&gt;</C>, so what stands before it is one value:{" "}
        <C>a ?? b |&gt; f()</C> is <C>f(a ?? b)</C>. An operator after the call could be read two ways, so it is
        an error that asks for parentheses:
      </P>
      <Ex name="operators/pipe-then-plus.fails" />
      <Note>
        <C>|</C> alone is still the bitwise or. Where <C>x | f()</C> can&apos;t be one, as <C>x</C> is no whole
        number, the error says to write <C>x |&gt; f()</C>.
      </Note>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={SPEC} line={214} label="spec 1.8 · the pipe" />
        <SrcRef file="docs/decisions/0332-pipe-operator.md" label="decision 0332" />
      </div>
    </>
  ),
  quiz: [
    {
      type: "choice",
      prompt: <>What does <C>3 |&gt; times(by: 4)</C> mean?</>,
      options: ["The call times(3, by: 4)", "The call times(by: 4, 3)", "3 multiplied by times(by: 4)"],
      answer: 0,
      explain: "The value before |> becomes the call's first argument, before the ones in its parentheses.",
    },
  ],
};
