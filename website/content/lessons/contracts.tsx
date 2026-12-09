import Link from "next/link";
import { CodeBlock } from "@/components/code-block";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import { Terminal } from "@/components/terminal";
import type { LessonDoc } from "@/lib/chapter";
import { loadProject, loadProjectFiles } from "@/lib/samples";
import { Ex, Files, H2, Note, P } from "./parts";
import { specListAfter, specTables } from "@/lib/spec-tables";
import { Cell, ModuleTable, Table } from "./spec-table";

/** Spec 11.3's table of the values each type is tried with first. */
function generatedValues() {
  const t = specTables("11-testing/03-generated-values.md", "11.3").find((x) => x.header[0] === "Type");
  if (!t) throw new Error("spec 11.3: no Type table");
  return t;
}

const missed = loadProjectFiles("testing/missed");
const kept = loadProject("testing/keep", ["stats.kav", "tests/found/stats.kavf"]);
const dropped = loadProject("testing/dropped", ["runs.kav", "tests/found/runs.kavf"]);

// ---------- Contracts ----------

export const contractsDoc: LessonDoc = {
  lead: "A contract states in one line what a function needs and what it promises, and Kavach checks it.",
  simple: <>A contract is like the terms on a job order: what the customer must provide, and what the worker promises to deliver. Kavach checks that both sides keep their word.</>,
  minutes: 5,
  before: ["functions/signatures", "errors/panics"],
  body: (
    <>
      <Ex name="contracts/ensure" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>require</C>: what must be true when the function is called. If not, the caller has a bug.</li>
        <li><C>ensure</C>: what the function promises about its <C>result</C>.</li>
        <li><C>invariant</C>: what is always true of a type&apos;s values.</li>
        <li><C>example</C>: one real call and its answer.</li>
      </ul>
      <Note>
        When someone else, or an AI, writes the body, you review the contract: it is short, and Kavach checks that
        the body keeps it.
      </Note>
    </>
  ),
};

export const requireDoc: LessonDoc = {
  lead: "require states what callers must make true. A call that breaks it stops the program, naming the rule.",
  simple: <><C>require</C> is like the sign at a fair ride: &quot;you must be this tall&quot;. If a caller doesn&apos;t meet it, the program stops and names the rule, and sometimes Kavach spots it before the program even runs.</>,
  minutes: 3,
  body: (
    <>
      <Ex name="contracts/require.panics" />
      <P>
        In the terminal, the panic&apos;s next line says where: <C>at require.panics.kav:2</C>, the line of the{" "}
        <C>require</C>, in the form every panic uses. The page shows only the first line. Naming the call and the
        values involved below it (<C>in speed(distance, hours)</C>, <C>hours = 0.0</C>) is not built yet.
      </P>
      <H2>Found before it runs</H2>
      <P>
        When the compiler knows what a call passes (a literal, a <C>const</C> set to one, or a <C>let</C> set to one
        with nothing in between that may change it), and the <C>require</C> compares a parameter with a number, a call that would always break it is a compile error, with the contract
        and the value:
      </P>
      <Ex name="contracts/require-known.fails" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>half(10)</C> keeps the rule, so only the second call is refused.</li>
        <li>Decimals count too: <C>speed(120.0, -2.0)</C> against <C>require hours &gt; 0.0</C> is refused the same way. Whole numbers compare exactly; anything with a decimal compares as <C>Float</C>.</li>
        <li>A <C>require</C> with parts joined by <C>and</C> has each part checked, and the message names every value involved.</li>
        <li>A literal default that the call leaves out is a known argument too (below).{" "}<SrcRef file="tests/conformance/07-contracts/a-left-out-literal-default-is-a-known-argument.kav" label="tested" /></li>
        <li>A call through a function value is checked only while running, even when the value is known: <C>const f = half</C>, then <C>f(-4)</C>, compiles and panics.</li>
        <li>
          Standard-library contracts count too, even those that compare two parameters or call a check of the
          library&apos;s own, whenever every argument the <C>require</C> reads is known. When one is broken while the
          program runs, the panic names the line of the call.
        </li>
        <li>A value the compiler can&apos;t know, read from input or worked out in a loop as in <C>speed</C> above, is still checked when the program runs.</li>
      </ul>
      <P>
        A <C>for</C> over a range of known numbers passes its first and last values, when nothing in its body can leave
        early. The message names the first value that breaks the rule:
      </P>
      <Ex name="contracts/require-loop.fails" />
      <P>Here <C>half</C>&apos;s default, <C>-4</C>, breaks its <C>require</C>, so <C>half()</C> is refused:</P>
      <Ex name="contracts/require-default.fails" />
      <Ex name="contracts/require-std-two.fails" />
      <P>Whatever a standard <C>require</C> calls, even <C>all</C> over a list, it is checked while compiling when every argument it reads is known:</P>
      <Ex name="contracts/require-std-list.fails" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/07-contracts.md" line={214} label="spec 7.7 · the standard library" />
        <SrcRef file="tests/conformance/07-contracts/a-standard-library-require-is-checked-whatever-it-calls.kav" label="whatever it calls, tested" />
      </div>
      <H2>A contract only reads</H2>
      <P>
        A contract checks; it never changes anything. A check that changed what it checks would hide the change, so
        a call that changes a value, such as <C>pop</C>, is a compile error in <C>require</C>, <C>ensure</C> and{" "}
        <C>invariant</C>:
      </P>
      <Ex name="contracts/pure.fails" />
      <P>
        Nor may a contract use a capability. A function value could do anything the code that made it could, so a
        contract may call one only when its type says it uses nothing at all: <C>uses ()</C>, which rules out even
        the package&apos;s default capabilities:
      </P>
      <Ex name="contracts/fn-value-pure.fails" />
      <P>With <C>uses ()</C> in its type, the call is allowed, and a lambda that prints can&apos;t be given:</P>
      <Ex name="contracts/fn-value-pure" />
    </>
  ),
};

