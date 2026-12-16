import Link from "next/link";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import type { LessonDoc } from "@/lib/chapter";
import { specTables } from "@/lib/spec-tables";
import { Ex, H2, Note, P, SpecCode, Syntax } from "./parts";
import { Table } from "./spec-table";

// ---------- HTTP › Safe URLs and headers, Serving HTTP/3 ----------
//
// Spec 14.11: text from outside can never add a line to a request or a
// response (URLs, methods, headers, a handler's response, a malformed
// request); and http.serve answering HTTP/3 beside HTTP/1.1 and HTTP/2,
// with mutual TLS, and a Client that moves to HTTP/3 when told where it is.

const SPEC_DIR = "docs/spec/14-standard-library/11-http";
const CLIENT_SPEC = `${SPEC_DIR}/01-client.md`;
const URL_SPEC = `${SPEC_DIR}/03-forms-and-urls.md`;
const H3_SPEC = `${SPEC_DIR}/05-http3.md`;
const SAFETY_SPEC = `${SPEC_DIR}/07-limits-and-safety.md`;
const TESTS = "tests/conformance/14-standard-library";
const list = "m-0 flex list-disc flex-col gap-1.5 pl-5";

/** Spec 14.11's table of a Client's calls. */
const CLIENT = (() => {
  const t = specTables("14-standard-library/11-http/01-client.md", "14.11.1").find((x) => x.rows.some((r) => r[0].includes("http.new_client")));
  if (!t) throw new Error("spec 14.11: no table of http.new_client");
  return t;
})();

