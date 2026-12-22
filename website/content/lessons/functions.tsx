import Link from "next/link";
import { Explainer } from "@/components/explain/explainer";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import type { LessonDoc } from "@/lib/chapter";
import { Ex, H2, Note, P, Syntax } from "./parts";

// ---------- Functions ----------

export const functionsDoc: LessonDoc = {
  lead: "A function is a named block of code. Write it once, then run it as often as you like by calling its name.",
  simple: <>A function is like a recipe: write the steps once, give them a name, and follow them whenever you need the dish, as often as you like.</>,
  minutes: 5,
  before: ["basics/variables", "basics/if-else"],
  body: (
    <>
      <H2>Syntax</H2>
      <Syntax code={"fn name(parameter: Type) -> ResultType {\n    // the last line is the result\n}"} />
      <H2>Example</H2>
      <Ex name="functions/sub-last" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>fn</C> starts a function, then its name and its parameters in brackets.</li>
        <li><C>-&gt; String</C> says what the function gives back.</li>
        <li>The last line of the body is the result. There is no <C>return</C> to forget.</li>
      </ul>
      <Note>
        Parameters and the result always have their types written. Reading the first line of a function tells you
        everything it takes and gives.
      </Note>
    </>
  ),
  tryIt: {
    task: <>Write <C>fn square(n: Int) -&gt; Int</C> that gives <C>n</C> times <C>n</C>, and print <C>square(9)</C>.</>,
    answer: <P>The body is one line, <C>n * n</C>: being the last line, it is the result. <C>square(9)</C> is <C>81</C>.</P>,
  },
  quiz: [
    {
      type: "type-output",
      prompt: <>What does this print?</>,
      code: 'fn add(a: Int, b: Int) -> Int {\n    a + b\n}\n\nprint(add(2, 3))',
      answer: "5",
      explain: "The last line, a + b, is the result.",
    },
  ],
};

export const declaringDoc: LessonDoc = {
  lead: "fn name() { … } declares a function; name() calls it.",
  simple: <>Declaring a function is writing the recipe down and giving it a name. Calling it is cooking from it: you say its name, and its steps run.</>,
  minutes: 2,
  body: (
    <>
      <Ex name="functions/declare" />
      <P>
        A function with no <C>-&gt;</C> gives nothing back: it is called for what it does, here printing. It can be
        written above or below the code that calls it.
      </P>
      <P>So its last line can&apos;t be a value. One there is a mistake, and the message says what to write if a result was meant:</P>
      <Ex name="functions/no-arrow-value.fails" />
      <H2>No function inside a function</H2>
      <P>A <C>fn</C> goes at the top of a file, or in a type as a method. Inside another function&apos;s body it is refused:</P>
      <Ex name="functions/fn-in-fn.fails" />
      <P>For a small helper used in one place, keep a <Link href="/docs/functions/lambdas/">lambda</Link> in a <C>const</C>:</P>
      <Ex name="functions/fn-in-fn-lambda" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/03-functions.md" line={15} symbol="A function is declared at the top of a file" label="spec 3.1 · where a function goes" />
        <SrcRef file="tests/conformance/03-functions/a-fn-cant-be-declared-inside-a-function.kav" label="tested" />
      </div>
      <H2>One function per name</H2>
      <P>
        Two functions can&apos;t share a name: Kavach has no overloading. The error says what to do instead:
      </P>
      <Ex name="functions/no-overloading.fails" />
      <P>
        Give the two different names, or give one function a{" "}
        <Link href="/docs/functions/named-arguments/default-values/">default argument</Link>, a{" "}
        <Link href="/docs/types/unions/">union</Link> or a <Link href="/docs/types/generics/">generic type</Link>. Then
        the name alone says which one a call runs:
      </P>
      <Ex name="functions/no-overloading-names" />
      <SrcRef file="tests/conformance/01-basics/no-overloading.kav" label="tested" />
    </>
  ),
};

