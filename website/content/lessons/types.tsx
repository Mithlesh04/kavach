import Link from "next/link";
import { CodeBlock } from "@/components/code-block";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import { Terminal } from "@/components/terminal";
import type { LessonDoc } from "@/lib/chapter";
import { loadProject } from "@/lib/samples";
import { Ex, H2, Note, P, Syntax } from "./parts";

const bareFix = loadProject("records/bare-fix", ["src/main.kav"]);

// ---------- Records ----------

export const recordsDoc: LessonDoc = {
  lead: "A record is a type of your own: named fields grouped under one name, such as a User with a name and an age.",
  simple: <>A record is like a form with labelled boxes: a <C>User</C> form has a box for the name and a box for the age. Each filled-in form is one user.</>,
  minutes: 5,
  before: ["basics/data-types", "functions/functions"],
  body: (
    <>
      <H2>Syntax</H2>
      <Syntax code={"type Name {\n    field: Type\n    other: Type = default\n}"} />
      <P>Each field goes on a line of its own, with no comma after it. Two on one line are an error that says so:</P>
      <Ex name="records/one-line.fails" />
      <H2>Example</H2>
      <Ex name="records/sub-record" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>type User {"{ … }"}</C> declares the record; <C>User(name: …, age: …)</C> makes one, naming every field.</li>
        <li><C>anna.name</C> reads a field.</li>
        <li>A record is a value: <C>copy</C> changing its city leaves <C>anna</C> as she was.</li>
        <li>A <C>match</C> takes a record apart by its fields, <C>User(name, age) if age &gt;= 18 =&gt; …</C>: see <Link href="/docs/basics/match/patterns/#records">Patterns</Link>.</li>
      </ul>
      <Note>Other languages call this a struct, or a class with only data.</Note>
    </>
  ),
  tryIt: {
    task: <>Declare a <C>Book</C> with a <C>title</C> and a number of <C>pages</C>, make one, and print its title.</>,
    answer: <Syntax code={'type Book {\n    title: String\n    pages: Int\n}\n\nfn main() {\n    const b = Book(title: "Night Trains", pages: 103)\n    print(b.title)\n}'} />,
  },
};

export const declareRecordDoc: LessonDoc = {
  lead: "type Name { field: Type … } declares a record; Name(field: value, …) makes one.",
  simple: <>First you design the form: which boxes it has, and what kind of thing goes in each. Then you fill one in to make a record. If a needed box is left out, Kavach tells you at once.</>,
  minutes: 3,
  body: (
    <>
      <Ex name="records/sub-record" />
      <P>Every field must be given when a record is made, unless it has a default. A missing one is caught at once:</P>
      <Ex name="records/missing-field.fails" />
      <P>A record may have no fields at all, as a marker: <C>{"type Ready {}"}</C>, made with <C>Ready()</C>:</P>
      <Ex name="records/empty-record" />
      <P>
        In JSON, a field may have another name, as <C>kind: String as &quot;type&quot;</C>: see{" "}
        <Link href="/docs/standard-library/json/json-names/">JSON names</Link>.
      </P>
    </>
  ),
};

export const defaultsRecordDoc: LessonDoc = {
  lead: "A field with = value may be left out when the record is made, and then takes that value.",
  simple: <>A default is like a box on a form that is already filled in with the usual answer, such as the city Rome. Leave it alone and that answer is used, or write a different one.</>,
  minutes: 2,
  body: (
    <>
      <Ex name="records/sub-record" />
      <P><C>city: String = &quot;Rome&quot;</C> has a default, so <C>User(name: &quot;Anna&quot;, age: 31)</C> is enough.</P>
    </>
  ),
};

// ---------- Methods ----------

