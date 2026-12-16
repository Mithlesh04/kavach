import Link from "next/link";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import type { LessonDoc } from "@/lib/chapter";
import { specBlockWith, specTables } from "@/lib/spec-tables";
import { Ex, H2, Note, P, SpecCode, Syntax } from "./parts";
import { ModuleTable, Table } from "./spec-table";

// ---------- HTTP › Redirects and retries, Kept cookies, Proxies ----------
//
// Spec 14.11.11 (decision 0244) and 14.11.12 (decision 0301): what the client does around each request.
// It follows redirects, holds the request to its timeouts and decodes a
// compressed body; retries, authorization and proxies are asked for.

const FILE = "14-standard-library/11-http/11-around-a-request.md";
const SPEC = `docs/spec/${FILE}`;
const TESTS = "tests/conformance/14-standard-library";
const list = "m-0 flex list-disc flex-col gap-1.5 pl-5";

/** The spec's rows whose call starts with one of `names`. */
const rowsOf = (...names: string[]) => {
  const t = specTables(FILE, "14.11.11").find((x) => x.header[0] === "Function");
  if (!t) throw new Error("spec 14.11.11: no table of functions");
  return { header: t.header, rows: t.rows.filter((r) => names.some((n) => r[0].includes(n))).map((r) => r.map((c) => c.replace(" (below)", ""))) };
};
const helpers = rowsOf("http.basic", "http.bearer", "http.retrying", "http.retry_after");

