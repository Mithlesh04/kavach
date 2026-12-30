import Link from "next/link";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import { Terminal } from "@/components/terminal";
import type { LessonDoc } from "@/lib/chapter";
import { loadProject } from "@/lib/samples";
import { Ex, Files, H2, Note, P } from "./parts";
import { Table } from "./spec-table";

const audited = loadProject("agents/audit-cmd", ["src/main.kav"]);

// ---------- Secrets ----------

export const secretsDoc: LessonDoc = {
  lead: "Mark a field secret, and the compiler follows its value everywhere: it can't reach print, text, prompts, errors, logs or JSON unless you write reveal().",
  simple: <>Marking a value <C>secret</C> is like sealing it in an envelope marked &quot;private&quot;: it can&apos;t be printed, logged or sent to an AI by mistake. To open it, you must write <C>reveal()</C> on purpose.</>,
  minutes: 4,
  before: ["types/records"],
  body: (
    <>
      <Ex name="agents/secret-print.fails" />
      <P>A secret value must not flow into:</P>
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>print</C>, <C>debug</C> or text with <C>{"{…}"}</C> in it,</li>
        <li>a prompt for <C>ask</C>, where it would leave for the model&apos;s provider,</li>
        <li>an error message, the audit log or any log,</li>
        <li>JSON: <C>json.stringify</C> writes a secret field as <C>&quot;&lt;secret&gt;&quot;</C>, its value never.</li>
      </ul>
      <P>Into a prompt, refused before the program runs:</P>
      <Ex name="agents/sub-secret.fails" />
      <Note>
        A card number in a prompt is a leak to a third party; a token in a log is a leak to everyone who reads logs.
        Kavach stops both when compiling, not after the leak.
      </Note>
      <P>
        A value read from the environment with <C>env(name)</C> is a secret too, since keys and passwords usually come
        that way: see <Link href="/docs/tools/environment-variables/">Environment Variables</Link>. One written in
        the program gets a warning: see{" "}
        <Link href="/docs/agents/secrets/keys-in-the-program/">Keys in the program</Link>.
      </P>
      <P>
        It isn&apos;t only for text. A number, a list, a dict, a record of your own or a function can be secret too:
        see <Link href="/docs/agents/secrets/secret-of-any-type/">Secret of Any Type</Link>. And it stays secret in another task, thread or process: see{" "}
        <Link href="/docs/agents/secrets/secrets-and-tasks/">Secrets and Tasks</Link>.
      </P>
      <P>
        The error of a conversion and the message of a panic are covered too: see{" "}
        <Link href="/docs/agents/secrets/errors-and-panics/">Errors and panics</Link>.
      </P>
    </>
  ),
  quiz: [
    {
      type: "choice",
      prompt: <>You really must show part of a secret once. What do you write?</>,
      options: ["reveal(value): easy to spot in review, and listed by kavach audit", "Nothing special: print it", "Turn secrets off in kavach.toml"],
      answer: 0,
      explain: "Revealing is allowed, but never silent.",
    },
  ],
};

