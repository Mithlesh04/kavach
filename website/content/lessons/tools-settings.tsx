import { CodeBlock } from "@/components/code-block";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import { Terminal } from "@/components/terminal";
import type { LessonDoc } from "@/lib/chapter";
import { loadProject } from "@/lib/samples";
import { specBlock, specBlockWith, specTables, type SpecTable } from "@/lib/spec-tables";
import Link from "next/link";
import { Ex, H2, Note, P } from "./parts";
import { Cell, Table } from "./spec-table";

const CH10 = "10-modules-and-packages";
/** The file of one section of spec chapter 10. */
const SPEC = (file: string) => `${CH10}/${file}`;

// ---------- Project Layout ----------

const layoutRows: [string, string, string][] = [
  ["kavach.toml", "The project's name, version and settings", "yes"],
  ["kavach.lock", "Exact versions of the packages used (written by Kavach)", "yes"],
  ["src/", "Your code; main.kav for a program, lib.kav for a library", "yes"],
  ["src/orders.test.kav", "The hand-written tests of orders.kav, beside it, if it has any", "yes"],
  ["tests/", "Tests that tell a story across many modules, if any", "yes"],
  ["tests/found/", "Failing inputs kavach test found, replayed on every run (written by Kavach)", "yes"],
  ["kavach_modules/", "Fetched dependencies, one folder per package (written by Kavach; kavach.lock is enough to fetch them again)", "never"],
  [".kavach/", "Build output and caches: the executable lands in .kavach/bin/, and the files a build makes on the way in .kavach/tmp/", "never"],
];

const created = loadProject("tools/settings", ["kavach.toml", "src/main.kav"]);
const ownLayout = loadProject("projects/layout", ["kavach.toml", "app/start.kav", "app/orders.kav", "checks/two-orders.kav"]);
const typo = loadProject("tools/settings-typo.fails", ["kavach.toml"]);

export const layoutDoc: LessonDoc = {
  lead: "A project is a folder: kavach.toml at the top, your code in src/, and build output in .kavach/, never committed.",
  simple: <>A project folder is like a well-ordered desk: the settings sheet, <C>kavach.toml</C>, on top, your code in the <C>src/</C> drawer, and what Kavach makes for you in <C>.kavach/</C>, which you don&apos;t save with your code.</>,
  minutes: 4,
  before: ["tools/modules"],
  body: (
    <>
      <CodeBlock code={specBlock(SPEC("03-project-layout.md"), "10.3")} file="my-app/" lang="text" />
      <H2>What each part is, and what to commit</H2>
      <Table header={["Path", "What it is", "Commit it?"]} rows={layoutRows} />
      <H2>Start one</H2>
      <P><C>kavach new</C> makes the folder, a first <C>kavach.toml</C>, a <C>src/main.kav</C>, and a <C>.gitignore</C> that leaves <C>.kavach/</C> out:</P>
      <Terminal commands session={"kavach new my-app\ncd my-app\nkavach run"} />
      <P>Inside a project, <C>kavach run</C>, <C>build</C>, <C>test</C> and <C>check</C> need no file name: they use <C>src/main.kav</C>.</P>
      <H2>A layout of your own</H2>
      <P>
        This is the layout <C>kavach new</C> makes, and most projects keep it. If yours has other folders, say so
        under <C>[layout]</C> in <C>kavach.toml</C>. Leave out a key and it has the usual value:
      </P>
      <CodeBlock code={ownLayout.files[0].code} file="kavach.toml" lang="toml" also={ownLayout.files.slice(1)} />
      <Terminal session={ownLayout.output ?? ""} />
      <Table
        header={["Key", "What it says", "Default"]}
        rows={[
          ["`source`", "the folder of the program's modules; `\".\"` for a small project with its files beside `kavach.toml`", "`\"src\"`"],
          ["`main`", "the file a program starts at, in the source folder", "`\"main.kav\"`"],
          ["`lib`", "the root file of a library, in the source folder", "`\"lib.kav\"`"],
          ["`tests`", "the folder of tests across modules, and of `found/`", "`\"tests\"`"],
        ]}
      />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>Every command follows it, and so do the editor and the tools for AI.</li>
        <li>The names of modules stay short: <C>app/orders.kav</C> is the module <C>orders</C>.</li>
        <li>A path is written with <C>/</C> and stays inside the project. What a key names must be there, so a misspelled folder is an error. Only <C>tests</C> may be missing.</li>
        <li>A package you use has its own layout, so you write nothing about it.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={`docs/spec/${SPEC("03-project-layout.md")}`} label="spec 10.3 · a layout of your own" />
        <SrcRef file="docs/decisions/0305-a-project-sets-its-own-layout.md" label="decision 0305" />
      </div>
      <div><SrcRef file={`docs/spec/${SPEC("03-project-layout.md")}`} label="spec 10.3 · project layout" /></div>
    </>
  ),
};

