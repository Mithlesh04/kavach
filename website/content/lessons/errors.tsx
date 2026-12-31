import Link from "next/link";
import { CodeBlock } from "@/components/code-block";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import { Terminal } from "@/components/terminal";
import type { LessonDoc } from "@/lib/chapter";
import { loadProject } from "@/lib/samples";
import { Ex, H2, Note, P, Syntax } from "./parts";

const mainFields = loadProject("errors/main-fields", ["src/main.kav"]);

// ---------- Errors ----------

export const errorsDoc: LessonDoc = {
  lead: "A function that can fail says so with ! after its result type, and every caller must deal with it. There are no exceptions.",
  simple: <>Some jobs can fail, like a delivery when nobody is home. In Kavach, a function that can fail says so on its label, and whoever calls it must plan for that, so a failure never comes as a surprise.</>,
  minutes: 6,
  before: ["functions/functions", "types/unions"],
  body: (
    <>
      <H2>Syntax</H2>
      <Syntax code={"fn name(…) -> Result ! ErrorType {\n    fail ErrorType.SomeError    // stop and give back an error\n}"} />
      <H2>Example</H2>
      <Ex name="errors/declare" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>! AgeError</C> says <C>parse_age</C> gives an <C>Int</C>, or fails with an <C>AgeError</C>.</li>
        <li><C>fail AgeError.Empty</C> stops the function and gives back that error. A variant is always written with its union&apos;s name.</li>
        <li>An error type is an ordinary union: each variant is one way to fail, and can carry details.</li>
      </ul>
      <P>
        An error is always a value. <C>none</C> says that nothing failed, so <C>fail</C> doesn&apos;t take a value that
        may be <C>none</C>, and an error type can&apos;t be optional (<C>! Int?</C>):
      </P>
      <Ex name="errors/never-none.fails" />
      <P>Check it first, and fail only when there is a problem:</P>
      <Ex name="errors/never-none" />
      <SrcRef file="tests/conformance/05-errors/an-error-is-never-none.kav" label="tested" />
      <P>The caller can&apos;t forget. Using the result as if nothing could go wrong is refused:</P>
      <Ex name="errors/unhandled.fails" />
      <Note>
        Three ways to deal with an error, each on its own page: pass it on with <Link href="/docs/errors/try/">try</Link>,
        handle it with <Link href="/docs/errors/catch/">catch</Link>, or treat each case with{" "}
        <Link href="/docs/errors/matching-errors/">match</Link>.
      </Note>
    </>
  ),
  tryIt: {
    task: <>Write <C>fn half(n: Int) -&gt; Int ! String</C> that fails with a message for odd numbers.</>,
    answer: <Ex name="safety/sub-default" />,
  },
  deeper: (
    <>
      <P>
        Exceptions make failure invisible where a function is called: any line might throw, so every line is
        suspect, and the real flow of the program lives in your head. Kavach puts failure in the type: a call that
        can fail doesn&apos;t compile until the code says what happens then.
      </P>
      <P>
        Panics still exist, but only for bugs, such as a broken index or an overflow, and they stop the program at
        an exact line instead of letting it carry on wrong. An error travels back as a second return value that the
        compiler passes along for you, not through stack-unwinding machinery.
      </P>
    </>
  ),
};

// ---------- try ----------

