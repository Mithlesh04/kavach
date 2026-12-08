import Link from "next/link";
import { SrcRef } from "@/components/src-ref";
import type { LessonDoc } from "@/lib/chapter";
import { Ex, P } from "./parts";

// ---------- Any Number of Parameters ----------
//
// Spec 3.13: a function may have any number of parameters, and a call may
// pass any number of arguments. How deep calls go is the stack's size,
// and going past it is a panic that names the function (3.8, 5.6).

const SPEC = "docs/spec/03-functions.md";
const list = "m-0 flex list-disc flex-col gap-1.5 pl-5";

export const manyParamsDoc: LessonDoc = {
  lead: "A function may have as many parameters as it needs, and a call may pass as many arguments. The language sets no maximum.",
  simple: <>A form can have as many boxes as the job needs. Kavach doesn&apos;t stop you at some number of boxes; it only asks that each box is filled with the right kind of answer.</>,
  minutes: 2,
  before: ["functions/functions", "functions/named-arguments"],
  body: (
    <>
      <P>
        Nine parameters work like two. With this many, <Link href="/docs/functions/named-arguments/">named arguments</Link>{" "}
        keep a call readable: each value says which parameter it fills.
      </P>
      <Ex name="functions/many-params" />
      <ul className={list}>
        <li>No count is too many for the language: the conformance tests pass 64 parameters of mixed types, by position and by name.</li>
        <li>Every argument is still checked before the program runs: one argument too many, a missing one, or one of the wrong type is an error.</li>
        <li>
          How <em>deep</em> calls may go is the stack&apos;s size. Going past it is a panic that names the function, never
          a crash: see <Link href="/docs/functions/recursion/">Recursion</Link>.
        </li>
      </ul>
      <P>
        A long list of parameters is often a record waiting to be named. When several values always travel together,{" "}
        <Link href="/docs/types/records/">a record</Link> gives them one name and one place to add the next.
      </P>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={SPEC} label="spec 3.13 · no limit on parameters and arguments" />
        <SrcRef file="tests/conformance/03-functions/sixty-four-parameters-arrive-in-place.kav" label="test · 64 parameters" />
      </div>
    </>
  ),
};
