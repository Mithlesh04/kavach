import Link from "next/link";
import { CodeBlock } from "@/components/code-block";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import { Terminal } from "@/components/terminal";
import type { LessonDoc } from "@/lib/chapter";
import { loadProject } from "@/lib/samples";
import { Ex, H2, Note, P, SpecCode, Syntax } from "./parts";
import { Limits } from "./limits";
import { ModuleTable, Table } from "./spec-table";

// ---------- Sockets ----------

export const socketsDoc: LessonDoc = {
  lead: "std.net speaks the protocols under HTTP: TCP connections, UDP datagrams, TLS encryption and QUIC.",
  simple: <>These are the basic ways programs talk across a network. TCP is like a phone call that keeps everything in order, UDP like postcards that may get lost, and TLS locks the conversation so nobody else can read it.</>,
  minutes: 5,
  before: ["networks/http"],
  body: (
    <>
      <Ex name="net/echo" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>conn.read()</C> gives the bytes that came, or <C>none</C> once the other side has closed: <C>?? break</C> ends the loop then.</li>
        <li>While a task waits for the network, the program&apos;s other tasks run.</li>
        <li>Copies of a connection share it, so one task may read it while another writes to it: a write waiting for room doesn&apos;t hold up the read, nor the other way round.</li>
        <li>Addresses are text, <C>&quot;host:port&quot;</C>; port <C>0</C> asks the system for a free one. Text with no port, or a port past 65535, fails with <C>Failed(address, reason)</C>.</li>
      </ul>
      <H2>Every function</H2>
      <ModuleTable file="10-net.md" number="14.10" first="Function or method" />
      <P>
        A failed operation gives a <C>NetError</C>: <C>Refused(address)</C>, <C>TimedOut(address)</C>,{" "}
        <C>Failed(address, reason)</C> or <C>Denied(address)</C>. <C>Denied</C> is an address that a{" "}
        <C>uses Net(host:, port:)</C> around the call doesn&apos;t allow, so nothing was sent: see{" "}
        <Link href="/docs/agents/capabilities/narrower-network-access/">Narrower network access</Link>.
      </P>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="stdlib/net/net.kav" line={13} symbol="pub type NetError" />
        <SrcRef file="tests/conformance/08-capabilities/network-access-keeps-to-its-host.kav" label="Denied, tested" />
        <SrcRef file="docs/spec/14-standard-library/10-net.md" line={27} symbol="one task may read a connection" label="spec 14.10 · read and write at once" />
        <SrcRef file="runtime/net/src/net/poller.rs" line={131} symbol="waiters" label="a reader and a writer, each woken" />
        <SrcRef file="tests/conformance/14-standard-library/net-one-connection-reads-and-writes-at-once.kav" label="read and write at once, tested" />
      </div>
      <H2>Limits and sizes</H2>
      <Limits id="network" />
    </>
  ),
};

export const tcpDoc: LessonDoc = {
  lead: "TCP is a connection: bytes arrive complete and in order. net.listen and accept on one side, net.connect on the other.",
  simple: <>TCP is like a phone call: one side waits for calls, the other dials, and then words arrive in the order they were said. It is one long stream, so the two sides must agree how to tell where each message ends.</>,
  minutes: 2,
  body: (
    <>
      <Ex name="net/echo" />
      <P>TCP carries a stream of bytes, not messages: a protocol on top of it, as HTTP is, says where one message ends.</P>
      <H2>Several tasks writing</H2>
      <P>Tasks may share a connection and write to it at the same time. Each <C>write</C> goes out whole, one after the other, so their bytes never mix:</P>
      <Ex name="net/whole-writes" />
      <P>A write that is cancelled or runs out of time may have sent a part of its bytes. The next one goes on from there.</P>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/14-standard-library/10-net.md" label="spec 14.10 · one write at a time" />
        <SrcRef file="tests/conformance/14-standard-library/net-writes-from-several-tasks-go-out-whole.kav" label="tested" />
      </div>
      <H2>Closed when let go</H2>
      <P>
        <C>conn.close()</C> closes a connection, and so does letting it go: when its last holder&apos;s block ends, it is
        closed, as a value with <Link href="/docs/memory/automatic-memory/freed-immediately/#cleanup-of-your-own-drop">Drop</Link> is.
        So a connection a function opens and doesn&apos;t return is closed when the function ends, and the other side
        reads the end:
      </P>
      <Ex name="net/close-holder" />
      <P>A listener is closed the same way, and so is an HTTP/2 client.</P>
      <SrcRef file="tests/conformance/14-standard-library/connections-close-with-their-last-holder.kav" label="tested" />
    </>
  ),
};

