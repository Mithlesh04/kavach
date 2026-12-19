import Link from "next/link";
import { CodeBlock } from "@/components/code-block";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import { Terminal } from "@/components/terminal";
import type { LessonDoc } from "@/lib/chapter";
import { loadProject } from "@/lib/samples";
import { Limits } from "./limits";
import { H2, Note, P } from "./parts";

// ---------- Small Files ----------
//
// Spec 12.1: the file limit, and the function limit, which is a warning.

const limits = loadProject("projects/limits.fails", ["kavach.toml", "src/main.kav"]);
const perFile = loadProject("projects/limits-files", ["kavach.toml", "src/main.kav", "src/tables.kav"]);
const fnLines = loadProject("projects/fn-lines.warns", ["kavach.toml", "src/main.kav"]);

export const smallFilesDoc: LessonDoc = {
  lead: "A file may have at most 500 lines, and a function about 80: small files are easier to read, review, test and give to an AI.",
  simple: <>A long file is hard to read, like a book with no chapters. Kavach limits how long a file or a function may be, so code stays easy to read, review and test, for people and for AI.</>,
  minutes: 3,
  before: ["tools/modules"],
  body: (
    <>
      <P>The limits are set in <C>kavach.toml</C>. This project sets a tiny one, to show what happens:</P>
      <CodeBlock code={limits.files[0].code} file="kavach.toml" lang="toml" />
      <CodeBlock code={limits.files[1].code} file="src/main.kav" output={limits.output} outcome="refused" />
      <P>The error is at the first line past the limit, and a workspace&apos;s members are checked too.</P>
      <Limits id="files" />
      <P>
        A function whose body is longer than <C>fn_lines</C> gets a warning on its <C>fn</C> line. The body is
        counted from the line of its <C>{"{"}</C> to the line of its closing <C>{"}"}</C>, so the signature lines
        before the <C>{"{"}</C> (<C>require</C>, <C>ensure</C>, <C>example</C>) don&apos;t count. Here{" "}
        <C>half</C>&apos;s body is 3 lines, <C>total</C>&apos;s 7 and <C>main</C>&apos;s 4:
      </P>
      <CodeBlock code={fnLines.files[0].code} file="kavach.toml" lang="toml" />
      <CodeBlock code={fnLines.files[1].code} file="src/main.kav" output={fnLines.output} outcome="warned" />
      <P>
        It stays a warning whatever <C>level</C> says, as a long function is sometimes clearer than split ones, so you
        decide. <C>level</C> (<C>&quot;error&quot;</C>, <C>&quot;warn&quot;</C> or <C>&quot;off&quot;</C>) sets the
        file limit, and only <C>&quot;off&quot;</C> turns the function warning off too.
      </P>
      <H2>Which files are counted</H2>
      <P>
        These numbers are defaults, and a project sets its own. <C>include</C> and <C>exclude</C> say which files are
        counted, and <C>[limits.files]</C> gives one file a limit of its own. <C>kavach audit</C> lists each such
        file with how long it is now, so you see when the exception is no longer needed:
      </P>
      <CodeBlock code={perFile.files[0].code} file="kavach.toml" lang="toml" also={perFile.files.slice(1)} />
      <Terminal session={perFile.output ?? ""} />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>A pattern is a path from the project&apos;s folder. <C>*</C> stands for any text in one name, and <C>**</C> for any number of folders.</li>
        <li><C>include</C> replaces the default, <C>**/*.kav</C>, so write that too when you add docs or other text files, as here.</li>
        <li>An excluded file has no limit at all, and its long functions get no warning either.</li>
        <li>A file in no project has the same limits, but a long one is only a warning, as it has no <C>kavach.toml</C> to allow it.</li>
      </ul>
      <Note>
        Every line counts, comments and blank lines too: a rule that skipped comments would push people to delete
        useful ones. Generated files are never counted. See <Link href="/docs/tools/settings/">Settings</Link> for the{" "}
        <C>[limits]</C> keys.
      </Note>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/12-maintainability.md" label="spec 12.1 · file and function length" />
        <SrcRef file="docs/decisions/0305-a-project-sets-its-own-layout.md" label="decision 0305" />
      </div>
    </>
  ),
};