export const parametersDoc: LessonDoc = {
  lead: "Parameters are the values a function takes, each with a name and a type.",
  simple: <>Parameters are the ingredients a recipe asks for. Each one has a name and says what kind of thing it must be, so nobody puts sugar where the salt goes.</>,
  minutes: 3,
  body: (
    <>
      <Ex name="functions/params" />
      <P>A parameter is like a <C>const</C>: the function can&apos;t change it. Trying to is refused, with the fix:</P>
      <Ex name="functions/param-const.fails" />
      <H2>A parameter nobody reads</H2>
      <P>A parameter the function never reads gets a warning, as an unused variable does. The program still runs:</P>
      <Ex name="functions/param-unused.warns" />
      <P>Remove it, or start its name with <C>_</C> if it must stay, for callers that already pass it:</P>
      <Ex name="functions/param-underscore" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>A read inside a lambda in the body counts, and so does a read in a <C>require</C> or <C>ensure</C>: the contract is checked at every call.</li>
        <li>
          No warning where something else fixes the signature: a method that implements an interface, a capability or
          an operator; a function used as a value anywhere, including a tag&apos;s <C>check</C> and <C>param</C>;{" "}
          <C>main</C>; an agent&apos;s <C>on</C> handler; a <C>gpu fn</C>; and an <C>extern</C> function.
        </li>
        <li>A lambda&apos;s parameters get no warning.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/01-basics/04-variables.md" label="spec 1.4" />
        <SrcRef file="tests/conformance/01-basics/unused-parameters-warn.kav" label="tested" />
        <SrcRef file="tests/conformance/01-basics/underscore-parameters-are-unused-on-purpose.kav" label="_ names, tested" />
        <SrcRef file="tests/conformance/01-basics/a-parameter-read-in-a-lambda-is-used.kav" label="read in a lambda, tested" />
        <SrcRef file="tests/conformance/01-basics/a-parameter-read-in-a-contract-is-used.kav" label="read in a contract, tested" />
        <SrcRef file="tests/conformance/01-basics/interface-methods-keep-unused-parameters.kav" label="interface methods, tested" />
        <SrcRef file="tests/conformance/01-basics/a-function-used-as-a-value-keeps-unused-parameters.kav" label="functions as values, tested" />
      </div>
    </>
  ),
};

export const returningDoc: LessonDoc = {
  lead: "The last line is the result; return leaves early with a result.",
  simple: <>A function can hand something back when it is done, like a machine that takes coins and gives you a ticket. The last line is what it gives back.</>,
  minutes: 3,
  body: (
    <>
      <Ex name="functions/sub-early" />
      <P>
        <C>return</C> is for leaving early, as for the invalid score here. A function without <C>-&gt;</C>{" "}
        can&apos;t end with a value, because it would be thrown away; the compiler says what to add:
      </P>
      <Ex name="functions/no-arrow.fails" />
      <H2>Every way to the end gives a value</H2>
      <P>
        A function with <C>-&gt;</C> must give its result whichever way its code goes. Each branch at its end gives a
        value, or leaves with <C>return</C>, <C>fail</C> or <C>panic</C>. A branch that ends with a <C>const</C> gives
        none:
      </P>
      <Ex name="functions/branch-no-value.fails" />
      <P>
        An endless loop with no <C>break</C> out of it, <C>while true</C> or <C>for i in 0..infinity</C>, never reaches
        the end, so nothing is needed after it:
      </P>
      <Ex name="functions/endless-return" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/04-control-flow.md" line={29} symbol="The same holds for every path to the end of a function" label="spec 4.1 · every path" />
        <SrcRef file="compiler/checker/src/branch_values.rs" line={57} symbol="fn check_branch_end" label="the check" />
        <SrcRef file="tests/conformance/04-control-flow/a-branch-that-ends-without-its-value-is-refused.kav" label="a branch, tested" />
        <SrcRef file="tests/conformance/04-control-flow/an-endless-loop-may-end-a-function.kav" label="an endless loop, tested" />
      </div>
      <H2>What the machine does</H2>
      <P>
        A call hands its arguments over in registers, inside the CPU, and the result comes back the same way. The
        stack in RAM keeps where to go back to. The compiler copies most small functions into their callers, so
        no call is made at all; this one returns from inside a loop, so its call is real. Step through it:
      </P>
      <Explainer id="call" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="compiler/backend/cranelift/src/abi.rs" line={46} symbol="make_signature" />
        <SrcRef file="compiler/backend/cranelift/src/stack.rs" line={28} symbol="check_stack" />
        <SrcRef file="compiler/passes/src/inline.rs" line={419} symbol="has_return" />
      </div>
    </>
  ),
};