// Results read from content/samples/net/udp-batch.expect.
const UDP_BATCH = [
  ["`sock.send_all(datagrams)`", "Sends each datagram, in order, to the address in its `from`", "`client.send_all(batch)`", "the three, in order, to the server"],
  ["`sock.receive_some()`", "Waits for at least one datagram, then gives every one already waiting, up to 64", "`server.receive_some()`", "`[\"a\", \"b\", \"c\"]`, gathered until all three came"],
];

export const udpDoc: LessonDoc = {
  lead: "UDP sends datagrams: single messages with no connection, fast, but each may be lost, doubled or come out of order.",
  simple: <>UDP is like sending postcards: no call to set up, so it is quick, but a card can get lost or arrive late. It suits games and live audio, where a late answer is useless anyway.</>,
  minutes: 4,
  body: (
    <>
      <Ex name="net/udp" />
      <P>
        Each datagram says who sent it, in <C>from</C>, so a server can answer. Use UDP where a late answer is
        worthless anyway, as in games and live audio; use TCP or QUIC when every byte must arrive.
      </P>
      <H2>Many datagrams at a time</H2>
      <P>
        A game server sends and receives thousands of datagrams a second, and one system call for each costs more
        than the datagram. <C>send_all</C> and <C>receive_some</C> carry many in one go:
      </P>
      <Ex name="net/udp-batch" />
      <Table header={["Method", "What it does", "In the sample", "Result"]} rows={UDP_BATCH} />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>
          For <C>send_all</C>, a datagram&apos;s <C>from</C> is where it goes. So one batch can go to many addresses,
          and a datagram you received is answered by changing only its <C>data</C>.
        </li>
        <li>
          Every address is checked against <C>uses Net</C> and looked up first. If one is refused or not found, the
          call fails and nothing was sent.
        </li>
        <li>
          <C>receive_some</C> waits as long as <C>receive</C> does, unless <C>.timeout(d)</C> says otherwise.{" "}
          <C>send_all</C> has the usual 30-second deadline. An empty list sends nothing.
        </li>
        <li>
          The datagrams are the same as with <C>send</C> and <C>receive</C>: each whole, and lost, doubled or
          reordered as UDP always may be. Only the number of system calls changes. Today Linux sends a batch in one
          call (<C>sendmmsg</C>, up to 64); receiving, and other systems, still take one call a datagram.
        </li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/14-standard-library/10-net.md" label="spec 14.10 · datagrams in batches" />
        <SrcRef file="docs/decisions/0209-udp-in-batches.md" label="decision 0209" />
        <SrcRef file="runtime/net/src/net/udp_batch.rs" line={18} symbol="pub const BATCH" label="udp_batch.rs" />
        <SrcRef file="tests/conformance/14-standard-library/net-udp-batches-carry-many-datagrams.kav" label="tested" />
        <SrcRef file="tests/conformance/14-standard-library/net-udp-batches-check-every-address-first.kav" label="addresses first, tested" />
      </div>
    </>
  ),
};

