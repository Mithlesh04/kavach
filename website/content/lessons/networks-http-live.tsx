import Link from "next/link";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import type { LessonDoc } from "@/lib/chapter";
import { specTables } from "@/lib/spec-tables";
import { Ex, H2, Note, P, SpecCode } from "./parts";
import { ModuleTable, Table } from "./spec-table";

// ---------- HTTP › WebSockets and events, Reading events, Testing handlers ----------
//
// Spec 14.11.6, 14.11.10 and 14.11.9 (decisions 0092 and 0248):
// connections that stay open, on both ends, and calling a handler in a
// test with no socket or on a free port.

const DIR = "14-standard-library/11-http";
const SOCKETS_FILE = `${DIR}/06-websockets.md`;
const EVENTS_FILE = `${DIR}/10-event-source.md`;
const TESTING_FILE = `${DIR}/09-testing.md`;
const TESTS = "tests/conformance/14-standard-library";
const list = "m-0 flex list-disc flex-col gap-1.5 pl-5";

/** Spec 14.11's tables of WebSockets and event streams. */
const socketTable = () => {
  const [first, control] = specTables(SOCKETS_FILE, "14.11.6").filter((x) => x.header[0] === "Written");
  if (!first || !control) throw new Error("spec 14.11.6: no tables of http.websocket");
  // The control table says what a handshake and a close take in full, so its rows win.
  const own = first.rows.filter((r) => !/http\.websocket|ws\.close/.test(r[0]));
  return { header: first.header, rows: [...control.rows, ...own].map((r) => r.map((c) => c.replace(/ \(above\)| \(\*[^*]+\*, below\)/g, ""))) };
};