export const methodsDoc: LessonDoc = {
  lead: "A method is a function that belongs to a type, written inside it. self is the value it is called on.",
  simple: <>A method is an action that belongs to a kind of thing, like a rectangle that can work out its own area. You ask the value itself to do it: <C>r.area()</C>.</>,
  minutes: 4,
  before: ["types/records"],
  body: (
    <>
      <Ex name="records/sub-methods" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>r.area()</C> calls the method on <C>r</C>, which inside it is <C>self</C>.</li>
        <li>A function without <C>self</C>, like <C>square</C>, is called on the type: <C>Rect.square(4.0)</C>.</li>
      </ul>
      <H2>self can&apos;t change</H2>
      <P>
        <C>self</C> is the caller&apos;s value, as a parameter is. So a method can&apos;t set its fields or call a
        method that changes them:
      </P>
      <Ex name="types/method-self.fails" />
      <P>Change a copy and give it back, and the caller puts it where it belongs:</P>
      <Ex name="types/method-copy" />
      <P>For one or two fields, <Link href="/docs/types/records/updating-with-with/">with</Link> makes the changed copy in one line.</P>
      <H2>Methods that change their value: inout self</H2>
      <P>
        A method marked <C>inout self</C> changes the value it is called on. Inside, <C>self</C> is a variable; when
        the method returns, its last value goes back where the method was called:
      </P>
      <Ex name="types/method-inout" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>copy</C> is a copy, so adding to it leaves <C>cart</C> as it was.</li>
        <li>It works as an <Link href="/docs/functions/inout-parameters/">inout parameter</Link> does: it is called on a place that can change, a <C>let</C> variable or a field or item of one. When the method fails, the place keeps its old value.</li>
        <li>Not in interfaces yet: an interface&apos;s method can&apos;t take <C>inout self</C>.</li>
      </ul>
      <P>A <C>const</C> can&apos;t change, so a call on one is refused:</P>
      <Ex name="types/method-inout-const.fails" />
      <SrcRef file="docs/decisions/0316-methods-that-change-self.md" label="decision 0316 · inout self" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/02-types/05-methods.md" label="spec 2.5 · self can't change" />
        <SrcRef file="compiler/checker/src/changes.rs" line={80} symbol="can't change" label="the check" />
        <SrcRef file="tests/conformance/02-types/a-method-cannot-change-self.kav" label="refused, tested" />
        <SrcRef file="tests/conformance/02-types/a-method-gives-back-a-changed-copy.kav" label="a copy, tested" />
      </div>
      <H2>Methods for any type</H2>
      <P><C>extend</C> adds methods to a type you didn&apos;t write, even a built-in one:</P>
      <Ex name="records/extend" />
    </>
  ),
};

// ---------- Unions ----------

export const unionsDoc: LessonDoc = {
  lead: "A union is a value that is exactly one of several cases: a Shape is a Circle or a Rect.",
  simple: <>A union is like a question on a form where you tick exactly one box: a shape is a circle or a rectangle, never both. Each choice can carry its own details, such as a circle&apos;s radius.</>,
  minutes: 5,
  before: ["types/records", "basics/match"],
  body: (
    <>
      <Ex name="records/sub-union" />
      <P>
        Each case, a <strong className="text-ink">variant</strong>, can carry its own fields. A <C>match</C>{" "}
        handles each variant, and must handle them all.
      </P>
      <P>A variant with fields can&apos;t stand without them:</P>
      <Ex name="records/variant-alone.fails" />
      <H2>Enums</H2>
      <P>A union whose variants carry nothing is an enum. It can list its variants, name them, and read them back from text:</P>
      <Ex name="records/sub-enum" />
      <P>A long union goes over several lines, with <C>|</C> at the start of each:</P>
      <Ex name="types/union-lines" />
      <Note>Other languages call these enums, tagged unions, sum types or variants.</Note>
      <P>
        To hold a value of one of a few types that already exist, with no cases to name, write them joined by{" "}
        <C>|</C>: <C>String | Int</C>. See <Link href="/docs/types/unions/inline-unions/">Inline unions</Link>.
      </P>
      <H2>Values on variants</H2>
      <P>
        Each variant of an enum may carry a <strong>value</strong>: a whole number, for wire formats, files and C, as{" "}
        <C>Code</C> above does, or a text, for the names other systems use. Those names often aren&apos;t names a
        variant can have: <C>requires_action</C>, <C>U.S</C>, <C>application/json</C>.
      </P>
      <Ex name="records/enum-text" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>value()</C> gives the value: an <C>Int</C> for numbers, a <C>String</C> for text. <C>Country.from(value)</C> gives the variant with that value, or <C>none</C>.</li>
        <li>
          Apart from <C>value()</C> and <C>from</C>, the value changes only JSON, which writes and reads the value
          instead of the name (<Link href="/docs/standard-library/json/building/#how-each-type-is-written">how each type is written</Link>).
          A variant still prints as its name, <C>name()</C> gives its name, <C>parse</C> reads a name, and{" "}
          <C>match</C> works as on any enum.
        </li>
        <li>Either every variant has a value or none does, no two have the same one, and one type&apos;s values are all numbers or all text.</li>
        <li>A text value is written in quotes, exactly as it is: spaces, dots, any script, even empty text. It is fixed when compiling, so nothing can be filled in. Text with a <C>&quot;</C> in it goes in backticks:</li>
      </ul>
      <Ex name="records/enum-quote" />
      <P>A variant&apos;s name is one name, with no dots or spaces. The other system&apos;s text goes in the value, and the error says how:</P>
      <Ex name="records/enum-dot-name.fails" />
      <P>A union written as text, as TypeScript writes one, gets the same help:</P>
      <Ex name="records/enum-text-only.fails" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/02-types/06-unions.md" label="spec 2.6 · unions" />
        <SrcRef file="tests/conformance/02-types/enum-variants-carry-text.kav" label="text values, tested" />
        <SrcRef file="tests/conformance/02-types/enum-variants-have-numbers.kav" label="numbers, tested" />
        <SrcRef file="tests/conformance/02-types/variant-text-is-any-text.kav" label="any text, tested" />
        <SrcRef file="tests/conformance/02-types/enum-values-are-all-numbers-or-all-text.kav" label="one kind, tested" />
        <SrcRef file="tests/conformance/02-types/a-variant-name-has-no-dots.kav" label="no dots, tested" />
        <SrcRef file="tests/conformance/02-types/a-variant-is-a-name-not-text.kav" label="names, not text, tested" />
      </div>
    </>
  ),
};