export const ensureDoc: LessonDoc = {
  lead: "ensure states what the function promises; result is the value it gives back.",
  simple: <><C>ensure</C> is like a guarantee card that comes with a product: it says what will be true of the answer the function gives back, and Kavach checks that the promise is kept.</>,
  minutes: 3,
  body: (
    <>
      <Ex name="contracts/ensure" />
      <P>
        <C>account.balance</C> in the <C>ensure</C> is the balance before the call: parameters are values and never
        change, so no special &quot;old value&quot; syntax is needed. An <C>ensure</C> is checked only when the
        function succeeds.
      </P>
      <H2>Found before it runs</H2>
      <P>
        When the function gives back a value the compiler knows, and an <C>ensure</C> that compares <C>result</C> with a
        number is false for it, that is a compile error. This holds for the end of the function, a branch at its end,
        or a <C>return</C>, even in a branch that may not run: whenever it runs, it panics.
      </P>
      <Ex name="contracts/ensure-known.fails" />
    </>
  ),
};

export const invariantDoc: LessonDoc = {
  lead: "invariant states what is always true of a type. A value that breaks it can't exist.",
  simple: <>An invariant is a rule that is always true for a kind of thing, like &quot;a bank balance never goes below zero&quot;. Kavach checks it every time such a value is made or changed.</>,
  minutes: 3,
  body: (
    <>
      <Ex name="contracts/invariant.panics" />
      <P>The invariant is checked every time an <C>Account</C> is made or changed: the first change is fine, the second would make the balance negative.</P>
      <P>
        Growing a list in a field is a change too. The invariant is checked after each <C>push</C>, so the third push
        here, which makes four items, is stopped:
      </P>
      <Ex name="contracts/invariant-push.panics" />
      <SrcRef file="tests/conformance/07-contracts/invariant-checked-when-a-field-list-grows.kav" label="tested" />
      <H2>Only the invariants a change reads</H2>
      <P>
        A change to one field checks again only the invariants that name that field, or <C>self</C>: the others still
        hold, as they did before the change. It holds on every path a change can take: a variable, an{" "}
        <C>inout</C> parameter, or a record inside another:
      </P>
      <Ex name="contracts/invariant-paths.panics" />
      <SrcRef file="tests/conformance/07-contracts/invariant-checked-on-every-path-of-a-change.kav" label="every path, tested" />
      <H2>Generic types</H2>
      <P>
        A <Link href="/docs/types/generics/">generic</Link> type&apos;s invariant is checked for each type the value is
        made with. <C>Range&lt;T&gt;</C> holds for numbers and for text alike:
      </P>
      <Ex name="contracts/generic-invariant.panics" />
      <P>It may read the type&apos;s number parameters too:</P>
      <Ex name="contracts/generic-invariant-size.panics" />
      <P>
        Under <C>try</C> it fails as any invariant does, with <C>invariant of `Range` failed: low &lt;= high</C>, and{" "}
        <C>json.decode</C> reports it as a problem in the text it reads.
      </P>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="tests/conformance/07-contracts/a-generic-type-checks-its-invariant.kav" label="generic types, tested" />
        <SrcRef file="tests/conformance/07-contracts/a-generic-invariant-reads-a-number-parameter.kav" label="number parameters, tested" />
        <SrcRef file="tests/conformance/07-contracts/a-generic-invariant-fails-under-try-and-in-decode.kav" label="under try and in decode, tested" />
      </div>
      <H2>Invariants that walk a collection</H2>
      <P>
        An invariant like <C>times.all(…)</C> reads every item, so each change costs a walk of the collection. In a
        loop, that walk happens every round, and the work grows with the square of the size. A change like that in a
        loop is a warning:
      </P>
      <Ex name="contracts/costly-invariant.warns" />
      <P>Build the collection first, then make the value once, so the invariant is checked once:</P>
      <Ex name="contracts/costly-invariant-built" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>The methods that read every item count: <C>all</C>, <C>any</C>, <C>sum</C>, <C>count</C>, <C>contains</C> and the like.</li>
        <li>An invariant that walks nothing, such as <C>n &gt;= 0</C>, gives no warning in a loop, and neither does one change outside a loop.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/07-contracts.md" label="spec 7.3 · invariants" />
        <SrcRef file="tests/conformance/07-contracts/a-costly-invariant-changed-in-a-loop-warns.kav" label="tested" />
      </div>
      <H2>When the data comes from outside</H2>
      <P>
        Data read from a file, a network or a device may break an invariant, and that is no bug in the program. Write{" "}
        <C>try</C> before making the value, and a broken invariant fails with an <C>InvariantError</C> instead of
        panicking. The caller decides what to do:
      </P>
      <Ex name="contracts/invariant-try" />
      <P>
        <C>catch</C> works on the value directly too. The error&apos;s text names the type and the invariant that
        doesn&apos;t hold:
      </P>
      <Ex name="contracts/invariant-catch" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>InvariantError</C> is built in, like <C>ParseError</C>: no import needed.</li>
        <li>Without <C>try</C> or <C>catch</C>, a broken invariant is still a panic.</li>
        <li>
          Only the value made right there is checked this way. A value made inside its fields still panics, so make
          each one with its own <C>try</C>:
        </li>
      </ul>
      <Ex name="contracts/invariant-in-fields.panics" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/07-contracts.md" label="spec 7.3 · a value whose invariant may not hold" />
        <SrcRef file="tests/conformance/07-contracts/try-makes-a-value-whose-invariant-may-not-hold.kav" label="tested" />
        <SrcRef file="tests/conformance/07-contracts/a-value-made-in-the-fields-still-panics.kav" label="fields still panic, tested" />
        <SrcRef file="compiler/checker/src/failures.rs" line={183} symbol="fn checked_construction" label="defined in the checker" />
      </div>
    </>
  ),
};