export const secretFieldsDoc: LessonDoc = {
  lead: "secret before a field marks it. Logs show such a field as <secret>.",
  simple: <>Like a form where one box is blacked out on every copy: the log shows all the other fields, but the secret one appears only as <C>&lt;secret&gt;</C>.</>,
  minutes: 2,
  body: (
    <>
      <Ex name="agents/sub-log" />
      <P>The rest of the record is logged as usual, so the entry is still useful. Only the card is hidden.</P>
      <P>
        The card is a <C>String</C> here, but a field of any type can be <C>secret</C>:{" "}
        <Link href="/docs/agents/secrets/secret-of-any-type/">a table of them all</Link>.
      </P>
      <P>JSON hides it the same way:</P>
      <Ex name="json/sub-secret" />
      <H2>In a union&apos;s variant</H2>
      <P>
        A field of a <Link href="/docs/types/unions/">union</Link>&apos;s variant may be <C>secret</C> too. It prints
        and goes into JSON as <C>&lt;secret&gt;</C>, and a function that takes a <C>secret</C> parameter may be given
        it:
      </P>
      <Ex name="agents/secret-variant" />
      <P>A name a <C>match</C> takes from a secret field is a secret, so it can&apos;t go into text:</P>
      <Ex name="agents/secret-variant-match.fails" />
      <H2>Secret is part of the type</H2>
      <P>
        A <Link href="/docs/types/types-made-from-other-types/">type made from a record</Link> keeps its secret
        fields. So <C>User only password</C> and <C>(password: String)</C> are two types, and neither fits where the
        other is expected. Otherwise passing a user on as another type would make the password plain:
      </P>
      <Ex name="made/secret.fails" />
      <P>
        To let it through on purpose, make the record yourself:{" "}
        <C>show((password: reveal(anna.password)))</C>.
      </P>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/02-types/11-secret-fields.md" label="spec 2.11 · secret fields" />
        <SrcRef file="tests/conformance/08-capabilities/union-fields-can-be-secret.kav" label="variant fields, tested" />
        <SrcRef file="tests/conformance/08-capabilities/union-secret-fields-stay-secret.kav" label="match, tested" />
        <SrcRef file="docs/decisions/0292-a-secret-field-is-part-of-the-type.md" label="decision 0292" />
        <SrcRef file="tests/conformance/02-types/a-secret-field-fits-no-plain-one.kav" label="part of the type, tested" />
      </div>
    </>
  ),
};