export const declareUnionDoc: LessonDoc = {
  lead: "type Name = A | B(field: Type) | … declares a union.",
  simple: <>Declaring a union means writing down the list of choices, once. Each choice gets a name, and can say which details come with it, like a radius for a circle.</>,
  minutes: 4,
  body: (
    <>
      <Ex name="records/sub-union" />
      <P>
        A variant is always written with its union&apos;s name, as a value and in a <C>match</C> case alike:{" "}
        <C>Shape.Circle(radius: 2.0)</C>, <C>Status.Paid</C>, <C>FsError.NotFound(path)</C>. So what a name means
        never depends on which other unions exist. Printing still shows the variant alone: <C>print(Status.Paid)</C>{" "}
        prints <C>Paid</C>.
      </P>
      <P>A bare variant name is an error that says what to write, and <C>kavach fix</C> writes it for you:</P>
      <CodeBlock code={bareFix.files[0].code} file="src/main.kav, before" />
      <Terminal session={bareFix.output ?? ""} />
      <Note>A variant may have the name of a built-in type, such as <C>List</C> or <C>Error</C>: <C>Kind.List</C> is the variant, and <C>List</C> stays the type.</Note>
      <P>
        A union may have just one variant. A variant may also hold its own union, so a tree, such as a sum made of
        smaller sums, needs no wrapper type:
      </P>
      <Ex name="records/tree-union" />
      <P>A variant is one of a union&apos;s values, not a type, so a parameter can&apos;t have it as its type. The message says what to write:</P>
      <Ex name="types/variant-type.fails" />
      <P><C>Shape only Circle</C> is a <C>Shape</C> that is surely a circle: see <Link href="/docs/types/types-made-from-other-types/#members-of-a-union">Types Made from Other Types</Link>.</P>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/02-types/06-unions.md" label="spec 2.6 · unions" />
        <SrcRef file="tests/conformance/02-types/a-variant-is-not-a-type.kav" label="not a type, tested" />
      </div>
    </>
  ),
};

export const matchUnionDoc: LessonDoc = {
  lead: "match on a union takes each variant apart, and the compiler checks that none is forgotten.",
  simple: <><C>match</C> works like sorting post: each kind of item goes to its own tray. If a new kind is added later, Kavach points to every place that has no tray for it yet.</>,
  minutes: 3,
  body: (
    <>
      <Ex name="records/sub-union" />
      <P>Add a variant later, and every <C>match</C> that doesn&apos;t handle it becomes an error that names it:</P>
      <Ex name="records/sub-exhaustive.fails" />
    </>
  ),
};

// ---------- Anonymous Records ----------