// ---------- Named Arguments ----------

export const namedDoc: LessonDoc = {
  lead: "Any argument can be passed by its name, and a parameter can have a default value.",
  simple: <>Instead of remembering which value goes first, you can say what each one is for, like filling in a form with labelled boxes. Some boxes come already filled in.</>,
  minutes: 3,
  before: ["functions/functions"],
  body: (
    <>
      <Ex name="functions/sub-named" />
      <P>
        <C>greeting</C> has a default, so a call may leave it out. Naming an argument says what it means at the
        place of the call: <C>greet(&quot;Anna&quot;, greeting: &quot;Bonjour&quot;)</C>.
      </P>
    </>
  ),
};

export const namedArgsDoc: LessonDoc = {
  lead: "Name the arguments, and their order no longer matters.",
  simple: <>Saying <C>price: 40, count: 3</C> is like labelling boxes before you hand them over: the function knows which is which, in any order.</>,
  minutes: 2,
  body: (
    <>
      <Ex name="functions/named-order" />
      <P>
        Arguments given by position come first; named ones follow, in any order. They are worked out in the order
        you write them (<Link href="/docs/functions/evaluation-order/">evaluation order</Link>).
      </P>
    </>
  ),
};

export const defaultsDoc: LessonDoc = {
  lead: "A parameter with = value may be left out of a call, and then takes that value.",
  simple: <>A default is the usual choice, filled in for you, like a coffee shop that adds milk unless you ask for it black.</>,
  minutes: 2,
  body: (
    <>
      <Ex name="functions/sub-named" />
      <P>A default may read the parameters before it. Here a missing height makes a square:</P>
      <Ex name="functions/default-earlier" />
      <SrcRef file="tests/conformance/03-functions/a-default-may-read-earlier-parameters.kav" label="tested" />
      <H2>A default before a parameter without one</H2>
      <P>
        A parameter without a default may come after one with a default. A call then names it, or passes every
        parameter before it:
      </P>
      <Ex name="functions/default-first" />
      <P>Given by position alone, the first value goes to the first parameter, so <C>n</C> is missing:</P>
      <Ex name="functions/default-first.fails" />
      <SrcRef file="docs/spec/03-functions.md" label="spec 3.2 · default values" />
    </>
  ),
};

// ---------- Using Results ----------

export const resultsDoc: LessonDoc = {
  lead: "A result must be used. To throw one away on purpose, write const _ = …",
  simple: <>If you ask a question, you should listen to the answer. When a function gives something back, Kavach makes you use it, so a forgotten answer can&apos;t hide a mistake.</>,
  minutes: 3,
  body: (
    <>
      <Ex name="functions/sub-unused.fails" />
      <P>
        A forgotten result is a common bug: making an updated copy of a value and never using it. When you really
        don&apos;t need the result, say so:
      </P>
      <Ex name="functions/discard" />
      <P>
        A few methods are called for the change they make, and what they give back is an extra. Their result may be left
        unused: a list&apos;s <C>pop</C>, <C>remove</C> and <C>remove_many</C>, and the <C>update</C> of a{" "}
        <Link href="/docs/memory/shared-state/">Shared</Link>:
      </P>
      <Ex name="functions/unused-ok" />
      <P>A method such as <C>filter</C> changes nothing: it gives a new list. So leaving its result unused is always a mistake:</P>
      <Ex name="functions/unused-copy.fails" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/03-functions.md" line={215} symbol="The exceptions are methods called for the change they make" label="spec 3.7 · the exceptions" />
        <SrcRef file="tests/conformance/03-functions/what-a-list-method-takes-out-may-be-left-unused.kav" label="tested" />
      </div>
    </>
  ),
};

