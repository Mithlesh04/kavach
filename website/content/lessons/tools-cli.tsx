import Link from "next/link";
import { CodeBlock } from "@/components/code-block";
import { Explainer } from "@/components/explain/explainer";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import { Terminal } from "@/components/terminal";
import type { LessonDoc } from "@/lib/chapter";
import { loadProject } from "@/lib/samples";
import { fileFigure, fileTables, specBlockWith } from "@/lib/spec-tables";
import { Files, H2, Note, P } from "./parts";
import { Table } from "./spec-table";

const RUN_BENCH = "benchmarks/run/README.md";
/** A table of benchmarks/run/README.md by its header, its links left as text: the numbers are the README's own. */
export function runTable(header: string): { header: string[]; rows: string[][] } {
  const t = fileTables(RUN_BENCH).find((x) => x.header.join("|") === header);
  if (!t) throw new Error(`${RUN_BENCH}: no table ${header}`);
  return { header: t.header, rows: t.rows.map((r) => r.map((c) => c.replace(/\[([^\]]+)\]\([^)]+\)/g, "$1"))) };
}
const runSpeed = runTable("Program|1.0.4 s|1.1.0 s|Faster|What it does");

// The commands `kavach --help` lists today; spec 10.5 has the rest, which
// come later.
/** What the first program `kavach new` writes prints, read from its template. */
const firstWords = () => fileFigure("tools/cli/src/project.rs", /fn main\(\) \{\\n {4}print\(\\"([^\\]+)\\"\)/);

const today: [cmd: string, does: string][] = [
  ["kavach new my-app", "make a project: kavach.toml, src/main.kav and a .gitignore"],
  ["kavach run [file.kav] [-- args]", "check and run a file, or the project's src/main.kav"],
  ["kavach run file.kav --fn name", "run one function that takes no arguments instead of main, and print what it gave; with --native as machine code"],
  ["kavach run --dry-run", "show what the program would do, and change nothing: your files are read for real, what it writes stays in memory, and calls that act outside the program are simulated"],
  ["kavach run --native", "compile to machine code first"],
  ["kavach run --watch", "run, and run again each time a .kav file, kavach.toml, an embedded file or a file the program read changes"],
  ["kavach run --hot", "run, and swap in each function changed in a .kav file while the program goes on, keeping its values; --hot --native does it in native code"],
  ["kavach eval \"[3, 1, 2].sort()\"", "work out one expression and print its value"],
  ["kavach build [file.kav] [-o out]", "write an executable"],
  ["kavach build --release", "make a release build: by default only pub functions' contracts and invariants are checked, and a warning stops the build"],
  ["kavach build --bundle", "write the program as an app for this system, with its menu entry or app folder and its icon"],
  ["kavach build --compress [=max]", "write a smaller executable, packed without losing anything; it unpacks itself when it starts"],
  ["kavach build --lib lib.kav", "write a shared library and a C header, for other languages"],
  ["kavach run --tracy, kavach build --tracy", "run or build with Tracy's client, so the Tracy profiler shows spans, tasks and GPU work live"],
  ["kavach add <name> --path <folder>", "add a dependency from a folder; --git <url> with --tag, --branch or --rev for a repository, --unsafe to allow one that uses unsafe code"],
  ["kavach update", "fetch every git dependency again and rewrite kavach.lock"],
  ["kavach test [file.kav]", "run examples, test blocks and generated tests"],
  ["kavach test file.kav --fn name", "run only that function's examples and tests; --test \"name\" runs only that test block"],
  ["kavach test --deep", "many more generated cases, for a run at night or before a release"],
  ["kavach test --keep", "turn each found case that now passes into an example on its function"],
  ["kavach test --real-ai", "also run the test blocks with Ai = real, which ask a real model and cost money; without it they are skipped"],
  ["kavach check [file.kav]", "only check for errors; --format json for tools, with --context the line of code too"],
  ["kavach fmt [files or folders] [--check]", "set the layout of the files given, or of the project's src/ and tests/; --check only lists the ones not formatted"],
  ["kavach fix [files or folders]", "apply the fixes that have one right answer and add no error, to the files given or the whole project: renames of names in the wrong style, a tag checker's fix for its literal, and what is gone from Kavach written the new way, among them"],
  ["kavach audit [--fail-on-unsafe] [--format json]", "list unsafe code, revealed secrets, audited calls, the program's capability use and each package's default capabilities, and each dependency allowed unsafe, which may do anything; --fail-on-unsafe fails when there is unsafe code"],
  ["kavach audit --panics [--format json]", "list every place that can panic, and whether generated tests show it can"],
  ["kavach fix file.kav:line [--option N]", "show the ways to fix a crash on that line, or write one of them in"],
  ["kavach rename <name> <new name>", "rename a declaration and every use of it, checked before it is saved"],
  ["kavach edit replace <name>, kavach edit add-field <type> <field>", "change one declaration by its name, checked before it is saved"],
  ["kavach api check [--against ref]", "list the changes to a library that would break its users since its last release"],
  ["kavach audit verify <log> [--key <public key>]", "check an agent's audit log: each record holds the hash of the one before, and with --key, each is signed by that key"],
  ["kavach approvals", "list the agents' requests that wait for a person"],
  ["kavach approve <id> --as <name>", "approve a waiting request; kavach deny <id> --as <name> [--reason …] refuses it"],
  ["kavach proto file.kav", "print the .proto file for the program's types"],
  ["kavach outline, query, context", "answer questions about the code, for AI assistants"],
  ["kavach read, count <place>", "print or measure one part of the program by its place: a declaration, its body or clauses, or lines"],
  ["kavach edit replace|before|after|delete <place>, move, delete", "change, move or remove a part by its place; every use follows, and nothing is saved that would add an error"],
  ["kavach run|test|check|eval --short, kavach output", "give a short answer, and read the whole output of the last one later"],
  ["kavach do \"<commands>\"", "run several commands in one call, joined by |, && and ;"],
  ["kavach query tokens --format json", "say where each name comes from, as the editor colors it, for tools such as a docs site"],
  ["kavach mcp, kavach lsp", "serve the tools to AI assistants, and errors as you type to editors"],
  ["kavach --version", "print the compiler's version and the commit it was built from"],
  ["kavach version <program>", "print what built an executable: its package's name and version, the compiler's version and commit, and when, for which system and with which options it was built"],
  ["kavach <command> --help", "print that command's usage (-h too); kavach --help prints every command's"],
];

const later = ["kavach repl", "kavach api check", "kavach audit --panics", "kavach edit and kavach rename"];
const help = loadProject("tools/help", ["src/main.kav"]);
const unknown = loadProject("tools/unknown", []);
const onlyTests = loadProject("tools/only-tests", ["prices.kav"]);

// ---------- The kavach Command ----------

export const commandDoc: LessonDoc = {
  lead: "One program, kavach, makes, runs, builds, tests and checks your code.",
  simple: <><C>kavach</C> is like a toolbox with one handle: one program holds every tool. You learn one name, then add a word for the job, such as <C>kavach run</C> or <C>kavach test</C>.</>,
  minutes: 4,
  before: ["start/install"],
  body: (
    <>
      <div className="overflow-x-auto">
        <table className="w-full border-collapse text-[15px]">
          <thead>
            <tr className="border-b border-line text-left text-soft">
              <th className="py-2 pr-4 font-bold">Command</th>
              <th className="py-2 font-bold">Does</th>
            </tr>
          </thead>
          <tbody>
            {today.map(([cmd, does]) => (
              <tr key={cmd} className="border-b border-line align-top">
                <td className="py-2 pr-4"><C>{cmd}</C></td>
                <td className="py-2 text-muted">{does}</td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
      <P>Inside a project, <C>run</C>, <C>build</C>, <C>test</C> and <C>check</C> need no file name: they use <C>src/main.kav</C>.</P>
      <P>
        <C>run</C> and <C>build</C> need a place to start: a <C>fn main</C>, or lines outside any function. A file
        with only tests has none, so <C>run</C> is an error, and <C>kavach test</C> is the command for it:
      </P>
      <CodeBlock code={onlyTests.files[0].code} file="prices.kav" />
      <Terminal session={onlyTests.output ?? ""} />
      <P>Forgot a command&apos;s options? Add <C>--help</C> to it:</P>
      <Terminal session={help.output ?? ""} />
      <P>
        A command <C>kavach</C> doesn&apos;t know names the closest one it does, or the one for the same job another
        tool has: <C>kavach init shop</C> says to write <C>kavach new shop</C>. A known command given arguments it
        doesn&apos;t take prints its own usage, not every command&apos;s. These go to standard error and end with exit
        code 2:
      </P>
      <Terminal session={unknown.output ?? ""} />
      <H2>Exit codes</H2>
      <Table
        header={["Code", "When"]}
        rows={[
          ["`0`", "the command did what it was asked"],
          ["`1`", "it ran and found problems: errors from `check` (or from `run`, `build` or `test` before they start), failed tests, files `fmt --check` finds not formatted, a file that doesn't exist, a wrong setting in `kavach.toml`, a name `kavach new` refuses"],
          ["`2`", "the command line is wrong, so nothing ran: a command `kavach` doesn't know, an option the command doesn't take, an argument missing or extra, a command that isn't built yet"],
          ["`3`", "the program is right, but Kavach couldn't build it: the linker failed, or a library for this system is missing"],
          ["the program's", "`kavach run` ends with the program's own code: `101` for a panic"],
        ]}
      />
      <P>
        <C>kavach run --watch</C> runs the program again each time a file it uses changes, and{" "}
        <C>kavach run --hot</C> swaps in changed functions while it runs, keeping its values. Each time, it says why:
        see <Link href="/docs/tools/the-kavach-command/watch-and-hot/">watch and hot</Link>.
      </P>
      <H2>What the machine does</H2>
      <P>
        <C>run</C>, <C>run --native</C> and <C>build</C> start the same way: the file is read and checked. Then
        they part: the interpreter runs the checked program as it is, Cranelift makes machine code in memory, and
        LLVM makes an executable. Step through one small file, with a <C>gpu fn</C>:
      </P>
      <Explainer id="compiler" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="compiler/driver/src/lib.rs" line={233} symbol="compile" />
        <SrcRef file="compiler/pipeline/src/native.rs" line={38} symbol="build" label="LLVM, else Cranelift" />
        <SrcRef file="compiler/backend/wgsl/src/lib.rs" line={297} symbol="attach" />
        <SrcRef file="compiler/backend/llvm/src/lib.rs" line={179} symbol="opt" />
      </div>
      <Note>Coming later, as spec 10.5 describes: {later.join(", ")}. Until then, each is refused with exit code 2.</Note>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/10-modules-and-packages/05-command-line.md" label="spec 10.5 · command line" />
        <SrcRef file="docs/spec/10-modules-and-packages/05-command-line.md" line={73} label="spec 10.5 · exit codes" />
        <SrcRef file="tools/cli/tests/usage.rs" symbol="an_unknown_command_names_the_closest" line={34} label="unknown commands, tested" />
      </div>
    </>
  ),
};

export const newDoc: LessonDoc = {
  lead: "kavach new my-app makes a project folder you can run at once.",
  simple: <>Like a starter kit, <C>kavach new</C> sets up a folder with everything in place, including a first program that prints a greeting, so you can run it straight away.</>,
  minutes: 1,
  body: (
    <>
      <Terminal commands session={"kavach new my-app\ncd my-app\nkavach run"} />
      <P>
        It writes <C>kavach.toml</C>, a <C>src/main.kav</C> that prints <C>{firstWords()}</C>, and a{" "}
        <C>.gitignore</C> that leaves build output out. The name is lowercase, with <C>-</C> between words. What each
        file is for: <Link href="/docs/tools/project-layout/">Project Layout</Link>.
      </P>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="tools/cli/src/project.rs" symbol="new" label="what kavach new writes" />
      </div>
    </>
  ),
};

const run = loadProject("tools/run", ["src/main.kav"]);
const runFn = loadProject("tools/run-fn", ["src/main.kav"]);
const testFn = loadProject("tools/test-fn", ["src/main.kav"]);
const ONE_FN = "docs/spec/10-modules-and-packages/09-running-code-quickly.md";
const unread = loadProject("tools/args-unread", ["hello.kav"]);
const checked = loadProject("tools/check", ["src/main.kav"]);
const checkedJson = loadProject("tools/check-json", ["src/main.kav"]);

const fixed = loadProject("tools/fix", ["src/main.kav"]);
const fixedErrors = loadProject("tools/fix-errors", ["src/main.kav"]);
// One line per fix; the line that counts them, `src/main.kav: 4 fixes`, is left out.
const fixCount = (fixedErrors.output ?? "").split("\n").filter((l) => l.startsWith("src/main.kav: ") && !/: \d+ fix(es)?$/.test(l)).length;
const fixedGone = loadProject("tools/fix-gone", ["src/main.kav"]);

// What `kavach fix` changes, as spec 12.7 lists it; each row links to the
// page that teaches the mistake.
const fixes: { key: string; mistake: React.ReactNode; writes: React.ReactNode }[] = [
  { key: "dead", mistake: <>An <Link href="/docs/basics/if-else/">else if</Link> or a <Link href="/docs/basics/match/">match arm</Link> that never runs</>, writes: "takes it out" },
  { key: "deprecated", mistake: <>A call to a <Link href="/docs/functions/deprecating-a-function/">deprecated function</Link></>, writes: <>the call its <C>fix</C> says</> },
  { key: "equals", mistake: <Link href="/docs/basics/if-else/"><C>=</C> in a condition</Link>, writes: <C>==</C> },
  { key: "range", mistake: <><Link href="/docs/basics/for-loop/over-a-range/"><C>0..=xs.len()</C></Link> reading <C>xs[i]</C></>, writes: <C>0..xs.len()</C> },
  { key: "odd", mistake: <><C>x % 2 == 1</C>, the odd test that is wrong for negative numbers</>, writes: <C>x % 2 != 0</C> },
  { key: "const", mistake: <>A <C>const</C> that is changed</>, writes: <C>let</C> },
  { key: "uses", mistake: <>A <C>pub</C> function that uses a capability without saying so</>, writes: <>the <C>uses</C> it needs, such as <C>uses Fs.read</C></> },
  { key: "literal", mistake: <>A <Link href="/docs/tools/tagged-literals/">tagged literal</Link> its tag&apos;s checker rejects</>, writes: <>the fix the checker gives, when it gives one</> },
  { key: "names", mistake: <>A <Link href="/docs/basics/syntax/names/">name in the wrong style</Link>, such as <C>totalPrice</C></>, writes: <>the name in the right style, <C>total_price</C>, at the declaration and every use</> },
  { key: "gone", mistake: <>Something gone from Kavach: <C>xs.skip(1)</C> and the other methods that did a slice&apos;s job, text in <C>&quot;&quot;&quot;</C>, <C>Int.parse(s)</C>, <C>var</C>, <C>term.ask</C>, <C>math.mean(xs)</C>, <C>collections.unique(xs)</C> and <C>collections.counts(xs)</C></>, writes: <>the new way: <C>xs[1:]</C>, the text in backticks, <C>Int(s)</C>, <C>let</C>, <C>term.prompt</C>, and the list methods <C>xs.mean(x =&gt; x)</C>, <C>xs.unique()</C> and <C>xs.count_by(x =&gt; x)</C>. A <C>use</C> the fix leaves unused, as <C>use std.math</C> after the last <C>math.mean</C>, is removed too</> },
];
const formatted = loadProject("tools/fmt", ["src/main.kav"]);

export const runDoc: LessonDoc = {
  lead: "kavach run checks a program and runs it at once, like a script. Words after -- go to the program.",
  simple: <><C>kavach run</C> is like pressing play: it checks your program and starts it right away, with no extra steps. It is handy while you are trying things out.</>,
  minutes: 2,
  body: (
    <>
      <CodeBlock code={run.files[0].code} file="src/main.kav" />
      <Terminal session={run.output ?? ""} />
      <P>
        <C>kavach run hello.kav</C> runs one file with no project at all. <C>--native</C> compiles it to machine code
        first, and <C>--dry-run</C> runs it without touching the outside world: see{" "}
        <Link href="/docs/agents/agent-modes/dry-runs/">Dry runs</Link>. <C>--record</C> and <C>--replay</C> keep a
        run&apos;s answers from outside and run it again with them: see{" "}
        <Link href="/docs/tools/the-kavach-command/record-and-replay/">record and replay</Link>.
      </P>
      <P>
        Kavach&apos;s own options come before the file, and the program&apos;s arguments after it. When nothing in the
        program reads its arguments, one after the file is a mistake, so it is an error and nothing runs:
      </P>
      <Terminal session={unread.output ?? ""} />
      <H2>Running one function</H2>
      <P>
        <C>--fn name</C> runs that function instead of <C>main</C>, after the module&apos;s constants, and prints what
        it gave, as <C>print</C> would. A function that gives nothing prints nothing, and the result of one with{" "}
        <C>-&gt; secret T</C> prints as <C>&lt;secret&gt;</C>. It must take no arguments, and the
        program must declare it; otherwise <C>kavach</C> says so and ends with exit code 1:
      </P>
      <CodeBlock code={runFn.files[0].code} file="src/main.kav" />
      <Terminal session={runFn.output ?? ""} />
      <P>With <C>--native</C> before the file, it runs the function as machine code, with the same output.</P>
      <H2>One expression</H2>
      <P>
        <C>kavach eval</C> works out one expression and prints its value, with no file at all. It runs alone, with no
        project and no <C>use</C>. An expression with an error is shown as <C>kavach check</C> shows one, with exit
        code 1:
      </P>
      <Terminal session={specBlockWith("10-modules-and-packages/09-running-code-quickly.md", "10.9", "$ kavach eval")} />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={ONE_FN} label="spec 10.9 · --fn and eval" />
        <SrcRef file="tools/cli/src/eval.rs" line={13} symbol="eval" label="kavach eval" />
        <SrcRef file="tools/cli/tests/one_fn.rs" line={36} symbol="run_fn_runs_one_function_and_prints_its_result" label="tested" />
      </div>
      <H2>How fast kavach run is</H2>
      <P>
        <C>kavach run</C> compiles each function&apos;s body the first time it is called. Since 1.1 that made every
        program measured faster. Both versions ran on the same cores of one Linux server, taking turns; each time is the
        whole run, starting <C>kavach</C> and checking the program included:
      </P>
      <Table header={runSpeed.header} rows={runSpeed.rows} />
      <Note>
        These are times of <C>kavach run</C>, the interpreter. A program built with <C>kavach build</C> is native code,
        a different thing: whether built programs got faster in 1.1 wasn&apos;t measured. How native code compares with
        other languages is on the <Link href="/docs/benchmarks/">benchmarks</Link> page.
      </Note>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={RUN_BENCH} label="the measurements, and how to repeat them" />
        <SrcRef file="docs/architecture/interp-closures.md" label="what made the difference" />
      </div>
    </>
  ),
};

export const testDoc: LessonDoc = {
  lead: "kavach test runs a file's examples and test blocks, then tests it generates from your types and contracts.",
  simple: <><C>kavach test</C> is like a teacher checking homework: it runs the checks you wrote, then makes up more of its own from the rules your code states, to find what you missed.</>,
  minutes: 1,
  body: (
    <>
      <Terminal commands session={"kavach test orders.kav\nkavach test orders.kav --seed 7"} />
      <P>
        <C>--seed</C> repeats a run exactly. How tests come from types and contracts:{" "}
        <Link href="/docs/errors/testing/">Testing</Link>.
      </P>
      <H2>Which tests run</H2>
      <P>With no file, the whole project is tested. A file narrows it down:</P>
      <Table
        header={["Command", "Runs"]}
        rows={[
          ["`kavach test`", "every module of `src/` with its `name.test.kav`, and every file of `tests/`"],
          ["`kavach test src/main.kav`", "the same: the file a program starts at stands for the whole"],
          ["`kavach test src/orders.kav`", "the module `orders` alone, with the tests in `orders.test.kav`"],
          ["`kavach test tests/refund.kav`", "that file alone"],
          ["`kavach test` at a workspace's root", "each member in turn"],
        ]}
      />
      <H2>One function or one test</H2>
      <P>
        <C>--fn name</C> runs that function&apos;s <C>example</C> lines, its found cases and its generated tests, and
        nothing else. A method is named with its type: <C>--fn Order.total</C>. <C>--test name</C> runs only the{" "}
        <C>test</C> block of that name. A name the program doesn&apos;t declare is an error that names it. The sample
        is the one from <Link href="/docs/tools/the-kavach-command/run/#running-one-function">run</Link>:
      </P>
      <Terminal session={testFn.output ?? ""} />
      <P>
        In the editor, a <strong className="text-ink">▶ Run</strong> button above <C>fn main</C> runs{" "}
        <C>kavach run file</C>, one above an <C>example</C> line runs <C>kavach test file --fn name</C> for its
        function, and one above a <C>test</C> block runs <C>kavach test file --test &quot;name&quot;</C>.
      </P>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={ONE_FN} label="spec 10.9 · --fn and --test" />
        <SrcRef file="tools/cli/tests/one_fn.rs" line={70} symbol="test_fn_runs_only_that_functions_tests" label="--fn, tested" />
        <SrcRef file="tools/cli/tests/one_fn.rs" line={104} symbol="test_test_runs_one_block" label="--test, tested" />
        <SrcRef file="tools/lsp/src/run_lenses.rs" line={17} symbol="run_lenses" label="the Run buttons" />
      </div>
    </>
  ),
};

export const checkDoc: LessonDoc = {
  lead: "kavach check finds every error without running anything: quick, and safe to run on any code.",
  simple: <><C>kavach check</C> is like a spell checker for code: it reads your program and lists every mistake without running it, so nothing in the program can happen by accident.</>,
  minutes: 1,
  body: (
    <>
      <Terminal session={checked.output ?? ""} />
      <P>
        Give it one module of a project, and it checks the project with that module in it. <C>kavach test</C> takes
        one the same way:
      </P>
      <Files name="tools/check-module" first={["src/orders.kav", "src/main.kav"]} />
      <P>
        A file with mistakes lists each one with its line, as on every page of this course. They are the same errors
        <C>kavach run</C> stops on. <C>--format json</C> gives one compact line per message, for editors, scripts and AI tools. Every message
        says what to change; see <Link href="/docs/start/reading-errors/">Reading Errors</Link>. With{" "}
        <C>--context</C>, each line also holds <C>source</C>, the line of code the message is about, so a tool or an
        AI assistant needs no second read of the file.
      </P>
      <Terminal session={checkedJson.output ?? ""} />
      <P>
        When the compiler knows a fix, the line carries it as <C>fix</C>: the text to replace, what goes there, and
        whether it is <C>safe</C>. <Link href="/docs/tools/the-kavach-command/fix/">kavach fix</Link> applies every safe
        fix. A typo&apos;s closest name may not be the one you meant, so that fix is not safe.{" "}
        <SrcRef file="tools/ai/tests/tools.rs" label="tested" />
      </P>
      <P>
        Each line&apos;s <C>code</C> says what kind of mistake it is, so a tool can act on the kind without reading the
        wording. The codes stay the same; the wording may change. Every code, and which one a mistake gets:{" "}
        <Link href="/docs/reference/compiler-messages/#message-codes">Compiler Messages</Link>.
      </P>
      <P>
        A file with syntax errors gets only those. A string left open turns the lines after it into text, so later
        checks would only mislead whoever fixes the first error.{" "}
        <SrcRef file="compiler/driver/tests/syntax_first.rs" symbol="syntax_errors_come_alone" line={11} label="tested" />
      </P>
    </>
  ),
};

export const fixDoc: LessonDoc = {
  lead: "kavach fix makes the changes that have one right answer, in the files you name or the whole project, and says what it changed.",
  simple: <>Like a spell checker that corrects only the mistakes with one sure answer, <C>kavach fix</C> fixes those in your files, tells you each change, and leaves the unsure ones for you to decide.</>,
  minutes: 2,
  before: ["tools/the-kavach-command/check"],
  body: (
    <>
      <CodeBlock code={fixed.files[0].code} file="src/main.kav, before" />
      <Terminal session={fixed.output ?? ""} />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>
          The run warns twice: an <Link href="/docs/basics/if-else/">else if that can never be true</Link>, and a{" "}
          <Link href="/docs/basics/match/">match arm that can never match</Link>. Each has one right fix: take it out.
        </li>
        <li><C>kavach fix src</C> takes out both. It prints one line per fix, then how many each file got. Run again, there is <C>nothing to fix</C>, and the program runs without warnings.</li>
        <li>The <C>else</C> after the removed branch stays, joined to the branch before, so <C>grade</C> still has an answer for every score.</li>
      </ul>
      <H2>Errors it fixes too</H2>
      <P>A program that doesn&apos;t compile can be fixed the same way, when each error has one right answer:</P>
      <CodeBlock code={fixedErrors.files[0].code} file="src/main.kav, before" />
      <Terminal session={fixedErrors.output ?? ""} />
      <P>
        <C>kavach check</C> shows only the syntax error, since a file with syntax errors gets only those. <C>kavach
        fix</C> still makes all {fixCount} fixes, and the program runs. Everything <C>kavach fix</C> does today:
      </P>
      <div className="overflow-x-auto">
        <table className="w-full border-collapse text-[15px]">
          <thead>
            <tr className="border-b border-line text-left text-soft">
              <th className="py-2 pr-4 font-bold">The mistake</th>
              <th className="py-2 font-bold">What it writes</th>
            </tr>
          </thead>
          <tbody>
            {fixes.map(({ key, mistake, writes }) => (
              <tr key={key} className="border-b border-line align-top">
                <td className="py-2 pr-4">{mistake}</td>
                <td className="py-2 text-muted">{writes}</td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>A rename leaves two names alone, and says so in a <C>note:</C> line: a <C>pub</C> name, which other files may use, and one whose right spelling is already taken.</li>
        <li><strong className="text-ink">It never makes an edit that adds an error.</strong> A fix that wouldn&apos;t compile where it is, such as a replacement that isn&apos;t imported there, is left, with its message.</li>
        <li>A fix that may be wrong is left to you. A misspelled name has a closest match, but it may not be the one you meant, so only the editor offers &quot;Change to <C>total</C>&quot;, and you choose. The same holds for a <C>let</C> that hides another variable.</li>
        <li>The editor offers every fix one at a time, as quick fixes: see <Link href="/docs/tools/editor-setup/">Editor Setup</Link>.</li>
        <li>Which everyday mistakes it fixes, measured: <Link href="/docs/start/mistakes-caught-before-a-run/">Mistakes Caught Before a Run</Link>.</li>
      </ul>
      <H2>A whole project in one command</H2>
      <P>
        With no file or folder, <C>kavach fix</C> fixes every <C>.kav</C> file in the project&apos;s <C>src/</C> and{" "}
        <C>tests/</C>, and in those of each member of its workspace. So code written for an older Kavach moves to a new
        one in one step. Here are three forms Kavach took away, each an error that says what to write instead:
      </P>
      <CodeBlock code={fixedGone.files[0].code} file="src/main.kav, before" />
      <Terminal session={fixedGone.output ?? ""} />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>Each rewrite keeps the meaning: <C>scores.skip(1)</C> is the slice <C>scores[1:]</C>, and <C>Int.parse(&quot;42&quot;)</C> is <C>Int(&quot;42&quot;)</C>, which fails the same way.</li>
        <li>Text in <C>&quot;&quot;&quot;</C> is written in backticks, with <C>{"\\"}</C>, <C>{"`"}</C> and <C>{"{"}</C> escaped, so it stays the same text.</li>
        <li><C>std.matrix</C> and <C>Matrix</C> need a person&apos;s choice, so <C>kavach fix</C> leaves them, with their message.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/12-maintainability.md" line={225} label="spec 12.7 · what is gone, fixed in one command" />
        <SrcRef file="tools/cli/src/fix.rs" line={13} symbol="pub(crate) fn fix" label="kavach fix" />
        <SrcRef file="tools/lsp/src/gone.rs" line={17} symbol="pub(crate) fn fix" label="the fixes for what is gone" />
        <SrcRef file="tools/cli/tests/fix.rs" line={64} symbol="a_workspace_is_fixed_in_one_command" label="a workspace, tested" />
      </div>
    </>
  ),
};

// ---------- Formatter ----------

export const formatterDoc: LessonDoc = {
  lead: "kavach fmt lays out every file the same way. It has no options, so teams never argue about style.",
  simple: <><C>kavach fmt</C> is like a newspaper&apos;s house style: every file is laid out the same way, with the same spacing, so nobody has to think or argue about it.</>,
  minutes: 3,
  before: ["tools/the-kavach-command"],
  body: (
    <>
      <CodeBlock code={formatted.files[0].code} file="src/main.kav, before" />
      <Terminal session={formatted.output ?? ""} />
      <P>
        After <C>kavach fmt</C>, the body is indented 4 spaces, and the two blank lines in a row become one. It sets
        only the layout of lines, never what is on them, so it never renames: <C>totalPrice</C> is still there, and{" "}
        <Link href="/docs/tools/the-kavach-command/fix/">kavach fix</Link> renames it, with every use. What{" "}
        <C>kavach fmt</C> sets:
      </P>
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>4 spaces for each open <C>{"{"}</C>, <C>[</C> or <C>(</C>; several opened on one line count once.</li>
        <li>One more level for a line that continues the one before, such as a line starting with <C>.</C> in a chain. Several such lines in a row each get the same one level, not one more each.</li>
        <li>A comment line is indented like the code below it.</li>
        <li>No spaces at line ends, at most one blank line in a row, none just inside <C>{"{ … }"}</C>, and one newline at the end of the file.</li>
        <li>Text written over several lines is never changed.</li>
      </ul>
      <P>
        <C>--check</C> changes nothing: it lists the files that aren&apos;t formatted and fails, for a check before
        code is merged. Without files or folders, <C>kavach fmt</C> formats the project&apos;s <C>src/</C> and{" "}
        <C>tests/</C>; given some, it formats those <C>.kav</C> files, and every one in those folders. An option it
        doesn&apos;t know, or a path that is neither a <C>.kav</C> file nor a folder, is an error, and nothing is
        written.
      </P>
      <P>
        A file with syntax errors is left unchanged, its errors are reported, and <C>kavach fmt</C> ends with exit
        code 1: the formatter never guesses at code it can&apos;t read. An empty file stays empty.
      </P>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/12-maintainability.md" label="spec 12.7 · one way to write it" />
        <SrcRef file="docs/spec/10-modules-and-packages/05-command-line.md" label="spec 10.5 · kavach fmt" />
        <SrcRef file="tools/cli/tests/fmt.rs" label="tested" />
      </div>
    </>
  ),
};

// ---------- Editor Setup ----------