// ---------- Settings ----------

export const settingsDoc: LessonDoc = {
  lead: "Every setting a project can have, with its values and its default: kavach.toml, then environment variables.",
  simple: <><C>kavach.toml</C> is like a form with boxes for your project&apos;s choices. Leave a box empty and the usual choice is used; write in a box that doesn&apos;t exist, and Kavach tells you, so a typo is never missed.</>,
  minutes: 6,
  before: ["tools/project-layout"],
  body: (
    <>
      <P>A project&apos;s settings live in <C>kavach.toml</C>, next to <C>src/</C>. Leave a setting out and its default applies:</P>
      <CodeBlock code={created.files[0].code} file="kavach.toml" lang="toml" />
      <P>
        A key or section that isn&apos;t in the tables below is an error, and the message lists the names the section
        does have, so a typo can&apos;t be ignored silently. Every command that reads <C>kavach.toml</C> (<C>run</C>,{" "}
        <C>build</C>, <C>test</C>, <C>check</C> and the others) checks it first, and the error ends with the file,
        line and column:
      </P>
      <CodeBlock code={typo.files[0].code} file="kavach.toml" lang="toml" output={typo.output} outcome="refused" />
      <SettingsTables />
      <P>
        Paths in <C>kavach.toml</C> are relative to the folder it is in. The file is written in TOML 1.0, all of it:
        dotted keys (<C>package.name = &quot;my-app&quot;</C>), inline tables and numbers such as <C>1_000</C> work
        too. <C>[build.release]</C> is read only by{" "}
        <Link href="/docs/tools/the-kavach-command/build/#debug-and-release-builds">kavach build --release</Link>.
      </P>
      <P>
        <C>[run]</C>&apos;s keys (<C>cores</C>, <C>threads</C>, <C>gpu</C>, <C>watch_nan</C>) are read when the program
        is compiled: <C>kavach build</C> writes them into the program, which doesn&apos;t read <C>kavach.toml</C> when it
        starts. The environment variables that win over them, <C>KAVACH_CORES</C> and <C>KAVACH_GPU</C>, are read when
        it starts.
      </P>
      <P>
        How <C>[build]</C> is used: <C>version_flag</C>, <C>icon</C> and <C>console</C> in{" "}
        <Link href="/docs/tools/the-kavach-command/build/">kavach build</Link>; <C>display_name</C>, <C>company</C>,{" "}
        <C>copyright</C>, <C>categories</C>, <C>identifier</C>, <C>url_schemes</C>, <C>file_types</C> and the{" "}
        <C>[package]</C> <C>description</C> in{" "}
        <Link href="/docs/tools/shipping-an-app/">Shipping an App</Link>.
      </P>
      <H2>Environment variables</H2>
      <P>Set in the shell before running a program, for one run, instead of in a file:</P>
      <Table {...envTable(0)} />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={`docs/spec/${SPEC("11-settings-reference.md")}`} label="spec 10.11 · settings reference" />
        <SrcRef file="compiler/driver/tests/settings.rs" label="the test that keeps this table true" />
      </div>
    </>
  ),
  deeper: (
    <>
      <P>For work on the compiler itself: these print what a pass did, or turn one off.</P>
      <Table {...envTable(1)} />
      <P>
        A test keeps the passes honest: it builds the conformance programs, examples and benchmarks with{" "}
        <C>KAVACH_PASSES=none</C> and checks that each behaves as with every pass. By default it runs a part of
        them; <C>KAVACH_PASSES_OFF_ALL=1</C> runs all.
      </P>
      <SrcRef file="tools/cli/tests/passes_off.rs" label="the passes-off test" />
    </>
  ),
};