export const exampleDoc: LessonDoc = {
  lead: "example shows one real call and its expected result. kavach test runs every one.",
  simple: <>An <C>example</C> is like a worked example in a school book: one real question with its answer. But this book checks itself: if the answer stops being true, the tests fail.</>,
  minutes: 3,
  body: (
    <>
      <Ex name="testing/sub-contracts.test" />
      <P>
        An example is documentation that can&apos;t go out of date: editors show it on hover, and a wrong one fails
        the tests. Examples are left out of the program you ship. A method&apos;s examples are run too.
      </P>
      <P>
        A function whose example fails counts as failed in the summary, even when its generated cases pass, and the
        run fails. Here the example says <C>3</C>, but half of 4 is 2:
      </P>
      <Ex name="testing/example-fails.test" />
      <P>
        An example sees the clock the generated tests do: 2026-01-01 00:00 UTC, and frozen. So an example that reads
        the clock gives the same result on any day:
      </P>
      <Ex name="testing/example-clock.test" />
      <P>
        An example is a contract, so it must be pure: it can&apos;t read a file, open a window or use any other{" "}
        <Link href="/docs/agents/capabilities/">capability</Link>. The error points at the example, and the function
        itself stays pure, so other contracts may still call it:
      </P>
      <Ex name="contracts/example-uses.fails" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="tests/conformance/07-contracts/what-an-example-calls-is-not-in-its-functions-uses.kav" label="an example's capability, tested" />
        <SrcRef file="tests/conformance/07-contracts/wrong-method-example-fails-tests.kav" label="examples on methods, tested" />
        <SrcRef file="tests/conformance/07-contracts/examples-see-a-frozen-clock.kav" label="a frozen clock, tested" />
      </div>
    </>
  ),
};