export const httpSafeDoc: LessonDoc = {
  lead: "A URL, a method or a header often comes from outside the program. In std.http none of them can add a line to a request or a response, so header injection and response splitting can't happen.",
  simple: <>HTTP messages are lines of text. If a user could slip a line break into one, they could add a line of their own, such as a cookie that makes them an admin. Kavach checks every place such text goes, on both sides, and refuses the message instead.</>,
  minutes: 5,
  before: ["networks/http/calling-an-api", "networks/http/serving"],
  body: (
    <>
      <H2>What a URL may hold</H2>
      <P>
        The client takes only a plain URL: <C>http://</C> or <C>https://</C>, a host, an optional port from 1 to 65535,
        then the path. Anything else gives <C>BadUrl</C> before anything is sent:
      </P>
      <Ex name="http/bad-url" />
      <ul className={list}>
        <li>The host is a name of ASCII letters, digits, <C>-</C>, <C>.</C> and <C>_</C>, at most 253 characters, or an IPv6 address in brackets: <C>http://[::1]:8080/</C>. A name past ASCII is written in its <C>xn--</C> form.</li>
        <li>A user and password before the host are refused: send them in an <C>authorization</C> header.</li>
        <li>A control character (a CR, LF, tab or NUL) anywhere in the URL is refused, and so is an empty or unreadable port.</li>
        <li><C>BadUrl</C> is an error value, not a contract, so a bad URL written in the code compiles, and fails when the call runs.</li>
        <li><C>http.websocket_connect</C> takes <C>ws://</C> and <C>wss://</C> URLs by the same rules, and a session&apos;s <C>s.get(path)</C> takes its path by the rules of a path.</li>
      </ul>
      <P>The path and its <C>?query</C> are sent as written, with a space and characters past ASCII percent-encoded. The <C>#fragment</C> is not sent. The handler gets the path and the query apart:</P>
      <Ex name="http/path-encoded" />
      <H2>Putting text into a URL</H2>
      <P>
        Text put into a URL, such as a search word or a name with a <C>/</C> or a <C>&amp;</C>, is encoded first with{" "}
        <C>http.percent_encode(text)</C>. Every byte of its UTF-8 but the unreserved characters (ASCII letters,
        digits, <C>-</C>, <C>.</C>, <C>_</C>, <C>~</C>) becomes <C>%XX</C>, in capitals, so <C>&amp;</C>,{" "}
        <C>=</C>, <C>/</C>, <C>?</C>, <C>+</C>, <C>%</C> and a space can&apos;t change what the URL means.{" "}
        <C>http.percent_decode(text)</C> turns each <C>%XX</C> back:
      </P>
      <Ex name="http/percent" />
      <ul className={list}>
        <li>Decoding takes <C>%xx</C> in capitals or not. A <C>+</C> stays a <C>+</C>: a form&apos;s <C>+</C> for a space is the form&apos;s own rule.</li>
        <li>A <C>%</C> without two hexadecimal digits after it, or bytes that aren&apos;t UTF-8, fail with <C>BadUrl</C>.</li>
        <li>Both are written in Kavach, in <C>std.http</C>.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="stdlib/http/http.kav" symbol="pub fn percent_encode" />
        <SrcRef file="stdlib/http/http.kav" symbol="pub fn percent_decode" />
        <SrcRef file={`${TESTS}/http-percent-encode-keeps-only-unreserved-characters.kav`} label="encode, tested" />
        <SrcRef file={`${TESTS}/http-percent-decode-refuses-a-bad-escape.kav`} label="a bad escape, tested" />
      </div>
      <H2>What a request may hold</H2>
      <P>
        A method must be an HTTP token: one or more ASCII letters, digits and{" "}
        <C>{"!#$%&'*+-.^_`|~"}</C>. So must a header&apos;s name. A header&apos;s value must not hold a CR, LF or NUL. Anything
        else fails with <C>BadMessage</C> before anything is sent:
      </P>
      <Ex name="http/bad-header" />
      <ul className={list}>
        <li>A tab and characters past ASCII in a value are fine.</li>
        <li>This holds in <C>http.request</C> and a session&apos;s <C>s.request</C>, over HTTP/1.1 and HTTP/2 alike. The other calls choose their method and headers themselves.</li>
        <li>It holds for other text that becomes a line too: a <C>FormField</C>&apos;s <C>content_type</C>, the <C>last_event_id</C> of <C>http.event_source</C>, and the <C>protocols</C> of <C>http.websocket_connect</C>, each of which must be a token.</li>
      </ul>
      <H2>What a response may hold</H2>
      <P>
        <C>http.serve</C> holds a handler&apos;s response to the same rule, so text a handler copies into a header, such
        as a redirect&apos;s <C>location</C>, can&apos;t add a line to its answer. Such a response is not sent: the client
        gets 500 in its place, and the server logs why at <Link href="/docs/standard-library/logging/">error</Link>:
      </P>
      <Ex name="http/bad-response" />
      <ul className={list}>
        <li>It is the same over HTTP/1.1 and HTTP/2, as for a handler that panics.</li>
        <li>The server sends header names in lower case, whatever case the handler wrote. So a <C>Content-Length</C> from a handler is its <C>content-length</C>, and the answer carries one length at most.</li>
      </ul>
      <H2>What a request to a server may hold</H2>
      <P>
        Over HTTP/1.1 a CR and LF together end a header line. A line with whitespace before its colon or at its start,
        or with a lone CR or LF or a NUL in its value, is malformed. <C>http.serve</C> answers it with 400, and the
        handler never runs:
      </P>
      <Ex name="http/bad-request-400" />
      <P>
        Over HTTP/2 and HTTP/3, a header whose name isn&apos;t a token in lower case, or whose value holds a CR, LF or
        NUL, is malformed too, and gets 400 the same way.
      </P>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={URL_SPEC} line={43} symbol="What a URL may hold." label="spec 14.11 · what a URL may hold" />
        <SrcRef file={SAFETY_SPEC} line={27} symbol="What a request may hold." label="what a request may hold" />
        <SrcRef file={SAFETY_SPEC} line={37} symbol="What a response may hold." label="what a response may hold" />
        <SrcRef file={SAFETY_SPEC} line={41} symbol="What a request to a server may hold." label="what a request to a server may hold" />
        <SrcRef file="stdlib/http/client.kav" label="the client's checks" />
        <SrcRef file="stdlib/http/message.kav" label="tokens and values" />
      </div>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={`${TESTS}/http-urls-never-add-a-line-to-a-request.kav`} label="URLs, tested" />
        <SrcRef file={`${TESTS}/http-urls-send-their-path-percent-encoded.kav`} label="paths, tested" />
        <SrcRef file={`${TESTS}/http-methods-and-headers-never-add-a-line-to-a-request.kav`} label="requests, tested" />
        <SrcRef file={`${TESTS}/http-other-text-never-adds-a-line-to-a-request.kav`} label="other text, tested" />
        <SrcRef file={`${TESTS}/http-responses-never-add-a-line.kav`} label="responses, tested" />
        <SrcRef file={`${TESTS}/http-responses-carry-one-content-length.kav`} label="one length, tested" />
        <SrcRef file={`${TESTS}/http-malformed-request-headers-get-400.kav`} label="HTTP/1.1 400, tested" />
        <SrcRef file={`${TESTS}/http2-malformed-request-headers-get-400.kav`} label="HTTP/2 400, tested" />
        <SrcRef file="tests/integration/fuzz-urls.kav" label="URLs fuzzed" />
      </div>
    </>
  ),
};

