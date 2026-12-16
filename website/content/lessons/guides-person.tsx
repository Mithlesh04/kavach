import Link from "next/link";
import { CodeBlock } from "@/components/code-block";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import { Terminal } from "@/components/terminal";
import type { LessonDoc } from "@/lib/chapter";
import { guideProject } from "./guide-parts";
import { H2, Note, P } from "./parts";

// ---------- Guides › An Agent That Asks a Person ----------
//
// guides/invoice-approvals.project: a person in the loop from start to
// end. The agent asks, the program ends and starts again, a person
// approves at the terminal, another refuses, nobody answers, and a small
// web service takes answers.

const main = "src/main.kav";
const desk = guideProject("invoice-approvals", [main, "src/office.kav", "src/main.test.kav", "src/office.test.kav", "kavach.toml"]);
const list = "m-0 flex list-disc flex-col gap-1.5 pl-5";

export const guidePersonDoc: LessonDoc = {
  lead: "One task from start to finish: an agent that pays invoices, and asks a person about the large ones. The person approves or refuses at the terminal or from a web page, and the request survives a restart.",
  simple: <>Think of an office where small bills are paid at once, and a large one goes into a tray until a manager signs it. The tray stays there overnight, with the lights off. Here the program is the office, and the tray is a folder.</>,
  minutes: 12,
  before: ["agents/agents/approve", "guides/build-an-agent-with-limits-and-approvals"],
  body: (
    <>
      <H2>1. The agent</H2>
      <CodeBlock code={desk.piece(main, "capability Bank")} file={main} />
      <CodeBlock code={desk.piece(main, "agent Cashier")} file={main} />
      <ul className={list}>
        <li>Up to 5,000, the agent pays alone. Above that, <C>finance</C> must say yes. Above 50,000, the <C>director</C> must say yes too.</li>
        <li>Above 100,000, nobody is asked: the limit refuses the payment.</li>
        <li>The director has 2 seconds here, so that this page can show what happens when nobody answers. In real life, write <C>within 2.days</C>.</li>
        <li><C>Bank</C> has <Link href="/docs/agents/your-own-capabilities/methods-with-their-own-code/">its own code</Link>, which only prints. A real one would call the bank.</li>
      </ul>
      <H2>2. A small invoice</H2>
      <CodeBlock code={desk.piece(main, "fn pay(bot")} file={main} />
      <Terminal session={desk.said("run src/main.kav pay --id 1 --amount 400")} />
      <H2>3. A large one waits, and the program ends</H2>
      <P>
        This command sends an invoice of 7,000 and then ends the program, as a nightly job would. Nobody has answered
        yet. The request and the invoice stay in the project&apos;s <C>agents</C> folder:
      </P>
      <Terminal session={desk.said("run src/main.kav send --id 2 --amount 7000")} />
      <P>
        <C>Cashier-2-1</C> is the request&apos;s number: the agent, the second event, its first call. The{" "}
        <C>approval needed</C> line goes to standard error, so it is shown after the rest on this page. The program
        printed it first.
      </P>
      <H2>4. A person approves</H2>
      <P>
        Anyone at the project can list what waits with <C>kavach approvals</C>, and answer. No program has to be running:
      </P>
      <Terminal session={desk.said("approve Cashier-2-1 --as maria")} />
      <P>The next time the program starts the agent, it goes on where it was, and pays:</P>
      <Terminal session={desk.said("run src/main.kav resume")} />
      <H2>5. A person refuses</H2>
      <P>
        A program can take the answer too. <C>agents.waiting()</C> lists the requests, and <C>agents.answer</C> answers
        one. This command plays both sides, the agent and the person:
      </P>
      <CodeBlock code={desk.piece(main, "fn desk")} file={main} />
      <Terminal session={desk.said("run src/main.kav desk --id 3 --amount 8000 --answer no")} />
      <P>The refusal is an ordinary error, with the rule and the reason. The bank was never called.</P>
      <H2>6. Nobody answers</H2>
      <P>
        An invoice of 60,000 needs two people. Here finance says yes, and the director doesn&apos;t answer in time. No
        answer means no:
      </P>
      <Terminal session={desk.said("run src/main.kav desk --id 4 --amount 60000")} />
      <H2>7. Answers from a web page or a chat</H2>
      <P>
        People rarely sit at a terminal. This small service lists the requests and takes answers as JSON, so a web page
        or a chat bot can show them with two buttons:
      </P>
      <CodeBlock code={desk.file("src/office.kav")} file="src/office.kav" />
      <ul className={list}>
        <li><strong className="text-ink">Who may answer is yours to check.</strong> Here one key stands for one person, Maria. With several people, look up who signed in, and give that name as <C>by</C>: it goes into the audit log.</li>
        <li>The key comes from the environment, <C>OFFICE_KEY</C>, and <C>crypto.equal</C> compares it without giving hints by its timing.</li>
        <li>An agent can never approve its own requests: <C>Approvals</C> is refused in a <C>can</C>.</li>
        <li>The service listens on this machine only. Put it behind HTTPS before others use it: see <Link href="/docs/networks/http/serving/">Serving</Link>.</li>
      </ul>
      <H2>8. Test it</H2>
      <P>
        A test answers the requests itself, with <C>approvals: [yes, no]</C>, in order. It never waits, and never asks a real
        person:
      </P>
      <CodeBlock code={desk.file("src/main.test.kav")} file="src/main.test.kav" />
      <CodeBlock code={desk.file("src/office.test.kav")} file="src/office.test.kav" />
      <Terminal session={desk.said("test --seed 7")} />
      <Note>
        Agents are <Link href="/docs/tools/stable-and-experimental/">experimental</Link> in 1.0: a later version may
        change how they are written.
      </Note>
      <H2>The whole program</H2>
      <CodeBlock code={desk.file(main)} file={main} />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/08-capabilities-and-agents/03-agents.md" label="spec 8.3 · approvals" />
        <SrcRef file="docs/spec/14-standard-library/16-agents.md" label="spec 14.16 · answering in code" />
        <SrcRef file="website/content/samples/guides/invoice-approvals.project/runs" label="the commands this page runs" />
      </div>
    </>
  ),
};