// ---------- Functions as Values ----------

export const fnValuesDoc: LessonDoc = {
  lead: "A function is a value: store it in a variable, or pass it to another function.",
  simple: <>A function can be handed around like any other thing: kept in a variable, or given to another function that decides when to use it, like handing a recipe to a friend.</>,
  minutes: 5,
  before: ["functions/lambdas"],
  body: (
    <>
      <Ex name="functions/values" />
      <P>
        <C>fn(Int, Int) -&gt; Int</C> is the type of a function that takes two <C>Int</C>s and gives one.{" "}
        <C>apply_twice</C> takes such a function as its parameter <C>f</C> and calls it.
      </P>
      <P>
        Only a function can be called. A value of another type is refused, even when it hides a function of the same
        name, as the constant <C>total</C> hides the function here:
      </P>
      <Ex name="functions/call-not-function.fails" />
      <P>
        A function value takes its arguments by position only. Its type, <C>fn(Int, Int) -&gt; Int</C>, has no
        parameter names, so names in the call are refused, even when the function it holds has them:
      </P>
      <Ex name="functions/value-by-position.fails" />
      <H2>Functions in a collection</H2>
      <P>
        A function goes in a list or a dict like any value. A dict from names to functions picks what to do by a name,
        as for commands or a calculator&apos;s keys:
      </P>
      <Ex name="functions/in-collections" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>{"{\"add\": add}"}</C> stores the function <C>add</C> itself, not a call: no brackets after its name.</li>
        <li>Named functions and lambdas mix, when they take and give the same types. Here the dict is a <C>{"{String: fn(Int, Int) -> Int}"}</C>, worked out from its values.</li>
        <li><C>steps[0](10, 5)</C> takes the first function from the list and calls it.</li>
        <li>A dict gives an optional, as the name may be missing, so <C>if let f = ops[&quot;mul&quot;]</C> calls it only when it is there.</li>
      </ul>
      <P>
        Functions can sit deeper too, next to records, dicts and lists: see{" "}
        <Link href="/docs/collections/nested-and-mixed-collections/">Nested and Mixed Collections</Link>.
      </P>
      <H2>Functions of different types together</H2>
      <P>
        A dict holds one type of value, so functions that take or give different types can&apos;t share one:
      </P>
      <Ex name="functions/mixed-dict.fails" />
      <P>
        When the names are fixed, put the functions in a <Link href="/docs/types/records/">record</Link>. Each field
        has its own function type, and a call reads like a method:
      </P>
      <Ex name="functions/mixed-record" />
      <P>
        When the names come from data, make a <Link href="/docs/types/unions/">union</Link> with one variant per
        shape of function, keep a dict of it, and <C>match</C> to call each the right way:
      </P>
      <Ex name="functions/mixed-union" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/03-functions.md" label="spec 3.4 · functions of different types together" />
        <SrcRef file="tests/conformance/03-functions/functions-of-different-types-go-in-a-record-or-a-union.kav" label="record or union, tested" />
        <SrcRef file="tests/conformance/03-functions/a-dict-of-functions-has-one-type.kav" label="one type, tested" />
      </div>
      <H2>Functions that can fail</H2>
      <P>
        A function type says what its functions can fail with, and what they may use, in the order of a signature:{" "}
        <C>fn(NewOrder) -&gt; Order ! ShopError uses Db</C>. Several capabilities go in parentheses:{" "}
        <C>uses (Net, Db)</C>.
      </P>
      <Ex name="functions/fn-errors" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>handle</C> takes any function that can fail. Its error type <C>E</C> is a type parameter, so <C>handle</C> fails with <C>place</C>&apos;s own <C>ShopError</C>, and the <C>match</C> on it must cover every case.</li>
        <li>Calling a function value that can fail is a call that can fail: <C>try</C>, <C>catch</C> or <C>match</C>, as for any other call.</li>
        <li>A function that can&apos;t fail fits any function type, with <C>!</C> or without.</li>
        <li>With <C>uses</C>, a function value may use only what its type lists; without it, the type sets no limit. See <Link href="/docs/agents/capabilities/pure-functions/">Pure Functions</Link>.</li>
      </ul>
      <P>
        In a return type, the <C>!</C> and <C>uses</C> after a function type belong to that type, as it is read first.
        So <C>-&gt; fn(Int) -&gt; Int uses Clock</C> returns a function that may use <C>Clock</C>, and says nothing about
        the function that returns it. The message says so:
      </P>
      <Ex name="functions/returned-uses.fails" />
      <P>Brackets put them on the function itself:</P>
      <Ex name="functions/returned-uses" />
      <P>A function that can fail doesn&apos;t fit a type without <C>!</C>, since its error would be lost:</P>
      <Ex name="functions/fn-errors.fails" />
      <P>
        A method can take a function that can fail too, call it, and handle its error. Here <C>using</C> gives the
        connection back whether <C>work</C> succeeds or fails, then passes the error on with <C>fail e</C>:
      </P>
      <Ex name="functions/method-fn-errors" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/03-functions.md" label="spec 3.4 · function types" />
        <SrcRef file="tests/conformance/03-functions/function-types-say-their-errors.kav" label="tested" />
        <SrcRef file="tests/conformance/03-functions/methods-take-functions-that-can-fail.kav" label="in a method, tested" />
        <SrcRef file="docs/decisions/0085-function-types-with-errors-and-uses.md" label="decision 0085" />
      </div>
      <H2>Any number of values</H2>
      <P>
        There are no rest parameters, such as <C>...args</C> in JavaScript or <C>*args</C> in Python. A function that
        takes any number of values takes a list, and a call puts them in brackets:
      </P>
      <Ex name="functions/many-values" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>An empty list is fine: <C>total([])</C> is 0.</li>
        <li>A list you already have passes on as it is. There is no spread operator to learn, such as <C>...list</C> or <C>*list</C>.</li>
        <li>The parameter is like any other, so it mixes with named arguments and defaults without extra rules. Rust, Zig and Haskell do the same.</li>
      </ul>
      <P>Values without the brackets are refused:</P>
      <Ex name="functions/many-values.fails" />
    </>
  ),
};