export const httpAroundDoc: LessonDoc = {
  lead: "http.get and the other calls follow redirects, give up after a time limit and unpack compressed answers on their own. http.retrying tries a failed request again.",
  simple: <>When a shop has moved, a note on the old door says where it went. The client reads the note and goes there for you. It also stops waiting when nobody answers, and can knock again later when the shop is busy.</>,
  minutes: 5,
  before: ["networks/http/calling-an-api"],
  body: (
    <>
      <H2>Redirects</H2>
      <P>
        A server answers <C>301</C>, <C>302</C>, <C>303</C>, <C>307</C> or <C>308</C> with a <C>location</C> header
        when an address has moved. The client goes there, as a browser does, and gives you the last answer:
      </P>
      <Ex name="http/redirects" />
      <Table
        header={["Status", "The next request"]}
        rows={[
          ["`303`", "a `GET` with no body (a `HEAD` stays a `HEAD`)"],
          ["`301`, `302`", "after a `POST`, a `GET` with no body; any other method stays, with its body"],
          ["`307`, `308`", "the same method and the same body"],
        ]}
      />
      <ul className={list}>
        <li>At most 10 redirects are followed. One more fails with <C>TooLarge</C>, naming <C>max_redirects</C>. Set <C>FetchLimits(max_redirects: 0)</C> to follow none and see the redirect itself.</li>
        <li>When a redirect leads to another scheme, host or port, <C>authorization</C>, <C>proxy-authorization</C> and <C>cookie</C> are not sent on. A token for one server never reaches another.</li>
        <li>A redirect without <C>location</C> is the answer. One to an address the client refuses fails with <C>BadUrl</C>.</li>
        <li>A <Link href="/docs/networks/http/sessions/">session</Link> follows none: its connection reaches one server.</li>
      </ul>
      <H2>Time limits</H2>
      <P>Three fields of <C>FetchLimits</C> hold a request to its time. Their defaults already protect <C>http.get</C>:</P>
      <Syntax code={specBlockWith(FILE, "14.11.11", "pub type FetchLimits")} />
      <Ex name="http/too-slow" />
      <ul className={list}>
        <li><C>read_timeout</C> limits each wait, not the whole body, so a large download that keeps coming is never cut off by it.</li>
        <li><C>total_timeout</C> covers the whole call: every redirect and every connection.</li>
        <li>Past a limit the call fails with <C>Network(TimedOut(address))</C>, and the connection is closed.</li>
        <li>Over HTTP/2 and HTTP/3, <C>connect_timeout</C> and <C>total_timeout</C> hold until the request is sent. The waits for the answer have the network&apos;s own limit of 30 seconds.</li>
      </ul>
      <P>
        A request also stops when its task is <Link href="/docs/concurrency/timeouts-and-cancellation/">cancelled</Link>, so{" "}
        <C>.timeout(d)</C> works on it. It stops at once, wherever it waits, and the server sees the connection close.
        The error is then the task&apos;s, not an <C>HttpError</C>:
      </P>
      <Ex name="http/cancelled" />
      <H2>Compressed answers</H2>
      <P>
        The client tells the server it reads <C>gzip</C>, <C>br</C> and <C>zstd</C>, and unpacks such an answer before
        you get it:
      </P>
      <Ex name="http/unzipped" />
      <ul className={list}>
        <li>The unpacked body is held to <C>max_body_bytes</C>, so a tiny answer that would unpack to gigabytes fails with <C>TooLarge</C>.</li>
        <li>An answer that isn&apos;t what its <C>content-encoding</C> says fails with <C>BadMessage</C>.</li>
        <li>Give <C>accept-encoding</C> yourself and you get the body as it came. <C>accept-encoding: identity</C> asks for no compression.</li>
      </ul>
      <H2>Trying again</H2>
      <P>
        <C>http.retrying(method, call)</C> runs <C>call</C> again when the network fails, or when the server answers
        that it is busy:
      </P>
      <Ex name="http/retrying" />
      <P>The <C>POST</C> was tried once: sending it twice could order two sodas. These are the settings, with their defaults:</P>
      <SpecCode file={FILE} number="14.11.11" text="pub type Retry" />
      <ul className={list}>
        <li>Only <C>GET</C>, <C>HEAD</C>, <C>OPTIONS</C>, <C>TRACE</C>, <C>PUT</C> and <C>DELETE</C> are tried again, as sending one twice does what sending it once does. <C>any_method: true</C> retries the others too.</li>
        <li>Each wait is twice the one before, and up to a quarter longer, so clients that failed together don&apos;t all come back together.</li>
        <li>When the server says <C>retry-after</C>, the client waits that long instead. If it asks for more than <C>most_wait</C>, you get the answer at once.</li>
        <li>After the last try you get the last answer, or the last error.</li>
      </ul>
      <H2>Saying who you are</H2>
      <Ex name="http/authorization" />
      <Table header={helpers.header} rows={helpers.rows} wrapFirst />
      <ul className={list}>
        <li>A token from <C>env</C> is a <Link href="/docs/agents/secrets/">secret</Link>, and goes in as it is: <C>{'http.bearer(try env("API_TOKEN"))'}</C>. There is nothing to reveal.</li>
        <li>A header named <C>authorization</C>, <C>proxy-authorization</C>, <C>cookie</C> or <C>set-cookie</C> shows its value as <C>&lt;secret&gt;</C> wherever it is shown, also inside a <C>Request</C> or a <C>Response</C>. The server gets the real value.</li>
        <li><C>h.value</C> and <C>{'r.header("authorization")'}</C> are plain text, so a program that prints them shows the token. Pass such a text on to a <C>secret</C> parameter.</li>
      </ul>
      <H2>How far it has come</H2>
      <P>
        For a progress bar, give <C>on_progress:</C> a function. It is called after each piece sent and each piece
        that came:
      </P>
      <Ex name="http/progress" />
      <SpecCode file={FILE} number="14.11.11" text="pub type FetchProgress" />
      <ul className={list}>
        <li><C>http.request</C>, a <C>Client</C>&apos;s <C>request</C> and <C>http.post_multipart</C> take it.</li>
        <li>It counts the bytes on the wire: a compressed body&apos;s before it is unpacked. Each redirect starts again from 0.</li>
        <li>It runs between two pieces, so a slow function slows the request down. To stop a request, cancel its task.</li>
        <li>Over HTTP/3, <C>to_receive</C> is always <C>none</C>.</li>
      </ul>
      <P>
        Over HTTP/1.1, a body over 64 KB is sent in pieces, each held to <C>read_timeout</C>. So a long upload that
        keeps moving is not cut off.
      </P>
      <H2>Connections kept open</H2>
      <P>
        <C>http.get</C> opens a connection for each call and closes it after. A <C>Client</C> from{" "}
        <C>http.new_client()</C> keeps its connections for its next requests to the same server:
      </P>
      <Ex name="http/kept-open" />
      <ul className={list}>
        <li>It keeps at most 8 idle connections to a server, and none idle for more than 30 seconds.</li>
        <li>Only the methods that are safe to send twice use a kept connection, since a server may close one just as a request goes out. The client then sends the request again on a new one.</li>
        <li>This is for HTTP/1.1. An HTTP/2 connection serves one request of a <C>Client</C> and is closed.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={SPEC} label="spec 14.11.11 · around a request" />
        <SrcRef file="docs/decisions/0244-http-client-defaults.md" label="decision 0244" />
        <SrcRef file="stdlib/http/policy.kav" symbol="pub fn follow" label="redirects" />
        <SrcRef file="stdlib/http/policy.kav" symbol="pub fn retrying" label="retries" />
        <SrcRef file="stdlib/http/sending.kav" symbol="pub type Pool" label="kept connections" />
      </div>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={`${TESTS}/http-redirects-are-followed.kav`} label="redirects, tested" />
        <SrcRef file={`${TESTS}/http-redirects-to-another-origin-drop-credentials.kav`} label="another server, tested" />
        <SrcRef file={`${TESTS}/http-client-timeouts-close-the-request.kav`} label="time limits, tested" />
        <SrcRef file={`${TESTS}/http-compressed-bodies-are-decoded.kav`} label="compression, tested" />
        <SrcRef file={`${TESTS}/http-retrying-tries-again.kav`} label="retries, tested" />
        <SrcRef file={`${TESTS}/http-a-credential-header-hides-its-value.kav`} label="hidden headers, tested" />
        <SrcRef file={`${TESTS}/http-progress-is-told-piece-by-piece.kav`} label="progress, tested" />
        <SrcRef file={`${TESTS}/http-clients-keep-connections.kav`} label="kept connections, tested" />
        <SrcRef file={`${TESTS}/http-requests-stop-when-their-task-is-cancelled.kav`} label="cancelled, tested" />
      </div>
    </>
  ),
  quiz: [
    {
      type: "choice",
      prompt: <>You send a <C>POST</C> with a body, and the server answers <C>302</C>. What does the client send next?</>,
      options: ["A GET with no body, to the new address", "The same POST with its body", "Nothing: you get the 302"],
      answer: 0,
      explain: "After a 301, 302 or 303 a POST becomes a GET with no body, as in a browser. A 307 or 308 keeps the method and the body.",
    },
  ],
};