export const checkedDoc: LessonDoc = {
  lead: "Every contract is checked today, in every build. A release build that keeps only public functions' contracts and every invariant is planned, not built yet.",
  simple: <>Kavach checks every contract, like a teacher checking every step of homework. A planned release build will keep only the checks on functions marked <C>pub</C>, and on every always-true rule.</>,
  minutes: 3,
  body: (
    <>
      <div className="overflow-x-auto">
        <table className="w-full border-collapse text-[15px]">
          <tbody>
            <tr className="border-b border-line"><td className="py-2 pr-4"><C>kavach run</C>, <C>kavach test</C>, debug builds</td><td className="py-2">every contract</td></tr>
            <tr className="border-b border-line"><td className="py-2 pr-4"><C>kavach build --release</C> (not built yet)</td><td className="py-2">contracts of <C>pub</C> functions, and every invariant</td></tr>
          </tbody>
        </table>
      </div>
      <P>
        The <C>[build.release]</C> section of <C>kavach.toml</C>, which will choose what a release build checks, is read
        today but changes nothing yet.
      </P>
      <P>A contract must only read values: it can&apos;t change anything or use a capability, so checking it never changes what the program does.</P>
      <div><SrcRef file="docs/spec/07-contracts.md" label="spec 7.4 · release settings" /></div>
    </>
  ),
};

// ---------- Testing ----------