function envTable(i: number): SpecTable {
  const tables = specTables(SPEC("11-settings-reference.md"), "10.11").filter((t) => t.heading === "Environment variables");
  if (!tables[i]) throw new Error(`spec 10.11: no environment table ${i}`);
  return tables[i];
}

/** The kavach.toml table of spec 10.11, one small table per section. */
function SettingsTables() {
  const toml = specTables(SPEC("11-settings-reference.md"), "10.11").find((t) => t.heading === "kavach.toml");
  if (!toml || toml.header.join("|") !== "Section|Key|Values|Default|Spec") {
    throw new Error("spec 10.11: the kavach.toml table changed shape; update the Settings page");
  }
  const sections = [...new Set(toml.rows.map((r) => r[0]))];
  return (
    <>
      {sections.map((s) => (
        <section key={s} aria-label={s} className="flex flex-col gap-2">
          <h3 className="m-0 font-mono text-[17px] font-bold"><Cell text={s} /></h3>
          <Table header={["Key", "Values", "Default", "Spec"]} rows={toml.rows.filter((r) => r[0] === s).map((r) => r.slice(1))} />
        </section>
      ))}
    </>
  );
}

// ---------- Environment Variables ----------

const envVars = loadProject("env/vars", ["kavach.toml", "src/main.kav"]);
const envList = loadProject("env/list.fails", ["kavach.toml"]);
const dotenv = loadProject("env/dotenv", ["kavach.toml", "shop.env", "src/main.kav"]);
const badLine = loadProject("env/bad-line", ["kavach.toml", "shop.env", "src/main.kav"]);
const cores = loadProject("env/cores", ["src/main.kav"]);