export const tryDoc: LessonDoc = {
  lead: "try passes an error on to your own caller: if the call fails, your function fails with the same error.",
  simple: <><C>try</C> is like passing a problem up to your manager: if this step fails, you stop and hand the same problem to whoever asked you to do the job.</>,
  minutes: 4,
  before: ["errors/errors"],
  body: (
    <>
      <Ex name="errors/try" />
      <P>
        <C>total_age</C> calls <C>parse_age</C> twice. Each <C>try</C> means: if this fails, stop here and give the
        error to my caller. The happy path reads straight down, with no checks in between.
      </P>
      <Note>
        <C>try</C> only works in a function that can fail with that error itself: here, both are{" "}
        <C>! AgeError</C>.
      </Note>
      <H2>The type says when it is needed</H2>
      <P>
        A call whose type has a <C>!</C> always needs <C>try</C> or <C>catch</C>, even when the compiler has already
        checked what you gave it. <C>regex.new</C> gives <C>Regex ! RegexError</C>, so it needs one whatever the
        pattern. <C>Int(&quot;2&quot;)</C> doesn&apos;t: the compiler reads that number itself.
      </P>
      <Ex name="errors/checked-pattern" />
      <P>Left out, it is refused:</P>
      <Ex name="errors/checked-pattern.fails" />
      <P>
        <C>try</C> is for one call, not for a block of them as in Java or JavaScript: each call that can fail has its
        own <C>try</C> or <C>catch</C>.
      </P>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/05-errors.md" line={63} symbol="Which calls need `try` or `catch`?" label="spec 5.2 · the type decides" />
        <SrcRef file="tests/conformance/05-errors/a-call-checked-while-compiling-needs-try.kav" label="tested" />
      </div>
      <H2>Methods that take a function that can fail</H2>
      <P>
        A built-in method that takes a function (<C>map</C>, <C>filter</C>, <C>sum</C>, <C>sort_by</C>,{" "}
        <C>parallel_map</C>, <C>Shared.update</C>, …) passes that function&apos;s error on. Given a function that can fail, the call can
        fail with its error, and the method stops at the first one:
      </P>
      <Ex name="errors/methods-pass-on" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>The <C>map</C> call is the one that can fail, so it is the one marked, with <C>try</C> or <C>catch</C>.</li>
        <li>A lambda that handles the error inside, as in the <C>sum</C>, can&apos;t fail, and neither can the call.</li>
        <li><C>Shared.update</C> given a function that fails leaves the shared value as it was.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/05-errors.md" label="spec 5.2 · try" />
        <SrcRef file="tests/conformance/05-errors/built-in-methods-pass-a-functions-error-on.kav" label="tested" />
      </div>
    </>
  ),
};

// ---------- catch ----------

export const catchDoc: LessonDoc = {
  lead: "catch handles an error on the spot: give a value to use instead, or run code with the error.",
  simple: <><C>catch</C> deals with a problem right where it happens, like using a spare key when you lose yours: use a value to fall back on, or do something about the error.</>,
  minutes: 4,
  before: ["errors/errors"],
  body: (
    <>
      <H2>A value to use instead</H2>
      <Ex name="safety/sub-default" />
      <H2>Code that sees the error</H2>
      <Ex name="safety/sub-handle" />
      <H2>Skip and carry on</H2>
      <P>A handler can also leave: <C>continue</C> skips to the next round of a loop, <C>return</C> leaves the function.</P>
      <Ex name="errors/skip" />
      <P>After a call that gives nothing, such as one that only saves a file, the handler gives nothing either.</P>
      <H2>No value instead</H2>
      <P>
        A handler that gives <C>none</C> turns the error into a missing value, so the whole is an{" "}
        <Link href="/docs/types/optionals/">optional</Link>:
      </P>
      <Ex name="errors/catch-none" />
      <P>So does a handler where only some branches give <C>none</C>:</P>
      <Ex name="errors/catch-some-none" />
      <H2>A second try</H2>
      <P>
        Try one thing, then the next, then a value that always works. Write them in a row: each <C>catch</C> handles
        the error of the call just before it. <C>a() catch b() catch c</C> tries <C>a</C>; if it fails, <C>b</C>; if
        that fails too, the value is <C>c</C>:
      </P>
      <Ex name="errors/catch-chain" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>The spare is read only when the main one fails.</li>
        <li>Each error can have a name of its own, as <C>e</C> and <C>e2</C> here.</li>
        <li>The row may be as long as you like, and every part gives a value of the same type, or leaves with <C>return</C>, <C>fail</C> or <C>continue</C>.</li>
      </ul>
      <P>A last part that can fail needs a <C>catch</C> too, or the error would go nowhere:</P>
      <Ex name="errors/catch-chain.fails" />
      <P>A row also works after <C>_ =&gt;</C>. Here both reads fail, so the age is 18:</P>
      <Ex name="errors/catch-again" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/05-errors.md" line={85} symbol="More about handlers" label="spec 5.3 · more about handlers" />
        <SrcRef file="tests/conformance/05-errors/a-catch-that-gives-none-is-an-optional.kav" label="none, tested" />
        <SrcRef file="tests/conformance/05-errors/catch-groups-to-the-right.kav" label="catch in a row, tested" />
        <SrcRef file="docs/decisions/0307-catch-groups-to-the-right.md" label="decision 0307 · why" />
      </div>
      <H2>Only the call&apos;s own error</H2>
      <P>
        A call&apos;s <C>catch</C> handles that call&apos;s own error, never one raised while its arguments are worked
        out. A <C>try</C> in an argument leaves the function, as it would with no <C>catch</C> around the call:
      </P>
      <Ex name="errors/catch-own-error" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>e</C> is a <C>LookupError</C>: <C>8</C> is parsed, then not found, and the <C>catch</C> handles that.</li>
        <li><C>x</C> can&apos;t be parsed, so <C>try</C> leaves <C>find</C> with the <C>ParseError</C>, and its caller handles it.</li>
      </ul>
      <SrcRef file="tests/conformance/05-errors/a-calls-catch-handles-only-its-own-error.kav" label="tested" />
    </>
  ),
};