export const secretParamsDoc: LessonDoc = {
  lead: "A secret can go to a parameter that is secret itself, and nowhere else.",
  simple: <>A secret can only be handed to someone who promises to keep it secret too. A parameter marked <C>secret</C> is that promise; an ordinary parameter can&apos;t take it, and a copy of a secret is a secret as well.</>,
  minutes: 3,
  body: (
    <>
      <Ex name="agents/secret-param" />
      <P>
        Inside <C>charge</C>, <C>card</C> is a secret like the field it came from. So is a variable set from a
        secret: here <C>c</C> is, and an ordinary parameter can&apos;t take it:
      </P>
      <Ex name="agents/secret-remember.fails" />
      <H2>secret, inout, and both</H2>
      <P>
        Two words can stand before a parameter&apos;s name. <C>secret</C> keeps the value in, and{" "}
        <Link href="/docs/functions/inout-parameters/"><C>inout</C></Link> gives the parameter&apos;s last value back
        to the caller&apos;s variable. A function that puts a new secret in that variable needs both:
      </P>
      <Ex name="functions/inout-secret" />
      <Table
        header={["Parameter", "The function may", "After the call, the caller's variable"]}
        rows={[
          ["`secret token: String`", "use the value, but not print it or pass it to a plain parameter", "is as it was"],
          ["`inout count: Int`", "change the value", "holds the new value"],
          ["`inout secret token: String`", "change the value, and put a secret in it", "holds the new value, and is a secret"],
        ]}
      />
      <P>
        The call is written the same way each time, with no extra word: <C>renew(key)</C>. Afterwards <C>key</C> is
        a secret, even when it was ordinary text before:
      </P>
      <Ex name="functions/inout-secret-print.fails" />
      <P>With <C>inout</C> alone, a secret can&apos;t get out to the caller, who would not know that it is one:</P>
      <Ex name="functions/inout-secret-leak.fails" />
      <P>
        The words have one order, <C>inout</C> first, and both go before the name. The error for another order, or
        for a word after the colon, shows the right form:
      </P>
      <Ex name="functions/inout-secret-order.fails" />
      <Ex name="functions/inout-secret-type.fails" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>A field given to an <C>inout secret</C> parameter must be <C>secret</C>: <C>renew(login.key)</C>, not <C>renew(login.name)</C>.</li>
        <li>Given one item of a list, as in <C>renew(names[0])</C>, the whole list is a secret afterwards.</li>
        <li>An interface&apos;s method and the one that implements it mark the same <C>inout</C> parameters <C>secret</C>.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/08-capabilities-and-agents/07-secrets.md" label="spec 8.7 · inout secret" />
        <SrcRef file="docs/spec/03-functions.md" label="spec 3.9 · the order of the words" />
        <SrcRef file="tests/conformance/08-capabilities/inout-secret-parameters-give-secrets-back.kav" label="both, tested" />
        <SrcRef file="tests/conformance/08-capabilities/inout-parameters-let-no-secret-out.kav" label="no way out, tested" />
        <SrcRef file="tests/conformance/08-capabilities/implementations-agree-on-inout-secret-parameters.kav" label="interfaces, tested" />
      </div>
      <H2>Anything made from a secret</H2>
      <P>
        A value made from a secret is a secret too, whatever it computes. A method&apos;s result is, even the
        card&apos;s length:
      </P>
      <Ex name="agents/secret-made.fails" />
      <P>
        So is a list, tuple, dict or record holding one, text built from one, and an <C>if</C> or <C>match</C> whose
        branch gives one. Storing a secret in a part of a
        variable, as <C>cards[0] = …</C>, makes the whole variable secret:
      </P>
      <Ex name="agents/secret-list.fails" />
      <P>
        A variable given a secret is secret everywhere in its function, even above that line, as a loop may come
        back to it:
      </P>
      <Ex name="agents/secret-above.fails" />
      <P>The names a <C>for</C>, <C>match</C>, <C>if let</C> or destructuring takes from a secret are secret too:</P>
      <Ex name="agents/secret-loop.fails" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>A built-in method&apos;s parameters aren&apos;t <C>secret</C>, so <C>name.contains(card)</C> and <C>cards.push(card)</C> are refused.</li>
        <li>A field that isn&apos;t <C>secret</C> can&apos;t take one, when the record is made or later.</li>
        <li>A lambda given to a method of a secret may use its secrets: in <C>{"cards.map(c => c.upper())"}</C> the result is secret anyway. A dot lambda is a lambda too: in <C>cards.map(.upper())</C> the value it takes is a secret.</li>
      </ul>
      <H2>A copy made with with</H2>
      <P>
        A copy made with <Link href="/docs/types/records/updating-with-with/"><C>with</C></Link> follows the rule of the record made with
        its type&apos;s name. <C>{"s with { key: key }"}</C> puts the secret in the <C>secret</C> field <C>key</C>, and
        the copy isn&apos;t secret, as <C>Server(cert: c, key: key)</C> isn&apos;t. So it can be returned and printed:
      </P>
      <Ex name="agents/secret-with" />
      <P>A field that isn&apos;t <C>secret</C> can&apos;t take one this way either:</P>
      <Ex name="agents/secret-with-plain.fails" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/08-capabilities-and-agents/07-secrets.md" label="spec 8.7 · parts" />
        <SrcRef file="compiler/checker/src/secrets.rs" line={57} symbol="fn check_with_secret" label="where with is checked" />
        <SrcRef file="tests/conformance/08-capabilities/with-puts-a-secret-in-a-secret-field.kav" label="secret field, tested" />
        <SrcRef file="tests/conformance/08-capabilities/with-puts-no-secret-in-a-plain-field.kav" label="plain field, tested" />
      </div>
      <P>
        Only what is computed counts. The condition of an <C>if</C>, or the value a <C>match</C> looks at,
        doesn&apos;t make the result secret, and <C>reveal</C> makes a value public where you choose:
      </P>
      <Ex name="agents/secret-condition" />
      <H2>Methods called on a secret</H2>
      <P>
        In a method called on a secret, <C>self</C> is the secret. The method may give it back, as its result is a
        secret anyway:
      </P>
      <Ex name="agents/secret-method" />
      <P>
        A method that lets <C>self</C> go where no secret may can&apos;t be called on one. On ordinary text it is
        fine, so the error is at the call on the secret, and it says where the secret would get out:
      </P>
      <Ex name="agents/secret-method.fails" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>The <Link href="/docs/memory/automatic-memory/freed-immediately/#cleanup-of-your-own-drop"><C>drop</C></Link> of a <C>secret</C> field&apos;s type is checked the same way, as it runs on a secret. One that prints what it holds makes the field an error.</li>
        <li>Where an interface&apos;s method takes a <C>secret</C> parameter, each method that implements it must mark that parameter <C>secret</C> too.</li>
        <li>A secret can be the default value only of a field or a parameter that is <C>secret</C>.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/08-capabilities-and-agents/07-secrets.md" label="spec 8.7 · made from a secret" />
        <SrcRef file="tests/conformance/08-capabilities/secret-method-results-are-secret.kav" label="method results, tested" />
        <SrcRef file="tests/conformance/08-capabilities/storing-a-secret-in-a-list-makes-it-secret.kav" label="parts, tested" />
        <SrcRef file="tests/conformance/08-capabilities/variables-are-secret-above-the-assignment.kav" label="above the line, tested" />
        <SrcRef file="tests/conformance/08-capabilities/loops-over-a-secret-take-secrets.kav" label="loops, tested" />
        <SrcRef file="tests/conformance/08-capabilities/branches-giving-a-secret-are-secret.kav" label="branches, tested" />
        <SrcRef file="tests/conformance/08-capabilities/a-method-cant-let-its-secret-go.kav" label="methods, tested" />
        <SrcRef file="tests/conformance/08-capabilities/implementations-keep-secret-parameters.kav" label="interfaces, tested" />
        <SrcRef file="tests/conformance/08-capabilities/secret-defaults-need-a-secret-place.kav" label="defaults, tested" />
      </div>
    </>
  ),
};