export const envDoc: LessonDoc = {
  lead: "env(name) reads an environment variable. Its value is a secret, so it can't be printed by mistake. A .env file, kavach.toml or --env can give the values.",
  simple: <>Environment variables are like notes the computer hands a program when it starts: which port to use, which key to send. Keys are private, so Kavach seals every such note: the program opens one only by writing <C>reveal</C>, on purpose.</>,
  minutes: 5,
  before: ["tools/settings", "agents/secrets"],
  body: (
    <>
      <P>
        <C>env</C> needs the <C>Env</C> capability, and it fails when the variable isn&apos;t set. What it gives is a{" "}
        <Link href="/docs/agents/secrets/">secret</Link>, because keys and passwords usually come this way:
      </P>
      <Ex name="env/secret.fails" />
      <P>A value that isn&apos;t secret, such as a port, is opened with <C>reveal</C>, where review can see it:</P>
      <CodeBlock code={envVars.files[0].code} file="kavach.toml" lang="toml" />
      <CodeBlock code={envVars.files[1].code} file="src/main.kav" />
      <Terminal session={envVars.output ?? ""} />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><strong className="text-ink">Values are text,</strong> as environment variables are on every system: <C>8080</C> in <C>[env.vars]</C> arrives as <C>&quot;8080&quot;</C>. The program converts it: <C>Int(…)</C>, <C>Bool(…)</C>, or <C>split</C> for a list written as text.</li>
        <li><C>--env NAME=value</C> beats <C>[env.vars]</C>: here the port became 9000 for one run.</li>
        <li>A variable that isn&apos;t set fails, and <C>catch</C> gives a default, as <C>SHOP_MODE</C> does.</li>
      </ul>
      <P>A list or a table in <C>[env.vars]</C> is refused, since a variable holds only text:</P>
      <CodeBlock code={envList.files[0].code} file="kavach.toml" lang="toml" output={envList.output} outcome="refused" />
      <P>Without a value and without a default, the program ends with an error that names the variable:</P>
      <Ex name="env/missing.fails" />
      <H2>A .env file</H2>
      <P>
        A <C>.env</C> file beside <C>kavach.toml</C> gives a program its variables without setting them in the shell.
        Never commit it: <C>kavach new</C> puts it in <C>.gitignore</C>.
      </P>
      <CodeBlock code={specBlockWith(SPEC("13-environment-variables.md"), "10.13", "GREETING=")} file=".env" lang="text" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>Lines are <C>NAME=value</C>; <C>export NAME=value</C> works too. <C>#</C> starts a comment line. A value in double quotes may hold <C>{"\\n"}</C>, <C>{"\\\""}</C> and <C>{"\\\\"}</C>; in single quotes it is taken as written. Nothing is expanded: <C>$HOME</C> stays as written.</li>
        <li>
          Any other line is an error that names the file and the line. It is reported the first time the program
          reads a variable, under <C>kavach run</C> and <C>kavach test</C> as in a built program, and ends the
          program with exit code 2. A program that never calls <C>env</C> never sees it.
        </li>
        <li>
          The file is UTF-8 text. Any other kind, such as the UTF-16 that <C>&gt;</C> writes in Windows PowerShell 5, is
          an error that says so.
        </li>
        <li>
          <C>kavach build</C> writes its copy to <C>.kavach/bin/.env</C>, beside the program. It never replaces a{" "}
          <C>.env</C> there that it didn&apos;t write: the build stops and says so, or, when that file is the
          project&apos;s own, the program reads it.
        </li>
        <li>Another file: <C>--env-file &lt;path&gt;</C>, or <C>file</C> in <C>[env]</C>. A dependency&apos;s <C>.env</C> is never read.</li>
      </ul>
      <CodeBlock code={specBlockWith(SPEC("13-environment-variables.md"), "10.13", "[env]")} file="kavach.toml" lang="toml" />
      <P>Here <C>[env]</C> names <C>shop.env</C>, which shows how a value is read:</P>
      <CodeBlock code={dotenv.files[0].code} file="kavach.toml" lang="toml" />
      <CodeBlock code={dotenv.files[1].code} file="shop.env" lang="text" />
      <CodeBlock code={dotenv.files[2].code} file="src/main.kav" output={dotenv.output} />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>Spaces around the <C>=</C> and the value are trimmed.</li>
        <li>A <C>#</C> after a value is part of it, not a comment: <C>PORT=8080 # web</C> gives <C>&quot;8080 # web&quot;</C>.</li>
        <li>A name given twice keeps its last value.</li>
        <li>A file that <C>[env] file</C> or <C>--env-file</C> names must be there: a missing one is an error. A missing <C>.env</C> is not.</li>
        <li>One file run outside a project reads no <C>.env</C>. When the one beside it sets the variable that is missing, the error says so, and names the <C>--env-file</C> that reads it.</li>
      </ul>
      <P>
        Here the second line of <C>shop.env</C> has no <C>=</C>. The file is read the first time the program reads a
        variable, so <C>starting</C> is printed first. Then that <C>env</C> call stops the program with exit code 2,
        and an error that names the file and the line. A program that never calls <C>env</C> never sees it:
      </P>
      <CodeBlock code={badLine.files[1].code} file="shop.env" lang="text" />
      <CodeBlock code={badLine.files[2].code} file="src/main.kav" />
      <Terminal session={badLine.output ?? ""} />
      <SrcRef file="docs/spec/10-modules-and-packages/13-environment-variables.md" line={23} symbol="Any other line is an error" label="spec 10.13 · a wrong line" />
      <H2>Which value wins</H2>
      <P>Strongest first:</P>
      <ol className="m-0 flex list-decimal flex-col gap-1.5 pl-5">
        <li><C>--env</C> given to <C>kavach run</C> or <C>kavach test</C>;</li>
        <li>the real environment: the shell, <C>docker run -e</C>, a service manager;</li>
        <li><C>[env.vars]</C> in <C>kavach.toml</C>;</li>
        <li>the <C>.env</C> file.</li>
      </ol>
      <P>So the place a built program runs always has the last word.</P>
      <P>
        A <C>test</C> block is apart: it sees only what <C>--env</C> gives, so a test never finds a key by chance. It
        sets its own variables, which win over <C>--env</C>, or asks for the real environment: see{" "}
        <Link href="/docs/errors/testing/test-blocks/#a-test-s-environment-is-empty">a test&apos;s environment</Link>.
      </P>
      <H2>Built programs</H2>
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>kavach build</C> copies the file, with <C>[env.vars]</C> and <C>--env</C> written into it, beside the executable: <C>.kavach/bin/.env</C>. Its values are never compiled in, since an executable is shared and copied. <C>--no-env-file</C> builds without one.</li>
        <li>The executable reads that file the first time it reads a variable, so a program that never calls <C>env</C> pays nothing for it. A file it can&apos;t read, or a wrong line in it, ends the program there with exit code 2.</li>
        <li>The variable <C>KAVACH_ENV_FILE</C> names another file, so a container can keep it elsewhere. A relative path is read from the folder the program runs in, not the executable&apos;s.</li>
      </ul>
      <Terminal commands session={specBlockWith(SPEC("13-environment-variables.md"), "10.13", "kavach run --env-file")} />
      <Note>
        <C>[env.vars]</C> is committed with <C>kavach.toml</C>, so it is for settings such as a log level, never for
        keys. Keys go in <C>.env</C>, or in the real environment where the program runs. The AI key of{" "}
        <C>ask</C> is found the same way, <C>.env</C> included: see{" "}
        <Link href="/docs/agents/ask/choosing-the-model/">Choosing the model</Link>.
      </Note>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={`docs/spec/${SPEC("13-environment-variables.md")}`} label="spec 10.13 · environment variables" />
        <SrcRef file="docs/decisions/0084-environment-variables-and-granted-capabilities.md" label="decision 0084" />
        <SrcRef file="tools/cli/tests/env_files.rs" symbol="programs_read_the_dot_env_file" line={32} label="every source and the built copy, tested" />
        <SrcRef file="tests/conformance/10-modules/env-values-are-secret.kav" label="secret, tested" />
      </div>
      <H2>Variables Kavach reads</H2>
      <P>
        Some variables are for Kavach itself, not for your code: <C>KAVACH_CORES</C> caps the cores a program uses,
        and <C>KAVACH_SERIAL</C>, set to anything, means one core and wins over <C>KAVACH_CORES</C>. Every one is
        listed in <Link href="/docs/tools/settings/">Settings</Link>. They are read from the real environment when the
        program starts: set in a <C>.env</C> file or <C>[env.vars]</C>, they are only text for <C>env</C> to read, and
        change nothing. For those places, <C>[run]</C> has settings for the cores and the GPU. <C>KAVACH_CORES</C> must be a whole number, 1
        or more: 0, or a value that isn&apos;t a whole number, stops the program at its start, before <C>main</C> runs, with an error that names it and exit code 2:
      </P>
      <CodeBlock code={cores.files[0].code} file="src/main.kav" />
      <Terminal session={cores.output ?? ""} />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={`docs/spec/${SPEC("11-settings-reference.md")}`} label="spec 10.11 · environment variables" />
        <SrcRef file="tools/cli/tests/cores_asked.rs" line={12} symbol="a_wrong_core_count_stops_the_program_at_its_start" label="a wrong KAVACH_CORES, tested" />
      </div>
    </>
  ),
};