export const httpSocketsDoc: LessonDoc = {
  lead: "A handler can answer with a connection that stays open: a WebSocket, for messages both ways, or an event stream, for news the server sends.",
  simple: <>A normal request is like a letter and its reply. A WebSocket is like a phone call: once it is open, both sides talk whenever they like. An event stream is like a radio: the server keeps sending, and the browser listens.</>,
  minutes: 4,
  before: ["networks/http/serving"],
  body: (
    <>
      <P>
        <C>http.websocket(r, session)</C> accepts a WebSocket, then hands the connection to <C>session</C>, on the
        connection&apos;s own task, until it returns. This one answers every message:
      </P>
      <Ex name="http/websocket" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>ws.receive()</C> gives the next message, <C>WsMessage.Text</C> or <C>WsMessage.Binary</C>, or <C>none</C> once the other end closed, so <C>?? break</C> ends the loop.</li>
        <li>A request that isn&apos;t a WebSocket gets 400.</li>
        <li>Pings are answered without the program seeing them.</li>
        <li>A session that panics ends alone: its connection closes, and the server goes on. So does an event feed.</li>
        <li>One task may <C>receive</C> while other tasks send on the same WebSocket. Sends take turns, in the order they asked, and each writes its whole message, so two messages never mix on the wire. Receiving is for one task at a time.</li>
      </ul>
      <H2>Events</H2>
      <P>
        <C>http.events(r, feed)</C> answers with server-sent events, which a browser reads with{" "}
        <C>EventSource</C>. Each line of the data becomes a <C>data:</C> line:
      </P>
      <Ex name="http/events" />
      <P>
        A line break in an event&apos;s name or id would let text from outside add events of its own. So one there is a
        compile error when the text is known, and a panic otherwise:
      </P>
      <Ex name="http/events-line.fails" />
      <P>
        A Kavach program reads such a stream with <C>http.event_source</C>: see{" "}
        <Link href="/docs/networks/http/reading-events/">Reading events</Link>.
      </P>
      <H2>Agreeing on a language</H2>
      <P>
        A client can offer subprotocols, names for what the messages mean. The server takes the first of its own that
        the client offered. Closing can say why, and the other end reads it with <C>ws.closed()</C>:
      </P>
      <Ex name="http/ws-control" />
      <ul className={list}>
        <li><C>ws.protocol()</C> is the name both ends chose, or <C>&quot;&quot;</C> for none.</li>
        <li><C>ws.closed()</C> is <C>none</C> until <C>receive</C> gave <C>none</C>, and when the connection was lost without a close.</li>
        <li>A close code is 1000 to 4999, but not 1004 to 1006 or 1015, and a reason is at most 123 bytes. Anything else panics.</li>
        <li><C>headers:</C> on <C>http.websocket_connect</C> sends a token with the first request.</li>
      </ul>
      <H2>Which pages may connect</H2>
      <P>
        Any web page can try to open a WebSocket to any server, with the user&apos;s cookies. The browser says which
        page it is in <C>origin</C>, so <C>http.websocket</C> checks it. This server is <C>shop.example.com</C>:
      </P>
      <Ex name="http/ws-origin" />
      <ul className={list}>
        <li>The server&apos;s own pages may connect, and the ones in <C>origins:</C>. Others get 403.</li>
        <li>A request without <C>origin</C>, from a program that isn&apos;t a browser, is accepted.</li>
      </ul>
      <H2>Is the other end still there?</H2>
      <P>
        A connection can die without a goodbye. <C>ws.ping()</C> asks the other end to answer, and{" "}
        <C>ws.heard_ms()</C> is when anything last came from it. One task pings while another receives:
      </P>
      <SpecCode file={SOCKETS_FILE} number="14.11.6" text="fn keep_alive" />
      <H2>How long to wait</H2>
      <P>
        <C>ws.receive()</C> waits 30 seconds, and fails with <C>TimedOut</C> when nothing at all comes in that time.{" "}
        <C>wait:</C> sets another time. The WebSocket goes on as it was, so you can simply call <C>receive</C> again:
      </P>
      <Ex name="http/ws-wait" />
      <ul className={list}>
        <li>A ping, a pong or a part of a message counts as something. A part that came is kept for the next <C>receive</C>.</li>
        <li>Use <C>wait:</C>, not <C>.timeout(d)</C>: that one cancels the task that reads, and loses what it had read.</li>
        <li>A send has 30 seconds to go out too, or its own <C>wait:</C>. When the other end doesn&apos;t read, the send fails with <C>TimedOut</C> and the connection is closed, as half a message may be out.</li>
      </ul>
      <H2>A message in pieces, and compressed</H2>
      <P>
        <C>ws.send_pieces</C> sends one message from a stream: a file, or a model&apos;s answer as it comes. Each piece
        goes out at once, and the other end&apos;s <C>receive</C> gives the whole message. With <C>compress: true</C>{" "}
        on both ends, messages can also go compressed. The program reads the same text either way:
      </P>
      <Ex name="http/ws-pieces" />
      <ul className={list}>
        <li><C>text: true</C> makes the message text; without it, it is bytes.</li>
        <li>Another task&apos;s message waits until the last piece is out.</li>
        <li>When only one end asks for compression, messages go as they are. Browsers offer it by themselves. A message under 128 bytes, or one that wouldn&apos;t come out smaller, is never compressed.</li>
        <li>Compression is off by default. It costs time for each message, and a secret sent in one message with text an attacker chose can be guessed from its size.</li>
      </ul>
      <H2>Every function</H2>
      <Table header={socketTable().header} rows={socketTable().rows} />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>A message larger than <C>max_body_bytes</C> closes the socket with status 1009, also one that only grows past it when unpacked. Text that isn&apos;t UTF-8 closes it with 1007, and a frame that breaks the protocol with 1002. <C>receive</C> then fails and says why.</li>
        <li>A WebSocket or an event stream counts as a connection, not as a request in flight.</li>
        <li>Over HTTP/2 and HTTP/3 neither is offered yet: such a request gets 501.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={`docs/spec/${SOCKETS_FILE}`} label="spec 14.11 · WebSockets and events" />
        <SrcRef file="tests/conformance/14-standard-library/http-websockets-and-events.kav" label="tested" />
        <SrcRef file="tests/conformance/14-standard-library/websocket-sends-from-many-tasks-stay-whole.kav" label="sends from many tasks, tested" />
        <SrcRef file={`${TESTS}/http-websocket-subprotocols-are-chosen-by-the-server.kav`} label="subprotocols, tested" />
        <SrcRef file={`${TESTS}/http-websocket-close-codes-reach-the-other-end.kav`} label="closing, tested" />
        <SrcRef file={`${TESTS}/http-websocket-origins-are-checked.kav`} label="origins, tested" />
        <SrcRef file={`${TESTS}/http-websocket-pings-are-heard.kav`} label="pings, tested" />
        <SrcRef file={`${TESTS}/websocket-waits-have-deadlines.kav`} label="waits, tested" />
        <SrcRef file={`${TESTS}/websocket-pieces-go-as-one-message.kav`} label="pieces, tested" />
        <SrcRef file={`${TESTS}/websocket-messages-are-compressed-when-both-agree.kav`} label="compression, tested" />
        <SrcRef file={`${TESTS}/websocket-breaks-of-the-protocol-close-it.kav`} label="broken frames, tested" />
        <SrcRef file={`${TESTS}/http-text-in-an-event-never-adds-a-line.kav`} label="events, tested" />
        <SrcRef file="docs/decisions/0303-websocket-compression-message-by-message.md" label="decision 0303" />
        <SrcRef file="docs/decisions/0092-websockets-and-server-sent-events.md" label="decision 0092" />
      </div>
    </>
  ),
};