export const secretResultsDoc: LessonDoc = {
  lead: "A function that returns a secret says so in its result: -> secret T. Its caller gets a secret, like the field it came from.",
  simple: <>A function that hands back a secret must say so on its label, so the person who gets it knows to keep it secret too. A helper can&apos;t quietly turn a secret into ordinary text.</>,
  minutes: 3,
  body: (
    <>
      <Ex name="agents/secret-result" />
      <P>Returning a secret from a function whose result isn&apos;t <C>secret</C> is refused:</P>
      <Ex name="agents/secret-result-plain.fails" />
      <P>And what the caller gets stays a secret:</P>
      <Ex name="agents/secret-result-print.fails" />
      <P>
        A lambda can&apos;t return a secret: a function type has no way to say so. Write a named function with{" "}
        <C>-&gt; secret T</C> instead:
      </P>
      <Ex name="agents/secret-result-lambda.fails" />
      <P>
        The one exception is a lambda written in the call of a list&apos;s <C>map</C>, <C>flat_map</C> or{" "}
        <C>parallel_map</C>, a dot lambda too: the list it makes is a secret then. <C>customers.map(.card)</C> is a
        secret <C>[String]</C>, so even its length needs <C>reveal</C>:
      </P>
      <Ex name="agents/secret-dot-lambda" />
      <P>
        For the same reason, a function with <C>-&gt; secret T</C> can&apos;t be a function value. Call it where its
        result is needed:
      </P>
      <Ex name="agents/secret-fn-value.fails" />
      <P>Interface methods and the methods that implement them agree on it.</P>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/08-capabilities-and-agents/07-secrets.md" label="spec 8.7 · returning a secret" />
        <SrcRef file="tests/conformance/08-capabilities/returning-a-secret-says-so.kav" label="tested" />
        <SrcRef file="tests/conformance/08-capabilities/secret-results-stay-secret.kav" label="stays secret, tested" />
        <SrcRef file="tests/conformance/08-capabilities/lambdas-return-no-secrets.kav" label="lambdas, tested" />
        <SrcRef file="tests/conformance/08-capabilities/dot-lambdas-return-no-secrets.kav" label="dot lambdas, tested" />
        <SrcRef file="tests/conformance/08-capabilities/secret-results-are-no-function-values.kav" label="function values, tested" />
        <SrcRef file="docs/decisions/0094-secret-results.md" label="decision 0094" />
      </div>
    </>
  ),
};