export const tlsDoc: LessonDoc = {
  lead: "net.connect_tls encrypts a connection and checks the server's certificate; there is no way to skip the check.",
  simple: <>TLS is like a sealed envelope plus an ID check: nobody on the way can read the messages, and the certificate proves the server is who it says it is.</>,
  minutes: 3,
  body: (
    <>
      <Syntax
        code={
          'const conn = try net.connect_tls("example.com:443", protocols: ["h2", "http/1.1"])\n\n// a company\'s own certificate authority, and a client certificate (mutual TLS)\nconst inside = try net.connect_tls("billing.internal:443", roots: ca, cert: mine, key: my_key)\n\n// a server\nconst listener = try net.listen_tls("0.0.0.0:443", cert, key, clients: ca)'
        }
      />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>TLS 1.3, or 1.2 for servers without 1.3. The server&apos;s certificate must be valid for the host name, checked against the root certificates built into Kavach and any you add in <C>roots</C>.</li>
        <li><C>protocols</C> offers protocols to the server (ALPN); <C>conn.protocol()</C> says which one it chose.</li>
        <li>With <C>clients</C>, a server accepts only clients whose certificate one of those authorities signed. <C>conn.client_cert()</C> then gives the names on it, <C>ClientCert(common_name:, dns:, uris:)</C>, to allow callers by name; a SPIFFE id such as <C>spiffe://shop/orders</C> is one of the <C>uris</C>.</li>
        <li><C>conn.peer_certificate()</C> gives the other side&apos;s certificate as DER <C>Bytes</C>, or <C>none</C> without TLS. It is for channel binding, such as SCRAM&apos;s <C>tls-server-end-point</C>, which hashes it.</li>
        <li><C>key</C> takes a <Link href="/docs/agents/secrets/">secret</Link>, so a key read with <C>env</C> or kept in a <C>secret</C> field needs no <C>reveal</C>.</li>
        <li>A slow or silent client can&apos;t hold up the others: handshakes go on side by side.</li>
      </ul>
      <H2>The system&apos;s certificates</H2>
      <P>
        With <C>roots: &quot;system&quot;</C>, the server&apos;s certificate is checked against the certificates the
        operating system trusts, instead of the roots built into Kavach. A company that installs its own certificate
        authority on its machines is then trusted without the program carrying its certificate:
      </P>
      <SpecCode file="14-standard-library/10-net.md" number="14.10" text={'roots: "system"'} />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>It is opt-in. Without it, a program checks certificates the same way on every machine, whatever the machine has installed.</li>
        <li>It works on <C>net.connect_tls</C>, <C>conn.start_tls</C> and <C>net.connect_quic</C>, on <C>http.request</C> and <C>http.get3</C>, and on an HTTP <Link href="/docs/networks/http/serving-http-3/#a-client-that-remembers">Client</Link>.</li>
        <li>The store is the current user&apos;s trusted roots on Windows, the trust settings on macOS, and OpenSSL&apos;s file and folder (such as <C>/etc/ssl/certs</C>) on Linux. <C>SSL_CERT_FILE</C> or <C>SSL_CERT_DIR</C>, when set, take its place.</li>
        <li>It is read once, the first time a connection asks for it. A store that can&apos;t be read, or holds no usable certificate, fails the call with <C>Failed</C>, its reason starting with <C>roots:</C>, before anything is sent.</li>
        <li><C>&quot;system&quot;</C> is the whole value: the system&apos;s store and PEM certificates are not combined.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/14-standard-library/10-net.md" line={127} label="spec 14.10 · the system's certificates" />
        <SrcRef file="docs/decisions/0180-system-certificate-roots.md" label="decision 0180" />
        <SrcRef file="runtime/net/src/net/tls.rs" line={75} symbol="fn roots" />
        <SrcRef file="tools/cli/tests/tls.rs" line={323} symbol="system_roots_trust_what_the_store_holds" label="tested" />
      </div>
      <H2>TLS begun on a plain connection</H2>
      <P>
        Some protocols speak plain TCP first and then switch to TLS, as PostgreSQL&apos;s <C>SSLRequest</C> and
        SMTP&apos;s <C>STARTTLS</C> do. <C>conn.start_tls</C> is the client&apos;s side, <C>conn.accept_tls</C> the
        server&apos;s:
      </P>
      <Syntax
        code={
          '// the client asks in plain text, then starts TLS\ntry plain.write("TLS?".bytes())\nconst answer = try plain.read()\nconst secured = try plain.start_tls("db.internal", roots: ca)\n\n// the server answers, then accepts TLS\nconst asked = try plain.read()\ntry plain.write("S".bytes())\nconst conn = try plain.accept_tls(cert, key)'
        }
      />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>Each gives the encrypted connection. The plain <C>conn</C> is closed from then on, so nothing is sent in the clear by mistake.</li>
        <li><C>start_tls</C> checks the server&apos;s certificate against <C>host</C> and takes the other settings of <C>connect_tls</C>; <C>accept_tls</C> takes those of <C>listen_tls</C>.</li>
        <li><C>.timeout(d)</C> sets the deadline of either, as it does for <C>read</C>.</li>
      </ul>
      <Note>
        A TLS example needs certificates, which expire, so this one isn&apos;t run on this page. The test below makes a
        fresh certificate authority and runs exactly this, mutual TLS and TLS begun on a plain connection included,
        every time Kavach&apos;s tests run.
      </Note>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="tools/cli/tests/tls.rs" label="the TLS test" />
        <SrcRef file="tests/conformance/14-standard-library/tls-upgrades-that-fail-are-errors.kav" label="failed upgrades, tested" />
        <SrcRef file="tests/conformance/08-capabilities/tls-keys-take-secrets.kav" label="secret keys, tested" />
        <SrcRef file="docs/decisions/0099-client-certificate-names.md" label="decision 0099" />
        <SrcRef file="docs/decisions/0021-tls-through-rustls.md" label="decision 0021" />
      </div>
    </>
  ),
};