// ---------- Recursion ----------

export const recursionDoc: LessonDoc = {
  lead: "A function may call itself, as long as each call gets closer to a case that stops.",
  simple: <>A function that calls itself works like a set of nesting dolls: open one, and there is a smaller one inside, until you reach the smallest, which has nothing inside.</>,
  minutes: 4,
  before: ["functions/functions"],
  body: (
    <>
      <Ex name="functions/factorial" />
      <P>
        <C>factorial(5)</C> is <C>5 * factorial(4)</C>, and so on down to <C>factorial(1)</C>, which is just{" "}
        <C>1</C>: the case that stops.
      </P>
      <H2>What the machine does</H2>
      <P>
        Each real call gets its own <strong>frame</strong> on the stack, a block of memory in RAM, and gives it back
        when it returns. The compiler copies a small recursive function into itself first, so native code makes far
        fewer calls than the code shows; the interpreter makes every one. Step through <C>factorial(10)</C> on one
        core of the CPU:
      </P>
      <Explainer id="factorial" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="compiler/passes/src/inline.rs" line={47} symbol="RECURSION_LEVELS" />
        <SrcRef file="compiler/backend/cranelift/src/stack.rs" line={28} symbol="check_stack" />
        <SrcRef file="compiler/backend/cranelift/src/abi.rs" line={46} symbol="make_signature" />
        <SrcRef file="compiler/backend/llvm/src/calls.rs" line={62} symbol="notail" />
      </div>
      <H2>Too deep</H2>
      <P>Each call waits for the next, and the waiting calls take room. Far too many stop the program, cleanly:</P>
      <Ex name="functions/deep.panics" />
      <H2>How deep it can go</H2>
      <P>
        Each call that waits keeps its parameters and values on the stack, a block of memory that holds the calls
        still running. How many fit depends on where the program runs:
      </P>
      <div className="overflow-x-auto">
        <table className="w-full border-collapse text-[15px]">
          <thead>
            <tr className="border-b border-line text-left text-soft">
              <th className="py-2 pr-4 font-bold">Where it runs</th>
              <th className="py-2 pr-4 font-bold">Stack</th>
              <th className="py-2 font-bold">Deepest recursion</th>
            </tr>
          </thead>
          <tbody>
            {[
              ["kavach run (the interpreter)", "256 MB, of which it keeps 32 MB in hand to report the overflow", "tens of thousands of small calls, about 33,000 in a release build of kavach: measured as calls use the stack, not counted, so bigger calls go less deep"],
              ["Native code: kavach build, kavach run --native", "512 MB for the program", "about 13 million calls of a small function like depth above (measured with kavach run --native), about 36 bytes each; fewer when each call holds more values"],
              ["Each task, from spawn", "512 MB each, of address space: memory is used only as calls need it", "the same as native code"],
              ["A library called from another language (kavach build --lib)", "256 KB below the caller", "a few thousand small calls: the caller's own stack is unknown, often 1 MB, so a deep recursion stops well before it"],
              ["A gpu fn", "none", "no recursion at all: it is a compile error"],
            ].map(([where, stack, deepest]) => (
              <tr key={where} className="border-b border-line align-top">
                <td className="py-2 pr-4 text-ink">{where}</td>
                <td className="py-2 pr-4 text-muted">{stack}</td>
                <td className="py-2 text-muted">{deepest}</td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
      <P>
        Past the limit, the program stops with the panic above: never a crash or corrupted memory.
      </P>
      <Note>For a long repetition, a <Link href="/docs/basics/for-loop/">for</Link> or <Link href="/docs/basics/while-loop/">while</Link> loop is the right tool.</Note>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="compiler/interp/src/stack.rs" line={20} symbol="STACK_USE" />
        <SrcRef file="compiler/interp/src/lib.rs" line={194} symbol="STACK_SIZE" />
        <SrcRef file="runtime/native/src/lib.rs" line={161} symbol="STACK_SIZE" />
        <SrcRef file="runtime/native/src/lib_calls.rs" line={25} symbol="LIB_STACK" />
      </div>
    </>
  ),
};

// ---------- Signatures ----------

export const signatureDoc: LessonDoc = {
  lead: "A function's first lines say what it takes, gives, may fail with, may touch, and promises.",
  simple: <>A function&apos;s first lines are like the label on a medicine box: what goes in, what comes out, what can go wrong, and what it may touch, all before you open it.</>,
  minutes: 4,
  before: ["functions/functions"],
  body: (
    <>
      <Ex name="functions/signature" />
      <P>
        Between the result type and the body, a function can state more, always in this order: the errors it can
        give (<C>!</C>), the capabilities it uses (<C>uses</C>), what callers must ensure (<C>require</C>), what it
        promises (<C>ensure</C>), and examples (<C>example</C>). Each has its own part of the course.
      </P>
      <Note>
        Reading only the signature tells a reviewer what a function does, without reading its body. That matters
        when someone else, or an AI, wrote the body.
      </Note>
    </>
  ),
};