export const revealDoc: LessonDoc = {
  lead: "reveal(value) lets a secret through on purpose, where review can see it.",
  simple: <><C>reveal</C> is like signing your name when you open a sealed envelope: it is allowed, but it leaves a mark. <C>kavach audit</C> lists every place it happens.</>,
  minutes: 2,
  body: (
    <>
      <Ex name="agents/secret-param" />
      <P>
        <C>reveal(order.card)</C> gives an ordinary <C>String</C>, here used to show the last four digits. Anything
        made from a secret is secret too, a card&apos;s length included, so <C>charge</C> writes{" "}
        <C>reveal(card.len())</C> to put it in its text. <C>kavach audit</C> lists every <C>reveal</C> in a project,
        so none goes unnoticed:
      </P>
      <Terminal session={audited.output ?? ""} />
      <div><SrcRef file="docs/spec/08-capabilities-and-agents/07-secrets.md" label="spec 8.7 · secrets" /></div>
    </>
  ),
};

/** What counts as a key written in the program (spec 8.7). */
const WRITTEN: [what: string, example: string, warned: string][] = [
  ["text, also through its methods", '"made-up-7731".bytes()', "yes"],
  ["a const set to one", "signing_key", "yes"],
  ["a list of numbers", "Bytes([1, 2, 3])", "yes"],
  ["decoded or hashed from text", 'crypto.sha256("made-up".bytes())', "yes"],
  ["read from the environment", 'try env("SHOP_KEY")', "no"],
  ["text with a parameter in it", "`{name}-7731`", "no"],
  ["made while the program runs", "crypto.aes_key()", "no"],
  ["empty text", '""', "no"],
];