export const timeoutsDoc: LessonDoc = {
  lead: "Every network wait gives up after 30 seconds. .timeout(d) sets a shorter or longer deadline for one call.",
  simple: <>A timeout is like deciding how long you will wait at a bus stop before you give up and walk. Without one, a program could wait forever for a server that never answers.</>,
  minutes: 2,
  body: (
    <>
      <Ex name="net/timeout" />
      <P>
        The server here never answers. Without a deadline a program could wait forever for it; with one, the call
        fails with <C>TimedOut</C> and the program decides what to do.
      </P>
      <H2>A name with several addresses</H2>
      <P>
        A host name can have several addresses, such as an IPv6 one and an IPv4 one. <C>net.connect</C> and{" "}
        <C>net.connect_tls</C>, <C>net.connect_quic</C>, and HTTP and gRPC calls over them, try the addresses in
        the order the system gives them, and use the first that connects. When one fails, or hasn&apos;t answered
        within 250 ms, the next begins beside it (RFC 8305). So an address that is slow to refuse doesn&apos;t hold
        up one that works: on Windows <C>localhost</C> is <C>::1</C> and then <C>127.0.0.1</C>, and a server
        listening only on <C>127.0.0.1</C> is reached in about 250 ms. When every address fails, the last error is
        the one you get.
      </P>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="runtime/net/src/net/race.rs" line={23} symbol="fn race" />
        <SrcRef file="runtime/net/src/net/race.rs" line={94} symbol="a_slow_address_does_not_hold_up_the_next" label="tested" />
      </div>
      <H2>A port nobody listens on</H2>
      <P>
        Connecting to a port nobody listens on fails with <C>Refused</C>, and so does an HTTP or gRPC call that
        connects there. <C>net.free_port()</C> gives such a port:
      </P>
      <Ex name="net/refused" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>On Linux and macOS the answer comes at once.</li>
        <li>On Windows it takes about 2 seconds: when the other side refuses, Windows tries twice more before it gives up, and Kavach waits for its answer. With a name of several addresses, the call fails when all of them have.</li>
        <li>With a <C>.timeout(d)</C> shorter than that, the call fails with <C>TimedOut</C> instead of <C>Refused</C>.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/14-standard-library/10-net.md" line={84} label="spec 14.10 · a port nobody listens on" />
        <SrcRef file="tests/conformance/14-standard-library/net-a-port-nobody-listens-on-is-refused.kav" label="tested" />
        <SrcRef file="tests/conformance/14-standard-library/http-a-refused-connection-is-a-network-error.kav" label="HTTP, tested" />
        <SrcRef file="stdlib/net/net.kav" line={36} symbol="pub fn free_port" />
      </div>
    </>
  ),
};

// ---------- gRPC ----------

const proto = loadProject("grpc/proto", ["src/main.kav"]);

