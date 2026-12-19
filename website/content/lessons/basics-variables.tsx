import Link from "next/link";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import type { LessonDoc } from "@/lib/chapter";
import { OpTable } from "./operator-tables";
import { Ex, H2, Note, P } from "./parts";

// ---------- Variables ----------

// The naming rules of spec 1.4 and 1.5; the samples below the table show the main ones run or refused.
const naming: [string, React.ReactNode, React.ReactNode][] = [
  ["Letters, digits and _", <C key="a">player_2</C>, <C key="b">player-2</C>],
  ["Can't start with a digit", <C key="a">place_2nd</C>, <C key="b">2nd_place</C>],
  ["Any script", <C key="a">名前</C>, <span key="b" className="text-muted">mixing scripts in one name (a warning)</span>],
  ["snake_case for values", <C key="a">total_price</C>, <C key="b">totalPrice</C>],
  ["Not a keyword", <C key="a">matched</C>, <C key="b">match</C>],
  ["Any length", <span key="a" className="text-muted"><C>i</C>, or a name of hundreds of characters</span>, <span key="b" className="text-muted">(there is no limit)</span>],
  ["Once per block", <span key="a" className="text-muted">the same name in an inner block</span>, <span key="b" className="text-muted">the same name twice in one block</span>],
  ["Case counts", <span key="a" className="text-muted"><C>total</C> and <C>Total</C> are different names</span>, <span key="b" className="text-muted">(a value&apos;s name is snake_case anyway)</span>],
];