const JAR_FILE = "14-standard-library/11-http/12-kept-cookies.md";

export const httpJarDoc: LessonDoc = {
  lead: "Give a client a CookieJar, and it keeps the cookies servers set and sends them back, so a program that logs in stays logged in.",
  simple: <>When you log in to a site, it gives your browser a small note, a cookie, and your browser shows the note on every visit. A jar is where your program keeps such notes, and it never shows one site&apos;s note to another.</>,
  minutes: 4,
  before: ["networks/http/calling-an-api", "networks/http/cookies"],
  body: (
    <>
      <P>A client keeps no cookies unless you give it a jar:</P>
      <Ex name="http/kept-cookies" />
      <ModuleTable file={JAR_FILE} number="14.11.12" first="Written" />
      <ul className={list}>
        <li>Cookies set on the way, by an answer that redirects, are kept and sent too.</li>
        <li>Copies of a jar share what it holds, so several clients and <Link href="/docs/networks/http/sessions/">sessions</Link> can use one.</li>
        <li>A new jar is empty. It lives in the program&apos;s memory only, and is gone when the program ends.</li>
        <li>A request that gives a <C>cookie</C> header itself sends that one, and none from the jar.</li>
      </ul>
      <H2>Where a cookie goes</H2>
      <P>The jar follows the rules browsers follow (RFC 6265bis):</P>
      <Table
        header={["The cookie says", "So it goes"]}
        rows={[
          ["nothing about the host", "back to the host that set it, on any port"],
          ["`Domain=example.org`", "to that domain's other hosts only when `share` names the domain; else back to its own host alone"],
          ["`Path=/shop`", "to the paths under it; with no `Path`, under the folder of the request that set it"],
          ["`Secure`", "over `https://` only, and to this machine (`localhost`, `127.0.0.1`), which counts as safe"],
          ["`Max-Age` or `Expires`", "until then, and for at most 400 days; 0 or a past date deletes it"],
          ["neither", "for as long as the jar lives"],
        ]}
      />
      <H2>Hosts that share cookies</H2>
      <P>
        Nothing in a URL says that <C>example.org</C> belongs to one owner and <C>co.uk</C> to everybody. Browsers
        carry a list. A jar asks you: name the domains whose hosts may share cookies.
      </P>
      <SpecCode file={JAR_FILE} number="14.11.12" text={'share: ["example.org"]'} />
      <H2>What a jar refuses</H2>
      <ul className={list}>
        <li>A <C>Domain</C> that the host isn&apos;t under.</li>
        <li>A <C>Secure</C> cookie set over <C>http://</C>, and <C>SameSite=None</C> without <C>Secure</C>.</li>
        <li>A name that starts with <C>__Secure-</C> or <C>__Host-</C> when the cookie doesn&apos;t keep that promise.</li>
        <li>A cookie that isn&apos;t well formed, or has more than 4,096 bytes of name and value.</li>
      </ul>
      <P>
        The answer is given all the same. A jar holds at most 50 cookies of one host or domain, and 3,000 in all. Past
        either, the oldest goes.
      </P>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={`docs/spec/${JAR_FILE}`} label="spec 14.11.12 · kept cookies" />
        <SrcRef file="docs/decisions/0301-a-cookie-jar-without-a-suffix-list.md" label="decision 0301" />
        <SrcRef file="stdlib/http/jar.kav" symbol="pub fn cookie_jar" />
        <SrcRef file={`${TESTS}/http-cookie-jars-send-cookies-back.kav`} label="tested" />
      </div>
    </>
  ),
};