export const grpcDoc: LessonDoc = {
  lead: "gRPC services from your own Kavach types: no .proto file to write first, no code generator, and any gRPC library can call them.",
  simple: <>gRPC is a common way for programs to ask each other to do work, like sending a request form and getting a reply form back. In Kavach, your own types are the forms, so programs in other languages can call yours.</>,
  minutes: 5,
  before: ["networks/http", "types/records"],
  body: (
    <>
      <Ex name="grpc/sub-call" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>The handler reads the request into an <C>Order</C> and answers with a <C>Placed</C>. The types are the messages.</li>
        <li><C>grpc.failed(3, …)</C> answers with a gRPC status; 3 is <C>INVALID_ARGUMENT</C>. The client gets it as <C>Status(code, message)</C>.</li>
        <li>The message travels in the <C>grpc-message</C> trailer, percent-encoded as gRPC has it, so a CR or LF in it can&apos;t add a line: <C>{"grpc.failed(7, `100% denied\\n`)"}</C> sends <C>100%25 denied%0A</C>. The client&apos;s <C>Status</C> holds the message as it was.</li>
        <li><C>http://</C> means HTTP/2 without encryption, as inside a company&apos;s network; <C>https://</C> uses TLS.</li>
      </ul>
      <H2>Every function</H2>
      <ModuleTable file="14-grpc.md" number="14.14" first="Function" />
    </>
  ),
  deeper: (
    <>
      <P>
        Messages are Protocol Buffers worked out from each type: field <C>n</C> of a record is its <C>n</C>th
        declared field. Calls are HTTP/2 <C>POST</C>s with the status in a trailer, as the gRPC standard says, so a
        Go, Java or Python service can call a Kavach one, and the other way round.
      </P>
      <P>
        A field holding its type&apos;s zero value (<C>0</C>, <C>0.0</C>, <C>false</C>, <C>&quot;&quot;</C>, an empty
        list or dict) is left out, as proto3 does, and reads back as that value: <C>Count(n: 0)</C> encodes as no
        bytes at all. Two kinds of field are written even then, so they decode as they were: one whose default is
        another value (<C>qty: Int = 1</C> holding <C>0</C>), and an optional one holding a zero value.
      </P>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/14-standard-library/14-grpc.md" label="spec 14.14 · std.grpc" />
        <SrcRef file="docs/decisions/0027-grpc-as-a-module.md" label="decision 0027" />
        <SrcRef file="tests/conformance/14-standard-library/grpc-status-messages-are-percent-encoded.kav" label="messages percent-encoded, tested" />
        <SrcRef file="tests/conformance/14-standard-library/grpc-encode-leaves-out-zero-values.kav" label="zero values left out, tested" />
      </div>
    </>
  ),
};

export const grpcServerStreamDoc: LessonDoc = {
  lead: "The server answers with many messages, and the client handles each as it arrives: order tracking, live prices, logs.",
  simple: <>Like a delivery app that keeps sending updates: one question, then many answers over time. The client deals with each answer as soon as it comes, without waiting for the last one.</>,
  minutes: 3,
  body: (
    <>
      <Ex name="grpc/sub-server-stream" />
      <P><C>grpc.reply_stream</C> sends a list as one message each; <C>grpc.each</C> runs its function for every message as it comes, not after the last one.</P>
    </>
  ),
};

export const grpcClientStreamDoc: LessonDoc = {
  lead: "The client sends many messages on one call, and the server answers once: uploads, batches, totals.",
  simple: <>Like handing a cashier your items one by one and getting one receipt at the end. The client sends many messages, and the server answers once.</>,
  minutes: 3,
  body: (
    <>
      <Ex name="grpc/sub-client-stream" />
      <P><C>grpc.read_all</C> gives every message the client sent, in order. A handler written for one message still works: <C>grpc.read</C> gives the first.</P>
    </>
  ),
};

export const grpcTwoWayDoc: LessonDoc = {
  lead: "Two-way streams send many messages each way; a conversation answers each message as it arrives.",
  simple: <>Like a conversation on the phone: both sides send messages, and each side answers what the other just said.</>,
  minutes: 4,
  body: (
    <>
      <Ex name="grpc/sub-two-way" />
      <P>With <C>each_stream</C>, the client sends everything, then reads the answers. For a real back-and-forth, hold a conversation: each side answers the other&apos;s last message.</P>
      <Ex name="grpc/sub-talk" />
      <P>The client&apos;s function gives the next messages to send, or <C>none</C> to end its side.</P>
    </>
  ),
};

export const grpcProtoDoc: LessonDoc = {
  lead: "kavach proto writes the .proto file for your types, so a service in any other language can generate matching code.",
  simple: <>Programs in other languages need a description of your messages in a format they all understand: a <C>.proto</C> file. Kavach writes it from your types, so a team using another language can make code that matches yours.</>,
  minutes: 2,
  body: (
    <>
      <CodeBlock code={proto.files[0].code} file="src/main.kav" />
      <Terminal session={proto.output ?? ""} />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>A union becomes a message with a <C>oneof</C>; a list is <C>repeated</C>; a dict with text keys is a <C>map</C>.</li>
        <li>Add new fields at the end of a record: older clients keep working. Reordering fields breaks them.</li>
      </ul>
    </>
  ),
};