export const httpServe3Doc: LessonDoc = {
  lead: "With http3: true, http.serve answers HTTP/3 over QUIC as well, with the same handler, on the same port number.",
  simple: <>HTTP/3 is a newer road to the same shop. It is quicker on a weak mobile network, as one lost packet doesn&apos;t hold up everything behind it. The shop and its counter stay the same: your handler answers whichever road the customer came by.</>,
  minutes: 4,
  before: ["networks/http/serving", "networks/sockets/quic"],
  body: (
    <>
      <Syntax
        code={
          'use std.fs\nuse std.http\nuse std.net\n\nfn hello(r: Request) -> Response {\n    http.text(200, `hello from {r.path}`)\n}\n\nfn main() ! Error {\n    const cert = try fs.read_text("server.pem")\n    const key = try fs.read_text("server.key")\n    const listener = try net.listen_tls("0.0.0.0:8443", cert, key, protocols: ["h2", "http/1.1"])\n    try http.serve(listener, hello, cert: cert, key: key, http3: true)\n}'
        }
      />
      <ul className={list}>
        <li>HTTP/1.1 and HTTP/2 come on <C>listener</C>, over TCP. HTTP/3 comes over <Link href="/docs/networks/sockets/quic/">QUIC</Link>, on UDP at the same address and port number, offering <C>h3</C>.</li>
        <li>The handler sees the same <C>Request</C> and gives the same <C>Response</C> on all three.</li>
        <li>QUIC always runs over TLS 1.3, so <C>cert</C> and <C>key</C> (PEM text, as <C>net.listen_tls</C> takes them) prove who the server is. <C>key</C> takes a secret.</li>
        <li>Browsers move to HTTP/3 only from <C>https://</C>, so the TCP side is usually <C>net.listen_tls</C> with the same certificate.</li>
        <li>Every answer sent over TCP then says where HTTP/3 is, with <C>alt-svc: h3=&quot;:8443&quot;</C>, the listener&apos;s port. Browsers and other clients move to HTTP/3 for the next requests.</li>
      </ul>
      <P>Without <C>cert</C> and <C>key</C>, <C>http.serve</C> fails at once, before anything is served:</P>
      <Ex name="http/h3-needs-cert" />
      <H2>The same rules as over TCP</H2>
      <ul className={list}>
        <li>Each request stream&apos;s handler runs in a task of its own, as over HTTP/2. A client may have 100 streams open at once on a connection.</li>
        <li>The same <Link href="/docs/networks/http/serving/#limits">ServeLimits</Link> hold, counted together with the TCP side&apos;s connections and requests in flight. Headers past <C>max_header_bytes</C> get 431, a body past <C>max_body_bytes</C> 413, a request too slow 408, broken frames 400.</li>
        <li>Past <C>max_in_flight</C> a request gets 503 with <C>retry-after</C>, and past <C>max_connections</C> a new connection is closed. A connection with no request open for <C>idle_timeout</C> is closed.</li>
        <li>A handler that panics gets 500. A <C>HEAD</C> answer is its headers alone, and a streamed response is sent as it is read.</li>
        <li><C>r.peer</C> is the client&apos;s address.</li>
      </ul>
      <H2>Bodies, clients that leave, and stopping</H2>
      <ul className={list}>
        <li>
          <strong className="text-ink">Large bodies.</strong> A request&apos;s body is read as over HTTP/1.1 (see{" "}
          <Link href="/docs/networks/http/serving/">Serving</Link>): up to <C>buffered_body</C> whole into{" "}
          <C>r.body</C>, and a larger one, by its <C>content-length</C>, left for the handler to read with{" "}
          <C>r.read_body()</C> as its DATA frames come. A <C>content-length</C> past <C>max_body_bytes</C> gets 413
          before the body is read; a body without one is read whole.
        </li>
        <li>A read fails when the client ends its stream before the length it gave, or sends more. A body the handler doesn&apos;t read to its end is read and dropped after the answer, so the connection&apos;s other requests go on.</li>
        <li>
          <strong className="text-ink">A client that leaves.</strong> When the client closes its connection, or it is
          lost, the handlers still answering its requests are{" "}
          <Link href="/docs/concurrency/timeouts-and-cancellation/">cancelled</Link>, and no answer is sent, as over
          HTTP/1.1. A client that resets one request&apos;s stream alone is not watched yet.
        </li>
        <li>
          <strong className="text-ink">Stopping.</strong> On a stop signal, new HTTP/3 connections are closed at once.
          Each open one gets <C>GOAWAY</C> (RFC 9114 5.2), naming the first request it won&apos;t answer, so the client
          sends its later requests on a new connection. The requests under way finish, then the connection closes,
          within the same <C>drain_timeout</C>.
        </li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={H3_SPEC} line={53} symbol="A request's body is read as over HTTP/1.1" label="spec 14.11 · HTTP/3 bodies, leaving, GOAWAY" />
        <SrcRef file="stdlib/http/h3serving.kav" symbol="h3.goaway" label="GOAWAY sent" />
        <SrcRef file="tools/cli/tests/http3_serving.rs" line={158} symbol="http3_serving_reads_bodies_and_watches_its_clients" label="bodies and leaving clients, tested" />
      </div>
      <H2>Mutual TLS</H2>
      <P>
        With <C>clients</C> (PEM certificates), every HTTP/3 client must show a certificate one of them signed, as{" "}
        <Link href="/docs/networks/sockets/quic/#mutual-tls">net.listen_quic</Link> asks it. A client without one fails
        its handshake and never reaches the handler:
      </P>
      <SpecCode file="14-standard-library/11-http/05-http3.md" number="14.11.5" text="http3: true, clients: ca" />
      <ul className={list}>
        <li><C>clients</C> is for the QUIC side only. The TCP side asks for certificates when its listener does, so give <C>net.listen_tls</C> the same <C>clients</C>, as here.</li>
        <li><C>r.client_cert</C> holds the names on the client&apos;s certificate, over HTTP/3 as over TCP.</li>
        <li>A client proves who it is with <C>cert</C> and <C>key</C> on <C>net.connect_quic</C>.</li>
      </ul>
      <H2>A client that remembers</H2>
      <P>
        <C>http.get</C> keeps nothing between requests, so it stays on TCP. A <C>Client</C> from{" "}
        <C>http.new_client()</C> remembers where an <C>https://</C> server says it also speaks HTTP/3, in its{" "}
        <C>alt-svc</C> header, and sends its later requests to that server over HTTP/3:
      </P>
      <SpecCode file="14-standard-library/11-http/01-client.md" number="14.11.1" text="http.new_client()" />
      <Table header={CLIENT.header} rows={CLIENT.rows} wrapFirst />
      <ul className={list}>
        <li>The program holds the <C>Client</C> and passes it where requests are made. There is no hidden cache for the whole program, so a new client knows nothing, and a test starts from nothing. Copies share what it learned, so tasks can share one.</li>
        <li>It remembers per origin (scheme, host and port). The next <C>alt-svc</C> from there replaces it; <C>alt-svc: clear</C> makes it forget.</li>
        <li>When connecting over QUIC fails, as where UDP is blocked, it forgets the alternative and sends the request over TCP. Nothing was sent yet, so nothing is sent twice.</li>
        <li>A request that fails after it was sent over HTTP/3 fails, as it may have reached the server, and the next one goes over TCP.</li>
        <li>An <C>http://</C> URL always goes over TCP.</li>
      </ul>
      <Note>
        Not part of this version: a client keeping its HTTP/2 and HTTP/3 connections open for its next requests (it
        keeps <Link href="/docs/networks/http/redirects-and-retries/#connections-kept-open">HTTP/1.1 ones</Link>), an alternative on
        another host, and <C>alt-svc</C>&apos;s <C>ma</C> and <C>persist</C>. Over HTTP/3, also not yet: WebSockets
        and server-sent events (501), QPACK&apos;s dynamic table, and cancelling a handler when its client resets one
        request&apos;s stream alone.
      </Note>
      <Note>
        A TLS example needs certificates, which expire, so the server above isn&apos;t run on this page. The test below
        makes a fresh certificate authority and serves one handler over HTTP/1.1, HTTP/2 and HTTP/3 every time
        Kavach&apos;s tests run.
      </Note>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={H3_SPEC} line={30} symbol="Serving HTTP/3." label="spec 14.11 · serving HTTP/3" />
        <SrcRef file="docs/decisions/0022-http2-and-http3.md" label="decision 0022" />
        <SrcRef file="stdlib/http/h3serving.kav" label="std.http's HTTP/3 server" />
        <SrcRef file="tools/cli/tests/tls.rs" line={219} symbol="one_handler_answers_http3_beside_tcp" label="tested" />
        <SrcRef file={H3_SPEC} line={59} symbol="Mutual TLS over HTTP/3." label="spec 14.11 · mutual TLS over HTTP/3" />
        <SrcRef file="tools/cli/tests/tls.rs" line={276} symbol="quic_clients_prove_who_they_are" label="mutual TLS, tested" />
        <SrcRef file={CLIENT_SPEC} line={64} symbol="A client that remembers." label="spec 14.11 · a client that remembers" />
        <SrcRef file="stdlib/http/remembering.kav" symbol="pub fn new_client" />
        <SrcRef file="tools/cli/tests/http_client.rs" symbol="a_client_remembers_where_http3_is" label="remembering, tested" />
        <SrcRef file={`${TESTS}/http3-serving-needs-a-cert-and-key.kav`} label="a certificate needed, tested" />
      </div>
    </>
  ),
};