export const secretKeysDoc: LessonDoc = {
  lead: "A key, a password or a token written in the program can be read by anyone who can read the program. Kavach warns where one is given to the standard library.",
  simple: <>Writing a key in your code is like writing your door code on the door: everyone who passes can read it. Kavach points at it, so you can keep it somewhere else.</>,
  minutes: 3,
  before: ["tools/environment-variables"],
  body: (
    <>
      <P>
        Code is copied, shared and kept in Git, and a key in it goes along. The program still runs, and the compiler
        points at the key:
      </P>
      <Ex name="agents/secret-key-written.warns" />
      <H2>Keep the key outside</H2>
      <P>
        Read it with <C>env</C> instead. Here it is in <C>shop.env</C>, a file the program reads when it runs, which
        you never commit. The function that uses the key takes it as a <C>secret</C> parameter, so it can&apos;t
        print it either:
      </P>
      <Files name="agents/key-env" first={["src/main.kav", "shop.env"]} />
      <H2>What gets the warning</H2>
      <P>
        Only the <C>secret</C> parameters <C>key</C>, <C>password</C> and <C>token</C> of the standard
        library&apos;s functions:
      </P>
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>those of <Link href="/docs/standard-library/cryptography/">std.crypto</Link>, such as <C>hmac_sha256</C>, <C>encrypt</C> and <C>hash_password</C>;</li>
        <li>the private key of TLS and <C>http.serve</C>, when the text is a private key;</li>
        <li><C>http.basic</C> and <C>http.bearer</C>;</li>
        <li><C>system.add_user</C>.</li>
      </ul>
      <P>A key counts as written in the program when it is made of nothing but values written in the code:</P>
      <div className="overflow-x-auto">
        <table className="w-full min-w-[420px] border-collapse text-left text-sm">
          <thead>
            <tr className="border-b border-line text-muted">
              <th className="py-2 pr-4 font-medium">The key is</th>
              <th className="py-2 pr-4 font-medium">For example</th>
              <th className="py-2 font-medium">Warning</th>
            </tr>
          </thead>
          <tbody>
            {WRITTEN.map(([what, example, warned]) => (
              <tr key={what} className="border-b border-line align-top">
                <td className="py-2 pr-4">{what}</td>
                <td className="py-2 pr-4"><C>{example}</C></td>
                <td className="py-2 text-ink">{warned}</td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
      <P>
        A <C>test</C> block, an <C>example</C> and a <C>name.test.kav</C> file use made-up keys, so they get no
        warning. Data, public keys, hashes and signatures never get one.
      </P>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/08-capabilities-and-agents/07-secrets.md" label="spec 8.7 · a key written in the program" />
        <SrcRef file="tests/conformance/08-capabilities/a-key-written-in-the-program-is-a-warning.kav" label="tested" />
        <SrcRef file="compiler/checker/src/written_keys.rs" label="where it is checked" />
      </div>
    </>
  ),
};

export const secretErrorsDoc: LessonDoc = {
  lead: "An error made from a secret is a secret too, and a panic about one shows <secret> for its values.",
  simple: <>When something goes wrong, a program often repeats what it was given: &quot;12x4 is not a number&quot;. If that was your PIN, the message would tell everyone. Kavach keeps the PIN out of it.</>,
  minutes: 3,
  before: ["agents/secrets/reveal", "errors/catch"],
  body: (
    <>
      <H2>Errors</H2>
      <P>
        The error of a conversion quotes the text it was given. So the error of one made from a secret is a secret,
        and <C>e</C> here can&apos;t be printed:
      </P>
      <Ex name="agents/secret-error.fails" />
      <P><C>try</C> would pass that error on to the caller, so it is refused. <C>spawn Int(text)</C> is too:</P>
      <Ex name="agents/secret-error-try.fails" />
      <P>Handle it where it happens, and fail with words of your own:</P>
      <Ex name="agents/secret-error-own" />
      <P>
        A secret can&apos;t be the error itself either: <C>fail text</C> is refused, and so is{" "}
        <C>context text</C>. Put it in a <C>secret</C> field of an error, or <C>reveal</C> it.
      </P>
      <H2>Panics</H2>
      <P>
        A panic shows the values it is about. For one made from a secret, it shows <C>&lt;secret&gt;</C> in place of
        each value, and keeps its kind and its place:
      </P>
      <Ex name="agents/secret-panic.panics" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>The other values are hidden too, as the limit or the sum beside a number may give it away. <C>xs[pin]</C> past the end says <C>index &lt;secret&gt; is out of range: the list has &lt;secret&gt; items</C>.</li>
        <li>A message with no value in it stays as it is: <C>division by zero</C>, or the text of a contract, <C>contract failed: require pin &gt; 999</C>.</li>
        <li>In a method called on a secret, a panic about <C>self</C> hides its values, in every call of that method.</li>
        <li>What is made from the message hides them too: the error <C>.wait()</C> gives for a task that panicked, the audit log&apos;s line and a <Link href="/docs/standard-library/desktop-apps/#crash-reports">crash report</Link>.</li>
        <li>It is the same under <C>kavach run</C>, in a built program and on a board.</li>
      </ul>
      <P>A failing <C>assert</C> hides a side made from a secret:</P>
      <Ex name="testing/assert-secret.panics" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/08-capabilities-and-agents/07-secrets.md" label="spec 8.7 · panics about a secret" />
        <SrcRef file="tests/conformance/08-capabilities/errors-made-from-a-secret-are-secret.kav" label="errors, tested" />
        <SrcRef file="tests/conformance/08-capabilities/try-passes-on-no-error-of-a-secret.kav" label="try and spawn, tested" />
        <SrcRef file="tests/conformance/08-capabilities/fail-takes-no-secret.kav" label="fail and context, tested" />
        <SrcRef file="tests/conformance/08-capabilities/a-panic-about-a-secret-hides-its-values.kav" label="panics, tested" />
        <SrcRef file="tests/conformance/08-capabilities/a-panic-in-a-method-of-a-secret-hides-its-values.kav" label="methods, tested" />
        <SrcRef file="tests/conformance/11-testing/a-failing-assert-hides-a-secret-side.kav" label="assert, tested" />
      </div>
    </>
  ),
};