export const httpEventSourceDoc: LessonDoc = {
  lead: "http.event_source reads a server's event stream as a browser's EventSource does, and connects again when the connection ends.",
  simple: <>Some servers send news as it happens, over a connection that stays open. Kavach listens, hands you each piece of news, and calls back when the line drops, saying what it heard last so nothing is missed.</>,
  minutes: 3,
  before: ["networks/http/calling-an-api"],
  body: (
    <>
      <P>This server ends the connection after two events, as a restart would. The client comes back for the rest:</P>
      <Ex name="http/event-source" />
      <ul className={list}>
        <li><C>news.next()</C> waits for the next event and gives <C>none</C> once the server says there are no more, with a 204.</li>
        <li>The client waits before it connects again: 3 seconds, or what the server asked for with <C>retry:</C>.</li>
        <li>It sends the last id it saw in <C>last-event-id</C>, so the server can go on from there.</li>
        <li>When it can&apos;t connect again, <C>next()</C> fails with that error. Calling <C>next()</C> once more tries again.</li>
        <li>An answer that isn&apos;t 200 fails with <C>Status(code)</C>, and one that isn&apos;t an event stream with <C>BadMessage</C>.</li>
      </ul>
      <ModuleTable file={EVENTS_FILE} number="14.11.10" first="Written" />
      <P>
        <C>http.event_source</C> also takes <C>headers:</C>, for a token, and <C>last_event_id:</C>, to go on from an
        id the program saved. To send events, see{" "}
        <Link href="/docs/networks/http/websockets-and-events/#events">WebSockets and events</Link>.
      </P>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={`docs/spec/${EVENTS_FILE}`} label="spec 14.11.10 · reading events" />
        <SrcRef file="docs/decisions/0248-http-tests-and-live-connections.md" label="decision 0248" />
        <SrcRef file="stdlib/http/eventsource.kav" line={179} symbol="pub fn event_source" />
        <SrcRef file={`${TESTS}/http-event-source-reconnects-with-the-last-id.kav`} label="coming back, tested" />
        <SrcRef file={`${TESTS}/http-event-source-reads-the-event-format.kav`} label="the format, tested" />
      </div>
    </>
  ),
};

export const httpTestingDoc: LessonDoc = {
  lead: "http.call runs a handler on a request you describe, with no network. http.test_server serves it on a free port for tests that need a real connection.",
  simple: <>A handler is an ordinary function, so a test can hand it a request and look at the answer. No server has to start, and no port can be taken.</>,
  minutes: 3,
  before: ["networks/http/serving", "errors/testing/test-blocks"],
  body: (
    <>
      <Ex name="http/call.test" />
      <P>
        <C>http.call(handler, method, target)</C> builds the request as a server would, and gives the answer as a
        client reads it:
      </P>
      <Ex name="http/call" />
      <ul className={list}>
        <li>The target is split into <C>r.path</C> and <C>r.query</C>.</li>
        <li>A streamed answer comes back whole, in <C>body</C>.</li>
        <li>A handler that panics gives 500, as on a server. So does an answer whose headers can&apos;t be sent.</li>
        <li>Header names come back in small letters, and a <C>HEAD</C> answer has no body.</li>
        <li>The server&apos;s own headers, such as <C>content-length</C>, are not added.</li>
        <li>An answer that takes over the connection, such as a WebSocket, comes back with its status, and its session doesn&apos;t run.</li>
      </ul>
      <H2>With a real connection</H2>
      <P>
        A client, a WebSocket or a limit needs a real server. <C>http.test_server</C> serves the handler on a free
        port of <C>127.0.0.1</C> while its block runs, then stops it:
      </P>
      <Ex name="http/test-server.test" />
      <Note>
        The test says <C>uses Net</C>, because a <Link href="/docs/errors/testing/test-blocks/">test</Link> runs with no
        capabilities unless you give it some. <C>http.call</C> needs none.
      </Note>
      <ModuleTable file={TESTING_FILE} number="14.11.9" first="Function" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={`docs/spec/${TESTING_FILE}`} label="spec 14.11.9 · testing handlers" />
        <SrcRef file="stdlib/http/testing.kav" line={28} symbol="pub fn call" />
        <SrcRef file="stdlib/http/testing.kav" symbol="pub fn test_server" />
        <SrcRef file={`${TESTS}/http-call-runs-a-handler-without-a-socket.kav`} label="http.call, tested" />
        <SrcRef file={`${TESTS}/http-test-server-serves-while-its-block-runs.kav`} label="http.test_server, tested" />
      </div>
    </>
  ),
};
