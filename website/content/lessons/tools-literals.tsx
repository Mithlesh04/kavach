import Link from "next/link";
import { CodeBlock } from "@/components/code-block";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import { Terminal } from "@/components/terminal";
import type { LessonDoc } from "@/lib/chapter";
import { loadProject } from "@/lib/samples";
import { specBlockWith } from "@/lib/spec-tables";
import { Ex, Files, H2, P, Syntax } from "./parts";

// ---------- Tagged literals ----------

const LITERALS = "10-modules-and-packages/15-tagged-literals.md";
const misspelled = loadProject("literals/misspelled", ["src/main.kav"]);
const audited = loadProject("literals/audited", ["src/main.kav", "pg/src/lib.kav"]);
const schema = loadProject("literals/schema", ["db/schema.sql"]);
const fixed = loadProject("literals/fix", ["src/main.kav"]);

export const taggedLiteralsDoc: LessonDoc = {
  lead: "A package can give text a meaning the compiler checks: sql\"…\" is a Query, and a misspelled keyword in it is a compile error, not a failure in production.",
  simple: <>A tagged literal is like a form with a stamp on it: the stamp, <C>sql</C>, says what the text is, and the package that owns the stamp reads the text before the program ever runs, so a mistake is caught at your desk, not in front of a customer.</>,
  minutes: 5,
  before: ["tools/packages", "tools/modules/pub"],
  body: (
    <>
      <P>A package declares a tag with <C>literal</C>: its name, the type a literal of it makes, and the function that checks its text.</P>
      <Syntax code={'pub(out) literal name: T check f language "x"'} />
      <P>
        Here the package <C>pg</C> declares <C>sql</C>. A <C>Query</C>&apos;s text isn&apos;t <C>pub</C>, so outside{" "}
        <C>pg</C> a <C>Query</C> comes only from a <C>sql&quot;…&quot;</C> literal. <C>pg</C> lives in the folder{" "}
        <C>pg/</C>, and the program&apos;s <C>kavach.toml</C> names it under <C>[dependencies]</C>, so{" "}
        <C>use pg</C> reads <C>pg/src/lib.kav</C>:
      </P>
      <Files name="literals/sql" first={["pg/src/lib.kav", "src/main.kav", "kavach.toml"]} />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>T</C> is a record whose first field is a <C>String</C>. The literal&apos;s value is a <C>T</C> holding its text; its other fields take their defaults. A checker that gives the value (below) may make any <C>T</C>.</li>
        <li>The tag is written right before the quote, with no space: <C>sql&quot;…&quot;</C> after <C>{"use pg.{sql}"}</C>, or <C>pg.sql&quot;…&quot;</C> through the package.</li>
        <li>
          <C>language &quot;sql&quot;</C> is optional. It names the language inside the literal, and the language
          server, <C>kavach lsp</C>, colours the text by it, whatever the tag is called: keywords, strings, numbers
          and comments, as the window above shows. It knows <C>sql</C>, <C>json</C> and <C>css</C>; any other text
          is plain. It sends the colours as semantic tokens, so every editor with a language client shows them, with
          no setting for each tag. In the template of a tag with <C>param</C> (below), each <C>{"{…}"}</C> stays
          Kavach code; under a tag without <C>param</C>, braces are coloured as the language&apos;s text.
        </li>
      </ul>
      <H2>Checked when the program is compiled</H2>
      <P>
        The compiler runs the checker on each literal&apos;s text. Each problem it gives is reported at its place in
        the literal: an error, or a warning when its <C>warning</C> is true.
      </P>
      <CodeBlock code={misspelled.files[0].code} file="src/main.kav" />
      <Terminal session={misspelled.output ?? ""} />
      <P>The checker gives a <C>LiteralProblem</C> for each mistake. Every program has the type; it needs no <C>use</C>:</P>
      <CodeBlock code={specBlockWith(LITERALS, "10.15", "pub type LiteralProblem")} file="std.literals" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>at</C> counts characters of the text as written, from 0; <C>length</C> is how many the mark covers.</li>
        <li>In a literal over lines, <C>at</C> counts the text the checker gets, with the indentation the lines share removed. The problem is shown on its own line, as <C>updte</C> is above.</li>
        <li>
          The checker runs while the program is compiled, so it must be pure: <C>fn(text: String) -&gt; [LiteralProblem]</C>,
          with no <C>!</C> and no <C>uses</C> (<Link href="/docs/agents/capabilities/">capabilities</Link>), or one that
          gives the value (below). One that reads a file itself is refused: a tag gives it one file&apos;s text with{" "}
          <C>schema</C> (below).
        </li>
        <li>A checker that panics or runs longer than a second is a compile error that names the tag, on the literal&apos;s line (its first line, for a literal over lines).</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="tests/conformance/10-modules/tagged-literals-are-checked-when-compiled.kav" label="tested" />
        <SrcRef file="tests/conformance/10-modules/tagged-literal-problems-show-on-their-line.kav" label="a problem over lines, tested" />
        <SrcRef file="tests/conformance/10-modules/a-tag-checker-uses-nothing.kav" label="pure checker, tested" />
      </div>
      <H2>A suggested fix</H2>
      <P>
        A problem may carry <C>fix</C>: the text that goes in place of the characters it marks, <C>at</C> to{" "}
        <C>at + length</C>. The problem is still an error. The editor offers the fix as a quick fix,{" "}
        <C>kavach check --format json</C> gives it as the message&apos;s edit, and <C>kavach fix</C> writes it into the
        file, when it adds no error. Here <C>check</C> finds the mistake, <C>fix</C> writes <C>select</C>, and the program
        runs:
      </P>
      <CodeBlock code={fixed.files[0].code} file="src/main.kav" />
      <Terminal session={fixed.output ?? ""} />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>The tag&apos;s package knows its language, so its fix counts as a safe one, like the compiler&apos;s own.</li>
        <li>
          A fix is used only where the literal can hold it as written: the characters it replaces stand in the source
          with no escape, no <C>{"{…}"}</C> and no removed indentation among them, and its text has no <C>&quot;</C> or
          line break in quotes, and no <C>`</C>, <C>\</C>, <C>{"{"}</C> or line break in a template. Otherwise, or when
          it is the very text it would replace, the problem is shown without it.
        </li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={`docs/spec/${LITERALS}`} line={81} label="spec 10.15 · a suggested fix" />
        <SrcRef file="tests/conformance/10-modules/a-tag-checker-can-suggest-a-fix.kav" label="tested" />
      </div>
      <H2>Text in quotes is raw</H2>
      <P>
        As in any text in quotes, <C>\</C> and <C>{"{"}</C> are characters like any other inside <C>sql&quot;…&quot;</C>:
        no escapes and nothing filled in, so values can&apos;t be pasted into it. Values go in separately, as{" "}
        <C>$1</C> does in SQL. Text in quotes stays on one line. A literal over lines is written in backticks, as
        all text over lines is: <C>{"sql`…`"}</C>, a tagged template (below), whose text starts on the line after
        the backtick:
      </P>
      <Ex name="literals/raw" />
      <P>
        <C>sql&quot;&quot;&quot;…&quot;&quot;&quot;</C> is an error that says to write <C>{"sql`…`"}</C> instead.
      </P>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="tests/conformance/10-modules/tagged-literals-make-their-type.kav" label="tested" />
        <SrcRef file="tests/conformance/10-modules/a-tagged-template-over-lines.kav" label="over lines, tested" />
        <SrcRef file="tests/conformance/10-modules/triple-quoted-tagged-literals-are-not-kavach.kav" label="no triple quotes, tested" />
        <SrcRef file="docs/decisions/0143-text-over-lines-in-backticks.md" label="decision 0143" />
      </div>
      <H2>Tagged templates: values as parameters</H2>
      <P>
        A tag may go before a template in backticks too: <C>{"sql`… where owner = {owner}`"}</C>. Under a tag
        with <C>param</C>, each <C>{"{…}"}</C> is a <strong>parameter</strong>. Its value is never pasted into the text, so a value
        can&apos;t change what the text means, as it would in SQL injection. The tag says how a parameter is
        written with <C>param</C>:
      </P>
      <Syntax code={'pub(out) literal name: T check f param p language "x"'} />
      <Ex name="literals/template" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>
          <C>p</C> is <C>fn p(n: Int) -&gt; String</C>, pure like the checker. The n-th <C>{"{…}"}</C>, counting from
          1, is replaced in the text by <C>p(n)</C>: here <C>$1</C>, <C>$2</C>, as PostgreSQL writes them.
        </li>
        <li>The values go in the record&apos;s field <C>params: [P]</C>, in the order they are written. A literal with no <C>{"{…}"}</C> has <C>params: []</C>.</li>
        <li>The checker gets the text with the placeholders in, so it checks what the database gets.</li>
      </ul>
      <P>
        Each value is converted to <C>P</C> while the program is compiled. A value that is a <C>P</C> stays as it
        is; when <C>P</C> is <C>Json</C>, any value converts as an item of a <C>Json</C> list does, as above. When{" "}
        <C>P</C> is a union, a value becomes the one variant whose only field has its type. SQLite writes every
        parameter as <C>?</C>:
      </P>
      <Ex name="literals/template-union" />
      <P>Any other value is a compile error at its <C>{"{…}"}</C>:</P>
      <Ex name="literals/template-convert.fails" />
      <P>
        A tag without <C>param</C> has no parameters to fill in, so its template reads <C>{"{"}</C> and{" "}
        <C>{"}"}</C> as text, like any other character, on one line or over many. CSS, JSON, GLSL or Tcl is written as
        it is, with no <C>{"\\{"}</C>. Escapes are still read, and <C>{"\\{"}</C> still writes a brace:
      </P>
      <Ex name="literals/template-no-param" />
      <P>
        Nothing else changes: under a tag with <C>param</C>, and in a template with no tag, <C>{"{…}"}</C> is filled in
        as before. Which kind a tag is comes from its declaration, not its name.
      </P>
      <P>
        A tagged template reads escapes as every template does: <C>{"\\{"}</C> is a brace, <C>\n</C> a new line.
        It spans lines when its text starts on the line after the backtick:
      </P>
      <Ex name="literals/template-escapes" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="tests/conformance/10-modules/tagged-template-parameters-in-order.kav" label="parameters, tested" />
        <SrcRef file="tests/conformance/10-modules/tagged-template-values-become-json.kav" label="Json values, tested" />
        <SrcRef file="tests/conformance/10-modules/a-tagged-template-value-must-convert.kav" label="converting, tested" />
        <SrcRef file="tests/conformance/10-modules/a-tag-without-param-reads-braces-as-text.kav" label="no param, tested" />
        <SrcRef file="tests/conformance/10-modules/escapes-under-a-tag-without-param.kav" label="escapes with no param, tested" />
        <SrcRef file="tests/conformance/10-modules/tagged-templates-read-escapes.kav" label="escapes, tested" />
        <SrcRef file="tests/conformance/10-modules/quoted-tagged-literals-stay-raw.kav" label="quotes stay raw, tested" />
        <SrcRef file="docs/decisions/0142-tagged-template-parameters.md" label="decision 0142" />
      </div>
      <H2>A checker that gives the value</H2>
      <P>
        A checker may also read the text and give the literal&apos;s value itself:{" "}
        <C>fn(text: String) -&gt; T ! [LiteralProblem]</C>. It runs once for each literal, when the program is
        compiled, and its value goes into the program as a constant. When the program runs, the text isn&apos;t read
        again and the checker doesn&apos;t run. Here <C>size&quot;1280x720&quot;</C> is a <C>Size</C> made while compiling:
      </P>
      <Ex name="literals/value" />
      <P>The problems the checker fails with are compile errors, at their place in the literal:</P>
      <Ex name="literals/value-bad.fails" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>T</C> needn&apos;t hold the text, as the record of a plain checker must.</li>
        <li>Every problem is an error, even one marked <C>warning</C>, as the literal then has no value.</li>
        <li>Such a tag takes no <C>param</C>, as its value can&apos;t hold values known only when the program runs.</li>
        <li>
          <C>T</C> must be a type a constant can be made of: whole numbers, <C>Float</C>, <C>Float32</C>, <C>Bool</C>,{" "}
          <C>Char</C>, <C>String</C>, lists of these, and records and unions (not generic ones) of these. A map, an
          optional, <C>Bytes</C>, <C>Decimal</C> or a function is refused at the tag:
        </li>
      </ul>
      <Ex name="literals/value-not-constant.fails" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={`docs/spec/${LITERALS}`} line={98} label="spec 10.15 · a checker that gives the value" />
        <SrcRef file="docs/decisions/0163-tagged-literals-give-values.md" label="decision 0163" />
        <SrcRef file="compiler/checker/src/literal_values.rs" line={25} symbol="fn check_value_tag" label="what T may be" />
        <SrcRef file="compiler/interp/src/literal_values.rs" line={62} symbol="fn constant" label="the value as a constant" />
        <SrcRef file="tests/conformance/10-modules/a-tag-checker-can-give-the-value.kav" label="tested" />
        <SrcRef file="tests/conformance/10-modules/a-failed-value-checker-is-an-error.kav" label="a failed checker, tested" />
        <SrcRef file="tests/conformance/10-modules/a-tag-value-must-be-a-constant.kav" label="constants only, tested" />
      </div>
      <H2>A checker that reads a file</H2>
      <P>
        <C>schema &quot;path&quot;</C> on the tag&apos;s line gives the checker one file&apos;s text beside the
        literal&apos;s: the checker is then <C>fn(text: String, schema: String)</C>. So a query can be checked against
        the tables the program declares, and a wrong column is a compile error at its literal. Here <C>pg</C> reads{" "}
        <C>db/schema.sql</C> from the program&apos;s own folder:
      </P>
      <Files name="literals/schema" first={["pg/src/lib.kav", "src/main.kav", "kavach.toml"]} terminal={false} />
      <CodeBlock code={schema.files[0].code} file="db/schema.sql" lang="sql" />
      <Terminal session={schema.output ?? ""} />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>The file is read from the root of the package the literal is written in, the folder with its <C>kavach.toml</C>. The package declares the tag; each program that uses it keeps its own file at that path.</li>
        <li>The path follows <Link href="/docs/tools/embedded-files/"><C>embed</C>&apos;s</Link> rules: written with <C>/</C>, never absolute, and never leaving the package.</li>
        <li>A missing file, a folder, or text that isn&apos;t UTF-8 is a compile error at the first literal that needs it, naming the path and the folder it was looked for in.</li>
        <li>
          <C>schema? &quot;path&quot;</C> makes the file optional. When it is missing, the checker gets{" "}
          <C>&quot;&quot;</C> and checks what it can without it, such as the syntax. So a package can offer schema checks
          only to the programs that keep a schema file. A folder, or text that isn&apos;t UTF-8, is still an error.
        </li>
        <li>It is read once per build, however many literals use it. <C>kavach run --watch</C> and <C>--hot</C> watch it, as they watch embedded files. Its text goes to the checker only, not into the program.</li>
        <li>The checker stays pure, with no <C>uses</C>, within its second. It sees the one file it is given and nothing else.</li>
      </ul>
      <P>Here the program keeps no <C>db/schema.sql</C>, so the checker gets <C>&quot;&quot;</C> and checks only how the query starts:</P>
      <Ex name="literals/schema-optional" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={`docs/spec/${LITERALS}`} label="spec 10.15 · a checker that reads a file" />
        <SrcRef file="docs/decisions/0187-a-tag-checker-reads-one-file.md" label="decision 0187" />
        <SrcRef file="tests/conformance/10-modules/a-tag-checker-reads-a-schema-file/src/main.kav" label="tested" />
        <SrcRef file="tests/conformance/10-modules/a-missing-schema-file-is-a-compile-error.kav" label="a missing file, tested" />
        <SrcRef file="tests/conformance/10-modules/an-optional-schema-file-may-be-missing.kav" label="schema?, tested" />
      </div>
      <H2>Text known only when the program runs</H2>
      <P>
        Inside its package, code may still build a <C>T</C> from any text. A function that does so for text known only
        when the program runs, such as a migration read from a file, is marked <C>audited fn</C>.{" "}
        <C>kavach audit</C> lists each call of it, as it lists <C>reveal</C> and <C>unsafe</C>:
      </P>
      <Files name="literals/audited" first={["pg/src/lib.kav", "src/main.kav", "kavach.toml"]} terminal={false} />
      <Terminal session={audited.output ?? ""} />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>
          Generated tests (<Link href="/docs/errors/testing/tests-from-types/">tests from types</Link>) don&apos;t make
          a <C>T</C> from made-up text. A function that takes one is tested through its <C>example</C> clauses and{" "}
          <C>test</C> blocks, which write literals.
        </li>
        <li>Joining two literals, <C>sql&quot;…&quot; + sql&quot;…&quot;</C>, is not part of this version.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={`docs/spec/${LITERALS}`} label="spec 10.15 · tagged literals" />
        <SrcRef file="tools/cli/tests/audit.rs" label="audit, tested" />
        <SrcRef file="docs/decisions/0100-tagged-literals.md" label="decision 0100" />
      </div>
    </>
  ),
};