export const anonDoc: LessonDoc = {
  lead: "(times: 3, wait_ms: 200) is a record written on the spot, with no type declared for it.",
  simple: <>A quick record written on the spot, like a sticky note with a few labelled lines instead of a printed form. Handy when a function gives back several named values.</>,
  minutes: 4,
  before: ["types/records", "collections/tuples"],
  body: (
    <>
      <Ex name="records/sub-anon" />
      <P>
        A function can give back several named values: <C>r.lo</C> reads better than the position in a tuple. Two
        anonymous records with the same fields fit each other, in any order. Name the shape with an alias when you
        use it often:
      </P>
      <Ex name="records/alias" />
      <P>An alias names a type and makes no value. To make one, write the type it names:</P>
      <Ex name="records/alias-no-value.fails" />
      <P>
        Printed, and in JSON, the fields come in the order the type writes them, not by name. Equality ignores the
        order, so each shape prints in one order: that of the first place in the program that writes it:
      </P>
      <Ex name="records/anon-order" />
      <SrcRef file="docs/spec/02-types/14-anonymous-records.md" line={20} label="spec 2.14 · field order" />
      <P>
        Its fields are read and, through a <C>let</C>, set like any record&apos;s, and{" "}
        <Link href="/docs/types/records/updating-with-with/">with</Link> copies one with some fields changed.
      </P>
      <Note>
        Start with an anonymous record while a design settles; turn it into a <C>type</C> when it needs methods.
      </Note>
    </>
  ),
};

// ---------- Interfaces ----------

export const interfacesDoc: LessonDoc = {
  lead: "An interface names methods a type promises to have. A type keeps the promise only when it says so.",
  simple: <>An interface is like a job description: it lists the tasks someone must be able to do. A type gets the job only when it says it accepts it and can do every task on the list.</>,
  minutes: 5,
  before: ["types/methods", "types/generics"],
  body: (
    <>
      <Ex name="types/interfaces" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>type User: Describe</C> promises a <C>describe</C> method; leaving it out is an error.</li>
        <li><C>extend Rect: Describe</C> adds the promise to a type declared elsewhere.</li>
        <li><C>&lt;T: Describe&gt;</C> accepts any type that keeps it.</li>
      </ul>
      <P>A type that happens to have the method but never said so doesn&apos;t count, and the message says what to write:</P>
      <Ex name="types/interfaces-say-so.fails" />
      <P>
        A method that keeps the promise has the interface&apos;s types: its parameters, its value and its error, with{" "}
        <C>Self</C> read as the type and the interface&apos;s type arguments put in. <C>Getter&lt;String&gt;</C>{" "}
        promises a <C>get</C> that gives a <C>String</C>:
      </P>
      <Ex name="types/interfaces-same-types.fails" />
      <P>An interface&apos;s methods have no bodies, so there are no default ones: each type writes its own.</P>
      <Ex name="types/interface-body.fails" />
      <H2>What a method may use</H2>
      <P>
        An interface method lists its <Link href="/docs/agents/capabilities/">capabilities</Link> with{" "}
        <C>uses</C>, as a function does. Without <C>uses</C>, it may use only the package&apos;s default
        capabilities, <C>Console</C> unless <C>kavach.toml</C> says otherwise. An implementation may use only what
        the interface&apos;s method lists, so code that calls it through a bound such as <C>T: Describe</C> knows
        what it needs from the interface alone:
      </P>
      <Ex name="types/interface-uses" />
      <P>An implementation that reaches further than its interface says is refused:</P>
      <Ex name="types/interface-uses-missing.fails" />
      <SrcRef file="docs/decisions/0147-interfaces-declare-uses.md" label="decision 0147 · interfaces declare uses" />
      <Note>Other languages call this a trait or a protocol.</Note>
    </>
  ),
};