export const testingDoc: LessonDoc = {
  lead: "kavach test tests every function from its types and contracts. Most code needs no test file at all.",
  simple: <>Testing means trying your code to find its mistakes. Kavach does much of this for you: from what your functions say they need and promise, it makes up many tries on its own.</>,
  minutes: 5,
  before: ["errors/contracts"],
  body: (
    <>
      <P>This file has no test in it. <C>kavach test</C> still finds its bug:</P>
      <Ex name="testing/sub-stats.test" />
      <P>
        It tried many lists, found the smallest one that crashes, <C>[]</C>, and suggests three fixes, each with
        when to choose it. In a project, the failing case is saved and replayed on every later run. This file is in
        no project, so the case is printed instead, ready to paste into an <C>example</C>.
      </P>
      <H2>A found case becomes an example</H2>
      <P>
        In a project (a folder with a <C>kavach.toml</C>), found cases are saved in the project&apos;s{" "}
        <C>tests/found/</C>, one file per module, each line one call. A file in no project saves nothing, so trying
        out a lone file leaves no files behind: <C>kavach test tools/fee.kav</C> prints{" "}
        <C>found case, not saved (no kavach.toml): …</C> under each failure instead. The files are
        generated: commit them, but never edit them. Once the bug is fixed, <C>kavach test --keep</C> turns each
        found case that now passes into an <C>example</C> on its function, so it becomes documentation:
      </P>
      <CodeBlock code={kept.files[0].code} file="stats.kav, after the fix" />
      <CodeBlock code={kept.files[1].code} file={kept.files[1].path} lang="text" />
      <Terminal session={kept.output ?? ""} />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>--keep</C> wrote <C>example average([]) == 0</C> into <C>stats.kav</C>, and the case left <C>tests/found/</C>.</li>
        <li>A case that still fails stays found, and <C>--keep</C> says why.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/11-testing/04-shrinking-and-found-cases.md" label="spec 11.4 · found cases" />
        <SrcRef file="tools/cli/tests/keep.rs" label="--keep, tested" />
        <SrcRef file="tools/cli/tests/keep.rs" line={67} symbol="a_lone_files_found_cases_are_shown_not_saved" label="a lone file saves nothing, tested" />
        <SrcRef file="compiler/interp/src/testing/mod.rs" line={331} symbol="not saved (no kavach.toml)" label="where the case is printed" />
      </div>
      <H2>A case that can&apos;t happen any more</H2>
      <P>
        Add an <C>invariant</C> to a type after a case was saved, and the case may hold a value no program can build
        now. It is no case any more, so the run takes it out of its file and says so:
      </P>
      <CodeBlock code={dropped.files[0].code} file="runs.kav" />
      <CodeBlock code={dropped.files[1].code} file={dropped.files[1].path} lang="text" />
      <Terminal session={dropped.output ?? ""} />
      <P>
        <C>Run(events: [], passed: false)</C> breaks <C>passed == events.is_empty()</C>, so the case was dropped and
        the run went on with the rest.
      </P>
      <SrcRef file="tools/cli/tests/project.rs" line={175} symbol="found_cases_that_break_an_invariant_are_dropped" label="dropped cases, tested" />
      <H2>What you write, what gets tested</H2>
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>Types and invariants: valid values of every type, edge cases first.</li>
        <li><C>require</C> and <C>ensure</C>: many inputs that meet the first, each result checked against the second.</li>
        <li><C>example</C> lines: run as written.</li>
        <li>Capabilities: replaced by fakes, so tests never touch the real world.</li>
      </ul>
      <H2>What nothing checks yet</H2>
      <P>
        Generated tests try every function, but without an <C>ensure</C> or an <C>example</C> they can only check that
        it doesn&apos;t crash, not that its answer is right. So after its results, <C>kavach test</C> says where a
        person should look first:
      </P>
      <Files name="testing/missed" first={["src/orders.kav", "src/billing/invoice.kav"]} terminal={false} />
      <Terminal session={missed.output ?? ""} />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><strong className="text-ink">Weakly tested</strong> lists each function with no <C>ensure</C> or <C>example</C>: <C>label</C> and <C>number</C>. A <C>require</C> limits the inputs but checks no answer, so it doesn&apos;t count.</li>
        <li><strong className="text-ink">Nothing checked by hand</strong> lists each module with no <C>example</C>, <C>ensure</C>, <C>invariant</C> or <C>test</C> at all, in the file or in its <Link href="/docs/errors/testing/test-blocks/">test file beside it</Link>. <C>orders.kav</C> has an <C>example</C>, so only <C>invoice.kav</C> is listed.</li>
        <li>An <C>example</C> line, or an <C>invoice.test.kav</C> beside it, takes a module off the list.</li>
      </ul>
    </>
  ),
  deeper: (
    <>
      <P>
        The values most likely to break code are tried first, then random ones. A sized or ranged integer gets only
        values it holds:
      </P>
      <Table header={generatedValues().header} rows={generatedValues().rows} wrapFirst />
      <P>
        A failing input is shrunk to the smallest one that still fails, and saved under <C>tests/found/</C>. A
        function with no contract and no example is still checked for panics, and listed as weakly tested, so a
        missing contract is a visible choice.
      </P>
    </>
  ),
};