export const variablesDoc: LessonDoc = {
  lead: "A variable is a name for a value. const names one that never changes; let names one that can.",
  simple: <>A variable is like a labelled jar: the label is the name, and what is inside is the value. Some jars are sealed (<C>const</C>), and some you can open and refill (<C>let</C>).</>,
  minutes: 4,
  before: ["basics/output"],
  body: (
    <>
      <OpTable
        title="Every form, with what it gives"
        sample="variables/t-forms"
        formHeader="Form"
        resultHeader="Prints"
        resultNote="Each example is followed by a print of the name it sets."
        rows={[
          ["const name = value", "Constant", "Names a value that never changes", 'const city = "Rome"'],
          ["let name = value", "Variable", "Names a value that can change later", "let count = 3"],
          ["name = value", "Change", "Gives a let a new value", "count = count + 1"],
          ["name += value", "Change in place", "Short for count = count + 10", "count += 10"],
          ["const name: Type = value", "With a type", "The same, with the type written out", "const limit: Int = 10"],
          ["const [a, b] = list", "Take apart", "Several names from one list, by position", "const [first, second] = [7, 8]"],
        ]}
      />
      <H2>A whole program</H2>
      <Ex name="values/sub-types" />
      <P>
        You don&apos;t have to write a type: <C>31</C> makes <C>age</C> an <C>Int</C>, and <C>&quot;anna&quot;</C>{" "}
        makes <C>name</C> a <C>String</C>. Write one when you want to say it, as in <C>price: Float</C>.
      </P>
      <Note>
        Use <C>const</C> unless the value really must change. Then a reader knows at a glance which names can move.
      </Note>
      <H2>Naming rules</H2>
      <div className="overflow-x-auto">
        <table className="w-full border-collapse text-[15px]">
          <thead>
            <tr className="border-b border-line text-left text-soft">
              <th className="py-2 pr-4 font-bold">Rule</th>
              <th className="py-2 pr-4 font-bold">Allowed</th>
              <th className="py-2 font-bold">Not allowed</th>
            </tr>
          </thead>
          <tbody>
            {naming.map(([rule, ok, bad]) => (
              <tr key={rule} className="border-b border-line align-top">
                <td className="py-2 pr-4 text-muted">{rule}</td>
                <td className="py-2 pr-4">{ok}</td>
                <td className="py-2">{bad}</td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
      <Ex name="variables/names-ok" />
      <P>
        A name can be as short or as long as you like: the language sets no limit. Pick the shortest name that still
        says what the value is — <C>i</C> is fine for a loop counter, <C>total_price</C> for a price.
      </P>
      <P>A name can&apos;t start with a digit:</P>
      <Ex name="variables/digit.fails" />
      <P>A keyword can&apos;t be a name either, and the message says which keyword it is:</P>
      <Ex name="habits/keyword.fails" />
      <P>Nor can it be declared twice in the same block. An inner block may reuse it, and the outer name comes back after. Which other names are free to use is in <Link href="/docs/basics/syntax/reusing-names/">Reusing names</Link>:</P>
      <Ex name="variables/twice.fails" />
      <Ex name="variables/scope" />
      <H2>Names that start with _</H2>
      <P>
        A variable nobody reads gets a warning, so leftovers don&apos;t pile up. Start the name with <C>_</C> to say
        it is unused on purpose, and the warning goes. <C>_</C> on its own throws a value away: an item you skip, or
        a loop counter you don&apos;t need.
      </P>
      <Ex name="variables/underscore.warns" />
      <P>
        <C>_</C> alone is not a name, so it may be written many times and is never read. Reading it is a compile error
        that says to give the value a name:
      </P>
      <Ex name="variables/underscore-read.fails" />
      <SrcRef file="tests/conformance/01-basics/underscore-throws-a-value-away.kav" label="_ alone, tested" />
    </>
  ),
  tryIt: {
    task: <>Make a <C>let</C> named <C>count</C> starting at 0, add 1 to it twice, and print it.</>,
    answer: <Ex name="variables/let" />,
  },
  quiz: [
    {
      type: "choice",
      prompt: <>What happens when you run this program?</>,
      code: "const price = 40\nprice = price + 2\nprint(price)",
      options: [
        "It prints 42",
        "It prints 40",
        "It doesn't run: the compiler refuses it, because price is a const",
      ],
      answer: 2,
      explain: "price is a const, so it can't change. The compiler stops at the second line, before anything runs, and says to declare it with let.",
    },
  ],
};

export const constDoc: LessonDoc = {
  lead: "const names a value that never changes after it is made.",
  simple: <>A <C>const</C> is a value written in ink: once it is there, it stays. Use it for anything that should not change, such as a person&apos;s date of birth.</>,
  minutes: 2,
  body: (
    <>
      <Ex name="variables/const" />
      <P>Changing a <C>const</C> is refused before the program runs, with the fix in the message:</P>
      <Ex name="values/sub-let.fails" />
    </>
  ),
};

export const letDoc: LessonDoc = {
  lead: "let names a variable: a value that can change later.",
  simple: <>A <C>let</C> is a value written in pencil: you can rub it out and write a new one, like a score that goes up during a game.</>,
  minutes: 2,
  body: (
    <>
      <Ex name="variables/let" />
      <P>
        Kavach has no <C>var</C>. Writing it is an error that tells you what to write instead:
      </P>
      <Ex name="variables/var.fails" />
      <P>Nor is there <C>let mut</C>: a <C>let</C> can already change.</P>
      <Ex name="habits/let-mut.fails" />
      <SrcRef file="tests/conformance/01-basics/let-mut-is-not-kavach.kav" label="tested" />
      <H2>It keeps its type</H2>
      <P>
        The value can change, but not its type. <C>let total = 0</C> holds an <C>Int</C> for good, so 2.5 doesn&apos;t
        fit later:
      </P>
      <Ex name="datatypes/total-keeps-int.fails" />
      <P>
        Write another type at the start, as in <C>let total: Decimal = 0</C>. Why a later line never changes it:{" "}
        <Link href="/docs/basics/data-types/mixing-numbers/#a-name-keeps-the-type-of-its-first-number">Mixing numbers</Link>.
      </P>
    </>
  ),
};

export const changeDoc: LessonDoc = {
  lead: "Give a let a new value with =, or change it in place with +=, -=, *= and the others.",
  simple: <>Changing a <C>let</C> is like updating a scoreboard: <C>score = 10</C> writes a new number, and <C>score += 5</C> adds five to what is already there.</>,
  minutes: 3,
  body: (
    <>
      <Ex name="variables/change" />
      <P>
        <C>score *= 2</C> is short for <C>score = score * 2</C>, and is checked the same way: a result too big for
        an <C>Int</C> stops the program with a message instead of turning into a wrong number.
      </P>
      <H2>let makes a new one</H2>
      <P>
        Writing <C>let</C> again inside a loop doesn&apos;t change the variable outside it: it makes a new one, which
        is gone at the end of each turn. The total stays <C>0</C>, and the compiler says why:
      </P>
      <Ex name="variables/hiding-let.warns" />
      <P>
        Write <C>total = total + i</C>, without <C>let</C>, and it prints <C>3</C>. The editor offers that change as
        the quick fix &quot;Change the <C>total</C> declared above&quot;. You might have meant a new variable after
        all, so <C>kavach fix</C> never makes it for you.
      </P>
    </>
  ),
};

export const destructuringDoc: LessonDoc = {
  lead: "Take a list, a record or a dict apart into several names in one line.",
  simple: <>Like unpacking a bag onto a table, one line takes a value apart and gives each piece its own name, so you don&apos;t have to pick out the pieces one by one.</>,
  minutes: 5,
  body: (
    <>
      <Ex name="values/sub-apart" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>A list is taken apart by position. A name with no item left gets <C>none</C>, as <C>third</C> does.</li>
        <li><C>...rest</C> takes all the items after the others, as a list.</li>
        <li>A record is taken apart by field name; <C>age: years</C> gives the field another name.</li>
        <li>
          A dict is taken apart by key, in braces like a dict literal: <C>{"{\"host\": h}"}</C> reads the key{" "}
          <C>&quot;host&quot;</C> into <C>h</C>, and a bare name such as <C>host</C> reads the key spelled like it. The
          value&apos;s type says whether braces take apart a record or a dict. A dict pattern in brackets is a compile
          error that says to write braces.
        </li>
        <li><C>= &quot;8080&quot;</C> is a default, used when the value is missing, or there but <C>none</C>.</li>
        <li>
          When the value is a list literal with an item for every name, or a <C>const</C> set to one, no name can be
          missing, so each name gets the item&apos;s own type, not an optional.
        </li>
        <li><C>_</C> skips an item you don&apos;t need.</li>
      </ul>
      <P>
        The name of a <C>for</C> takes each item apart by the same rules: see{" "}
        <Link href="/docs/basics/for-loop/taking-items-apart/">Taking items apart</Link>.
      </P>
      <P>
        To set variables that already exist from a tuple, use{" "}
        <Link href="/docs/basics/variables/tuple-assignment/">tuple assignment</Link>: <C>(low, high) = (high, low)</C>.
      </P>
      <H2>By the type&apos;s name</H2>
      <P>
        A record can also be taken apart with its type&apos;s name, as a{" "}
        <Link href="/docs/basics/match/patterns/">match</Link> arm does: <C>const Point(x, y) = p</C>. Fields go by
        place or by name. It works in <C>const</C>, <C>let</C>, a <C>for</C> loop&apos;s name and{" "}
        <Link href="/docs/basics/if-let/">if let</Link>, and inside a tuple:
      </P>
      <Ex name="variables/record-pattern" />
      <P>
        Below, <C>second</C> gets its default because its item is <C>none</C>, and <C>third</C> because there is no
        third item. <C>if let Point(x, y)</C> runs only when there is a point:
      </P>
      <Ex name="variables/list-default" />
      <P>
        A list pattern can&apos;t hold a <C>Point(x, y)</C>, as any item of a list may be missing. Use{" "}
        <C>{"{ x, y }"}</C> there.
      </P>
      <P>
        Patterns go inside each other: a list, dict or record pattern can stand in a tuple&apos;s place, and a tuple
        pattern in a list&apos;s. There too, an item that may be missing needs its default:
      </P>
      <Ex name="variables/tuple-nested" />
      <SrcRef file="tests/conformance/01-basics/list-dict-and-record-patterns-nest-in-a-tuple.kav" label="patterns in a tuple, tested" />
      <H2>A dict pattern takes braces</H2>
      <P>
        A dict pattern is written in braces, as a dict literal is. Brackets, as older Kavach wrote it, are a compile
        error that shows the form with braces:
      </P>
      <Ex name="variables/dict-pattern-brackets.fails" />
      <H2>Only a pattern that always fits</H2>
      <P>
        A pattern in <C>const</C>, <C>let</C>, <C>for</C> or <C>if let</C> must fit every value it may get. One that may not, such as
        one variant of a union, a literal, a range, <C>none</C>, <C>ok(…)</C> or <C>err(…)</C>, is a compile error.
        Use <C>match</C>, which says what happens when the value doesn&apos;t fit:
      </P>
      <Ex name="variables/pattern-may-not-match.fails" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/01-basics/12-destructuring.md" label="spec 1.12 · destructuring" />
        <SrcRef file="docs/spec/01-basics/12-destructuring.md" line={20} label="spec 1.12 · dict patterns" />
        <SrcRef file="compiler/parser/src/patterns.rs" line={111} label="the brackets message" />
        <SrcRef file="tests/conformance/01-basics/destructuring-by-a-record-pattern.kav" label="record patterns, tested" />
        <SrcRef file="tests/conformance/01-basics/destructuring-refuses-a-pattern-that-may-not-match.kav" label="refused patterns, tested" />
        <SrcRef file="tests/conformance/04-control-flow/for-takes-items-apart-by-a-record-pattern.kav" label="in a for, tested" />
      </div>
    </>
  ),
};

export const tupleAssignDoc: LessonDoc = {
  lead: "(a, b) = (b, a) sets several places with one =. Two values swap with no temporary variable.",
  simple: <>Like two people swapping seats at the same moment: each sees where the other sits first, then both move. Nobody needs a spare chair.</>,
  minutes: 3,
  before: ["basics/variables/changing-a-value", "collections/tuples"],
  body: (
    <>
      <P>
        Write a tuple on each side of <C>=</C>. Every value on the right is worked out first, then each place on the
        left is set, left to right, as in Python and Go. It is the one exception to the{" "}
        <Link href="/docs/functions/evaluation-order/">left-to-right order</Link> everything else follows:
      </P>
      <Ex name="variables/tuple-assign" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>Each place is one <C>=</C> can set alone: a <C>let</C> variable, or a field, item, dict entry or tuple field of one. A <C>const</C> or a parameter is refused, as for <C>=</C>.</li>
        <li>The right side is a tuple written out, or any value whose type is a tuple, as <C>bounds</C> gives.</li>
        <li>Tuples nest on both sides: <C>((a, b), c) = ((b, a), c)</C>.</li>
        <li>For two items of one list, <C>xs.swap(i, j)</C> says the same in fewer words (<Link href="/docs/collections/lists/swapping-items/">swapping items</Link>).</li>
      </ul>
      <H2>Set in order</H2>
      <P>Each place is worked out when it is set, as in Python. So here <C>i</C> is set first, and <C>xs[i]</C> is then <C>xs[1]</C>:</P>
      <Ex name="variables/tuple-assign-order" />
      <H2>Items of your own type</H2>
      <P>
        An item of a type that implements <C>IndexSet</C> (<Link href="/docs/types/operators-for-your-types/">operators
        for your types</Link>) is a place too. When its turn comes, <C>row[0]</C> is set as{" "}
        <C>row = row.index_set(0, v)</C> is, so <C>row</C> must be a <C>let</C>:
      </P>
      <Ex name="variables/tuple-assign-own-type" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/01-basics/14-tuple-assignment.md" label="spec 1.14 · own types" />
        <SrcRef file="tests/conformance/01-basics/tuple-assignment-sets-own-type-items.kav" label="own types, tested" />
      </div>
      <H2>Mistakes it catches</H2>
      <P>Python writes it without parentheses. In Kavach that is an error that shows the form with them:</P>
      <Ex name="variables/tuple-assign-python.fails" />
      <P>A variable named twice would keep only the last value, so it is refused:</P>
      <Ex name="variables/tuple-assign-twice.fails" />
      <P>The right side needs one value for each place:</P>
      <Ex name="variables/tuple-assign-count.fails" />
      <P>Only <C>=</C> sets several places. <C>+=</C> and the others work on one place at a time:</P>
      <Ex name="variables/tuple-assign-op.fails" />
      <Note>
        <C>_</C> can&apos;t be a place, so <C>(a, _) = pair()</C> is refused today.
      </Note>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/01-basics/14-tuple-assignment.md" label="spec 1.14 · tuple assignment" />
        <SrcRef file="tests/conformance/01-basics/tuple-assignment-sets-several-places.kav" label="tested" />
        <SrcRef file="tests/conformance/01-basics/tuple-assignment-works-out-the-right-side-first.kav" label="right side first, tested" />
        <SrcRef file="tests/conformance/01-basics/tuple-assignment-sets-places-in-order.kav" label="in order, tested" />
        <SrcRef file="tests/conformance/01-basics/tuple-assignment-takes-any-tuple-value.kav" label="any tuple value, tested" />
        <SrcRef file="tests/conformance/01-basics/tuple-assignment-needs-parentheses.kav" label="parentheses, tested" />
        <SrcRef file="tests/conformance/01-basics/tuple-assignment-needs-one-value-per-place.kav" label="one value each, tested" />
        <SrcRef file="tests/conformance/01-basics/tuple-assignment-is-only-equals.kav" label="only =, tested" />
        <SrcRef file="compiler/checker/src/tuple_assign.rs" line={78} symbol="is set twice here" label="named twice" />
        <SrcRef file="tests/conformance/01-basics/a-tuple-assignment-sets-each-variable-once.kav" label="named once, tested" />
      </div>
    </>
  ),
};

// ---------- Module constants ----------
//
// Spec 1.13. The capability table is the spec's, in plain words; each row
// has a checked sample below it.

export const moduleConstDoc: LessonDoc = {
  lead: "A const at the top level of a file, outside any function, is a module constant: every function in the file can read it.",
  simple: <>A module constant is a value pinned to the wall of the room: every function in the file can see it, and nobody can change it. It is worked out once, before the program starts.</>,
  minutes: 4,
  before: ["basics/variables/const"],
  body: (
    <>
      <Ex name="variables/module-const" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>It is worked out once, before <C>main</C> starts, in the order the constants are written. Its value never changes, as any <C>const</C>&apos;s.</li>
        <li>One that nothing reads is left out: no work when the program starts, and a panic in it never happens. It gets the unused warning.</li>
        <li>So reading one in a loop costs nothing extra. In native code, a constant holding data made while the program runs (a list, a dict, a record) is made once on each thread that reads it; a number or written-out text is folded into the code that reads it.</li>
        <li>Its value may use numbers, text, other module constants and calls of functions, but no capability, and nothing that can fail without <C>catch</C>.</li>
        <li><C>pub const</C> lets other modules read it too: see <Link href="/docs/tools/modules/pub/">pub</Link>.</li>
        <li>Only a <C>const</C> can be at the top level of a file with <C>fn main</C>. Anything else there would never run, so it is a compile error: a <C>let</C>, a call, or <C>const (a, b) = pair()</C>.</li>
      </ul>
      <Ex name="variables/top-let.fails" />
      <H2>Order matters</H2>
      <P>
        The constants are worked out from top to bottom, so one may read only the constants above it. Functions are
        different: they may read any.
      </P>
      <Ex name="variables/module-const-order.fails" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="compiler/checker/src/module_consts.rs" line={156} symbol="isn't defined yet" label="the check" />
        <SrcRef file="tests/conformance/01-basics/a-module-constant-reads-only-constants-above-it.kav" label="tested" />
      </div>
      <H2>A const that uses a capability</H2>
      <P>
        Reading a file, the clock or the network needs a <Link href="/docs/agents/capabilities/">capability</Link>. A
        top-level <C>const</C> that uses one means one of two things, by whether the file has <C>fn main</C>:
      </P>
      <div className="overflow-x-auto">
        <table className="w-full border-collapse text-[15px]">
          <thead>
            <tr className="border-b border-line text-left text-soft">
              <th className="py-2 pr-4 font-bold">The file</th>
              <th className="py-2 font-bold"><C>const notes = fs.read_text(&quot;notes.txt&quot;) catch &quot;&quot;</C> at the top</th>
            </tr>
          </thead>
          <tbody>
            <tr className="border-b border-line align-top">
              <td className="py-2 pr-4 whitespace-nowrap">Has <C>fn main</C></td>
              <td className="py-2 text-muted">An error. A module constant is worked out before <C>main</C>, which hasn&apos;t run anything yet. Work it out in <C>main</C>.</td>
            </tr>
            <tr className="border-b border-line align-top">
              <td className="py-2 pr-4 whitespace-nowrap">Is a script, with no <C>fn main</C></td>
              <td className="py-2 text-muted">One of the script&apos;s lines, run in its place, like its other lines. It isn&apos;t a module constant, so a function can&apos;t read it.</td>
            </tr>
          </tbody>
        </table>
      </div>
      <P>With <C>fn main</C>, the compiler says what to write instead:</P>
      <Ex name="variables/module-const-cap.fails" />
      <P>
        In a <Link href="/docs/basics/syntax/the-main-function/">script</Link>, the same line is a line of the script,
        while <C>limit</C>, which uses no capability, stays a module constant that <C>show</C> reads:
      </P>
      <Ex name="variables/script-const" />
      <P>A function that reads the script&apos;s <C>notes</C> is refused. Pass it as an argument instead:</P>
      <Ex name="variables/script-const-read.fails" />
      <P>
        So a script&apos;s first line, <C>const text = try fs.read_text(path)</C>, works as it reads, and a program
        with <C>fn main</C> has one kind of top-level <C>const</C> only.
      </P>
      <H2>No shared state</H2>
      <P>
        A module constant can&apos;t hold a <Link href="/docs/memory/shared-state/">Shared</Link>, a task, a channel, a{" "}
        <Link href="/docs/collections/streams/">stream</Link> (which is read once) or a value whose type has a <C>Drop</C>, anywhere inside it. A constant is one value that never changes, so it
        must not hide state the whole program shares, or something that runs or must be cleaned up:
      </P>
      <Ex name="variables/module-const-shared.fails" />
      <P>Create it in <C>main</C> instead, and pass it to the functions that use it:</P>
      <Ex name="variables/module-const-shared" />
      <P>
        A module constant may hold a function, but not one that keeps a <C>Shared</C>: the state would only be better
        hidden. Here <C>next</C> would count up, though it is a <C>const</C>:
      </P>
      <Ex name="variables/module-const-fn.fails" />
      <P>The same goes for a value behind an <Link href="/docs/types/interfaces/">interface</Link> that holds one.</P>
      <H2>Names</H2>
      <P>
        A constant is named in <C>snake_case</C>, like any value. Some languages write constants in capitals; in Kavach a
        name with a capital letter is a <Link href="/docs/types/unions/">variant</Link>, and the message says so:
      </P>
      <Ex name="variables/const-caps.fails" />
      <P>That error, at the name, is the only one: the lines that read the constant get none.</P>
      <H2>A panic in one</H2>
      <P>Every constant the program reads is worked out before <C>main</C>, so a panic in one stops the program before <C>main</C> prints anything:</P>
      <Ex name="variables/module-const-panics.panics" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/01-basics/13-module-constants.md" label="spec 1.13 · module constants" />
        <SrcRef file="tests/conformance/01-basics/module-constants-are-read-by-functions.kav" label="read by functions, tested" />
        <SrcRef file="tests/conformance/01-basics/module-constants-use-no-capability.kav" label="no capability, tested" />
        <SrcRef file="tests/conformance/01-basics/module-constants-cannot-hide-state-in-a-function.kav" label="no hidden state, tested" />
        <SrcRef file="tests/conformance/01-basics/script-constants-may-use-capabilities.kav" label="in a script, tested" />
        <SrcRef file="tests/conformance/01-basics/functions-read-no-script-statement.kav" label="not read by functions, tested" />
        <SrcRef file="tests/conformance/01-basics/module-constant-panics-before-main.kav" label="a panic first, tested" />
        <SrcRef file="tests/conformance/01-basics/statements-outside-main-are-an-error.kav" label="nothing else outside main, tested" />
        <SrcRef file="tests/conformance/01-basics/capital-names-in-a-const-are-variants.kav" label="capitals, tested" />
        <SrcRef file="tests/conformance/01-basics/constants-named-like-variants-get-one-error.kav" label="one error, tested" />
        <SrcRef file="tests/conformance/01-basics/module-constants-cannot-hold-shared.kav" label="no Shared, tested" />
        <SrcRef file="tests/conformance/01-basics/module-constants-cannot-hold-state-inside.kav" label="nothing inside either, tested" />
        <SrcRef file="tests/conformance/01-basics/a-module-constant-cant-hold-a-stream.kav" label="no stream, tested" />
      </div>
    </>
  ),
};