// ---------- Editions ----------

const edition = loadProject("tools/edition.fails", ["kavach.toml"]);

export const editionsDoc: LessonDoc = {
  lead: "Code that compiles today keeps compiling. A change that would break old code comes in a new edition, which each package chooses.",
  simple: <>An edition is like the rules of a board game printed on its box: a newer box can change the rules, but your old game is still played by the rules on its own box.</>,
  minutes: 2,
  before: ["tools/settings"],
  body: (
    <>
      <P>
        A package names its edition in <C>kavach.toml</C>. <C>kavach new</C> writes the newest one:
      </P>
      <CodeBlock code={specBlock(SPEC("08-editions.md"), "10.8")} file="kavach.toml" lang="toml" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>Packages on different editions work together in one program.</li>
        <li>Editions come out rarely, every few years, and only with a tool that upgrades code to the new one.</li>
        <li><C>2026</C> is the first and, so far, the only edition.</li>
        <li>A package that names no edition counts as <C>2026</C>, so a later edition never changes it.</li>
      </ul>
      <P>An edition Kavach doesn&apos;t have is an error that names the ones it has:</P>
      <CodeBlock code={edition.files[0].code} file="kavach.toml" lang="toml" output={edition.output} outcome="refused" />
      <SrcRef file={`docs/spec/${SPEC("08-editions.md")}`} label="spec 10.8 · editions" />
    </>
  ),
};