export const fromTypesDoc: LessonDoc = {
  lead: "From a function's types and contracts alone, kavach test makes the inputs and checks the results.",
  simple: <>Like an inspector who reads the label on a machine, then feeds it many different inputs to see if it keeps its promises. You don&apos;t have to think up the inputs yourself.</>,
  minutes: 3,
  body: (
    <>
      <Ex name="testing/sub-contracts.test" />
      <P>Two hundred generated calls, each meeting the <C>require</C> and checked against the <C>ensure</C>, plus the example. The <C>seed</C> line, printed on its own before the generated tests&apos; results, lets anyone repeat the run exactly.</P>
      <P>
        Every function is tried this way, but never <C>main</C>: it is the program&apos;s start, not a function to
        test.
      </P>
      <H2>When no inputs are generated</H2>
      <P>Some functions get no generated arguments. The report lists each as <C>not generated</C>, with the reason:</P>
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        {specListAfter("11-testing/02-every-function-is-tested.md", "11.2", "Some functions get no generated arguments").map((item) => (
          <li key={item}><Cell text={item} /></li>
        ))}
      </ul>
      <P>When no generated input meets a function&apos;s <C>require</C>, its examples are what checks it, and the report says so:</P>
      <Ex name="testing/not-generated.test" />
      <H2>Generic functions</H2>
      <P>
        A <Link href="/docs/types/generics/">generic</Link> function, or a method of a generic type, is checked with
        built-in types put in for its type parameters. Each parameter takes the first two types that meet its bounds,
        and each filling is checked as a function of its own, named with its types:
      </P>
      <Ex name="testing/generic.test" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>The order is <C>Int</C>, <C>String</C>, <C>Float</C>, <C>Float32</C>, <C>Bool</C>, <C>Decimal</C>, <C>Char</C>. So no bound, or <C>Comparable</C>, gives <C>Int</C> and <C>String</C>; <C>Floating</C> gives <C>Float</C> and <C>Float32</C>; a bit operator&apos;s interface gives <C>Int</C> and <C>Bool</C>.</li>
        <li><C>Number</C>, or an arithmetic operator&apos;s interface, tries the floats first. A whole number&apos;s overflow comes with the type put in, not with the generic code, so an <C>Int</C> would report it as the code&apos;s bug. It takes <C>Int</C> only when the bounds need a whole number, as <C>T: Number, BitAnd</C> does.</li>
        <li>With an interface of your own, the built-in types the program <Link href="/docs/types/interfaces/">extends</Link> with it are put in.</li>
        <li>A found case is saved under the filling&apos;s name, <C>larger&lt;Int&gt;</C>; a method of a generic type is named with the type&apos;s, <C>Pair&lt;Int&gt;.sum</C>.</li>
      </ul>
      <H2>Too slow for the budget</H2>
      <P>
        A case that runs past its time budget without a panic is not a failure: the input may simply ask for much
        work. The report lists the function as too slow, with that input, and its generated cases stop there:
      </P>
      <Ex name="testing/too-slow.test" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>The budget is counted in work done, loop rounds and calls, not in seconds, so the same seed gives the same report on every machine.</li>
        <li>A case that asks for more memory than Kavach makes in one go, as a list of every number below the largest <C>Int</C>, is listed as <strong className="text-ink">too big for one go</strong> the same way.</li>
        <li>Every other panic is a failure, running out of stack too. Shrinking a failure stops at the first smaller input that is too slow or too big, and shows the smallest found until then.</li>
        <li>To test such a function on big inputs, give it a <C>require</C> that limits them, as <Link href="/docs/standard-library/tensors/making-tensors/">tensor.random</Link> does.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="tests/conformance/11-testing/generic-code-is-tested-with-built-in-types.kav" label="generic code, tested" />
        <SrcRef file="tests/conformance/11-testing/endless-loops-are-too-slow.kav" label="too slow, tested" />
      </div>
      <SrcRef file="docs/spec/11-testing/02-every-function-is-tested.md" label="spec 11.2 · every function is tested" />
    </>
  ),
};