export const interfaceValuesDoc: LessonDoc = {
  lead: "An interface is also a type for values: a [Describe] can hold users and rectangles together.",
  simple: <>Like a box labelled &quot;things that can describe themselves&quot;: users and rectangles can go in together. Ask any item to describe itself, and each answers in its own way.</>,
  minutes: 4,
  before: ["types/interfaces"],
  body: (
    <>
      <Ex name="types/interface-values" />
      <P>
        Each <C>d.describe()</C> calls the method of whatever type <C>d</C> holds. Only the interface&apos;s
        methods can be used on such a value. To tell a closed set of types apart, use a{" "}
        <Link href="/docs/types/unions/">union</Link> instead.
      </P>
      <H2>Which type it holds: is</H2>
      <P>
        <C>s is Circle</C> asks whether <C>s</C> holds a <C>Circle</C>. Inside <C>if s is Circle {"{ … }"}</C>,{" "}
        <C>s</C> is a <C>Circle</C>, so its fields can be read. It works on a declared union&apos;s variants too, and
        on <Link href="/docs/types/unions/inline-unions/">inline unions</Link>:
      </P>
      <Ex name="types/is-interface" />
      <SrcRef file="tests/conformance/02-types/is-checks-an-interface-value.kav" label="is, tested" />
      <H2>Which type it holds: match</H2>
      <P>
        A <C>match</C> asks the same in each arm: <C>c: Circle =&gt;</C> takes a value that holds a <C>Circle</C>,
        with <C>c</C> the <C>Circle</C>. Any type may implement the interface, so a <C>_ =&gt;</C> arm takes the rest:
      </P>
      <Ex name="types/interface-match" />
      <P>Without the <C>_ =&gt;</C> arm, the <C>match</C> doesn&apos;t cover every value:</P>
      <Ex name="types/interface-match-wildcard.fails" />
      <P>An arm for a type that doesn&apos;t implement the interface could never match, so it is refused:</P>
      <Ex name="types/interface-match-other.fails" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/02-types/15-interface-values.md" label="spec 2.15 · in a match" />
        <SrcRef file="tests/conformance/02-types/a-match-checks-the-type-an-interface-value-holds.kav" label="match, tested" />
        <SrcRef file="tests/conformance/02-types/a-match-on-an-interface-value-needs-a-wildcard.kav" label="needs _, tested" />
        <SrcRef file="tests/conformance/02-types/an-arm-with-a-type-that-doesnt-implement-the-interface.kav" label="other types, tested" />
      </div>
      <H2>is on a generic type</H2>
      <P>
        For a <Link href="/docs/types/generics/">generic</Link> type, <C>is</C> checks the type arguments too: a{" "}
        <C>Slot&lt;String&gt;</C> is not a <C>Slot&lt;Int&gt;</C>. Inside a generic function, <C>h is Slot&lt;T&gt;</C>{" "}
        checks the <C>T</C> of that call:
      </P>
      <Ex name="types/is-generic" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>Only <C>Slot(value: 7)</C> and <C>Slot(value: 9)</C> pass <C>is Slot&lt;Int&gt;</C>, so <C>h.value + 1</C> is safe.</li>
        <li>The arguments are the ones the value was made with, even when its fields don&apos;t show them, such as an empty list or <C>none</C>.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/02-types/15-interface-values.md" line={44} label="spec 2.15 · is on a generic type" />
        <SrcRef file="compiler/interp/src/type_args.rs" line={51} symbol="args_fit" label="the check, interpreter" />
        <SrcRef file="tests/conformance/02-types/is-checks-a-generic-types-arguments.kav" label="tested" />
      </div>
      <H2>Maybe a value</H2>
      <P>
        An interface can be <Link href="/docs/types/optionals/">optional</Link> too: <C>Describe?</C> holds a value
        of any type that implements <C>Describe</C>, or <C>none</C>. A <C>User</C> fits there without anything
        extra, as an <C>Int</C> fits an <C>Int?</C>:
      </P>
      <Ex name="types/interface-optional" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/02-types/15-interface-values.md" label="spec 2.15 · interface values" />
        <SrcRef file="docs/spec/02-types/07-optionals.md" label="spec 2.7 · optionals" />
        <SrcRef file="tests/conformance/02-types/a-value-fits-an-optional-interface.kav" label="its test" />
      </div>
    </>
  ),
};

// ---------- Writing Types ----------

export const writingTypesDoc: LessonDoc = {
  lead: "Types are written where people read them: parameters, results and record fields. Everywhere else they are worked out.",
  simple: <>Like price tags in a shop: they go where customers look, not on every box in the store room. You write the type of each input, result and field, and Kavach works out the rest.</>,
  minutes: 3,
  body: (
    <>
      <div className="overflow-x-auto">
        <table className="w-full border-collapse text-[15px]">
          <tbody>
            {[
              ["Local variables", "worked out"],
              ["Lambda parameters and results", "worked out"],
              ["Function parameters", "written"],
              ["A function's result", "written"],
              ["Record fields", "written"],
            ].map(([place, rule]) => (
              <tr key={place} className="border-b border-line">
                <td className="py-2 pr-4">{place}</td>
                <td className="py-2 font-bold text-ink">{rule}</td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
      <Ex name="types/untyped-param.fails" />
      <P>
        A signature is what people, and AI tools, read to know a function. So it is always spelled out, even for a
        private function; inside the body, the compiler works everything out.
      </P>
    </>
  ),
};