// ---------- Matching Errors ----------

export const matchErrorsDoc: LessonDoc = {
  lead: "match on a call that can fail: ok(value) for success, err(…) for each kind of error.",
  simple: <>Like a help desk with a different answer for each kind of problem: one reply when all went well, and one for each way it could go wrong. Kavach checks that no kind is left without an answer.</>,
  minutes: 4,
  before: ["errors/errors", "basics/match"],
  body: (
    <>
      <Ex name="errors/match" />
      <P>
        Each error variant gets its own message, with its details taken apart. As with every <C>match</C>, leaving a
        case out is a compile error, so a new kind of error can&apos;t slip through unhandled.
      </P>
    </>
  ),
};

// ---------- The Error Catch-all ----------

export const errorCatchAllDoc: LessonDoc = {
  lead: "! Error accepts any error. Use it in scripts and in main, where you just want to stop with a message.",
  simple: <><C>! Error</C> is like one bin for every kind of problem. It suits small scripts, where you just want to stop and say what went wrong. A library should name its errors, so callers know what to expect.</>,
  minutes: 3,
  before: ["errors/try"],
  body: (
    <>
      <Ex name="errors/main-error" />
      <P>
        If any <C>try</C> in <C>main</C> fails, the program prints <C>error:</C> and the message to standard error,
        and exits with code 1. <C>Error(&quot;…&quot;)</C> makes an error that is only a message:
      </P>
      <Ex name="safety/sub-message" />
      <P><C>fail</C> takes a value of any type here: text, or a record of your own.</P>
      <Ex name="errors/fail-any" />
      <P>
        An error with fields is printed as <C>print</C> shows it, with each field&apos;s name and value. That is
        why fields help: the message says which file was missing.
      </P>
      <CodeBlock code={mainFields.files[0].code} file="src/main.kav" />
      <Terminal session={mainFields.output ?? ""} />
      <Note>
        A caller can still ask which error an <C>Error</C> holds, with <C>match e {"{"} FsError.NotFound(p) =&gt; …, _ =&gt; … {"}"}</C>:
        see <Link href="/docs/errors/kinds-of-errors/">Kinds of Errors</Link>. In a library, name your errors
        (<C>! AgeError</C>), so callers know exactly what can go wrong.
      </Note>
    </>
  ),
};

// ---------- Adding Context ----------

export const contextDoc: LessonDoc = {
  lead: "context adds a short note to an error that try passes on, so the message says what was being done.",
  simple: <>Like adding a note to a problem as you pass it on: &quot;this happened while loading settings&quot;. The original problem stays inside, and the message now also says what you were doing.</>,
  minutes: 3,
  before: ["errors/try"],
  body: (
    <>
      <Ex name="errors/context" />
      <P>
        The message becomes <C>loading settings: not a number: 80a</C>. The original error is kept inside, so a
        caller can still <C>match</C> on it, whatever context was added:
      </P>
      <Ex name="errors/match-error-context" />
      <P>
        So the name in a <C>catch</C> has both. Printed or put in text, the error shows its context. Used as a value of
        its own type, it is the original error:
      </P>
      <Ex name="errors/context-value" />
      <SrcRef file="tests/conformance/05-errors/an-errors-name-holds-the-original-error.kav" label="tested" />
      <P>
        The note is any <C>String</C>: text in quotes, text with values in it such as <C>{"`reading {path}`"}</C>, or a call.
        It is worked out only when the call fails. A <C>try</C> takes one <C>context</C>; a caller that passes the error on
        can add its own.
      </P>
      <SrcRef file="docs/spec/05-errors.md" line={291} symbol="5.7 Adding context" label="spec 5.7 · adding context" />
    </>
  ),
};