export const ownValuesDoc: LessonDoc = {
  lead: "When the values kavach test makes up don't suit a type, the type makes its own: it implements Sample, and builds a value from a Gen.",
  simple: <>The test tool usually invents values by itself, like a cook trying random ingredients. For a type with a strict shape, such as an email address, you hand it a recipe instead, and it cooks many values from it.</>,
  minutes: 3,
  before: ["errors/testing/tests-from-types"],
  body: (
    <>
      <Ex name="testing/own-sample.test" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>Whenever <C>kavach test</C> needs an <C>Email</C>, it calls <C>sample</C> with a <C>Gen</C>, here 200 times for <C>domain</C>.</li>
        <li>A <C>Gen</C>&apos;s choices are seeded like the rest of the run, so the run can be repeated. It is not the <C>Random</C> capability, so <C>sample</C> needs no <C>uses</C>.</li>
        <li>A value from <C>sample</C> that breaks an <C>invariant</C> is not used, and <C>sample</C> is called again.</li>
        <li><C>sample</C> is tested like any function: its <C>ensure</C> is checked on every value it makes.</li>
      </ul>
      <ModuleTable file="07-test.md" number="14.7" first="Method" />
      <P><C>Sample</C> and <C>Gen</C>, like every standard type, need no <C>use</C>.</P>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/11-testing/03-generated-values.md" label="spec 11.3 · generated values" />
        <SrcRef file="docs/spec/14-standard-library/07-test.md" label="spec 14.7 · std.test" />
      </div>
    </>
  ),
};

export const fakesDoc: LessonDoc = {
  lead: "In a test, files, the network, the clock and your own capabilities are fakes: nothing real is touched.",
  simple: <>Like a flight simulator, where pilots practise without a real plane. In a test, files, the network and the clock are pretend copies, so nothing real is changed, and a test can even try a full disk.</>,
  minutes: 3,
  body: (
    <>
      <Ex name="testing/fake-fs.test" />
      <P>
        Each of the 200 cases gets an empty file system in memory. Some cases find the disk full, so the error path
        is tested too, without you writing it. The network fake answers with successes, timeouts and refusals; the
        clock starts at a fixed date, and <C>sleep</C>, <C>after</C> and each round of <C>every</C> move it on at
        once, taking no time.
      </P>
      <P>
        <C>Env</C> is a fake too: <C>env(name)</C> reads no real variable. Each name is decided the first time a case
        reads it: not set, so the call fails, or set to generated text (empty, a word, a number, a URL or{" "}
        <C>true</C>). It stays that way for the rest of the case, and is a secret, as a real one is.
      </P>
      <SrcRef file="tests/conformance/11-testing/env-fake-stays-the-same-in-a-case.kav" label="Env fake, tested" />
      <H2>What else each fake does</H2>
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>Fs</C>: the fake disk keeps the read-only and permission bits set on a file, which <C>info</C> reads back. <C>set_owner</C> fails with <C>Failed</C>, as on Windows, and <C>symlink</C> makes a link in memory that reads what its target holds.</li>
        <li><C>Net</C>: every <C>listen</C>, <C>bind</C> and <C>connect_quic</C> fails, so <C>net.free_port()</C> fails and <C>net.is_free(port)</C> gives <C>false</C>.</li>
        <li><C>Env</C>: <C>cli.args()</C> gives <C>[]</C>.</li>
        <li>Typing: <C>io.read_line()</C> and <C>io.read_hidden()</C> give <C>none</C> at once, as at the end of input, so a test never waits for a person.</li>
        <li><C>Clock</C>: the machine&apos;s time zone, <C>time.local_zone()</C>, is <C>UTC</C>, so a test gives the same answer on every machine.</li>
        <li><C>Keychain</C>: the system&apos;s secret store is in memory, empty at the start of each case.</li>
        <li><C>System</C>: the machine changes only as the test scripts it. The person&apos;s languages are <C>[&quot;en-US&quot;]</C> and their region <C>US</C>; the system&apos;s fonts are <C>Noto Sans</C> and <C>Noto Sans Mono</C> at 10 points.</li>
      </ul>
      <SrcRef file="docs/spec/11-testing/05-capabilities-are-faked.md" line={7} label="spec 11.5 · the fakes" />
      <P>
        Windows, input and the clipboard are fakes too, in a <C>test</C> block as well: see{" "}
        <Link href="/docs/errors/testing/test-blocks/#devices-are-always-fake">Devices are always fake</Link> and{" "}
        <Link href="/docs/errors/testing/windows-in-tests/">Windows in tests</Link>.
      </P>
    </>
  ),
};