export const httpProxyDoc: LessonDoc = {
  lead: "A Proxy sends requests through another server: give it to http.request or http.new_client, or read it from the environment with http.proxy_from_env().",
  simple: <>Some offices send all their post through one mail room. A proxy is that mail room for web requests: your program hands it the letter, and it delivers it. For a sealed letter (<C>https://</C>), the mail room only sees the address.</>,
  minutes: 3,
  before: ["networks/http/calling-an-api"],
  body: (
    <>
      <Ex name="http/proxy-skip" />
      <ul className={list}>
        <li><C>shop.example</C> doesn&apos;t exist, yet the request was answered: it went to the proxy, with the whole URL.</li>
        <li><C>skip</C> names hosts to reach straight, so the first request never went near the proxy.</li>
      </ul>
      <SpecCode file={FILE} number="14.11.11" text="pub type Proxy" />
      <ul className={list}>
        <li><strong className="text-ink">https:// addresses</strong> go through a tunnel: the client asks the proxy to <C>CONNECT</C>, then speaks TLS with the server itself and checks its certificate. The proxy sees where the client connects, never what it sends.</li>
        <li><strong className="text-ink">The proxy&apos;s password</strong> is written in its URL, <C>http://user:password@proxy:3128</C>. It goes to the proxy only, never to the server.</li>
        <li><strong className="text-ink">skip</strong>: a name matches itself and the names under it, so <C>shop.local</C> covers <C>api.shop.local</C>. With a port, only that port. <C>*</C> is every host.</li>
        <li>A proxy&apos;s own URL is <C>http://</C>; an <C>https://</C> one gives <C>BadUrl</C>.</li>
        <li>A proxy that refuses the tunnel gives a <C>Network</C> error that names the proxy.</li>
        <li>A <C>Client</C> with a proxy never moves to HTTP/3, which doesn&apos;t go through an HTTP proxy.</li>
      </ul>
      <H2>From the environment</H2>
      <P>
        <C>http.proxy_from_env()</C> reads <C>http_proxy</C>, <C>https_proxy</C> and <C>no_proxy</C>, in small letters
        or capitals, as many tools do. Nothing reads them unless your program calls it, and it needs the{" "}
        <C>Env</C> capability:
      </P>
      <SpecCode file={FILE} number="14.11.11" text="http.proxy_from_env()" />
      <Note>
        When the program runs as a CGI script, <C>HTTP_PROXY</C> in capitals is not read: there, anyone who sends a
        request could set it.
      </Note>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={SPEC} symbol="## Proxies" label="spec 14.11.11 · proxies" />
        <SrcRef file="stdlib/http/proxying.kav" line={18} symbol="pub type Proxy" />
        <SrcRef file="stdlib/http/proxying.kav" line={176} symbol="pub fn proxy_from_env" />
        <SrcRef file={`${TESTS}/http-proxies-carry-requests.kav`} label="tested" />
      </div>
    </>
  ),
};
