import Link from "next/link";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import type { LessonDoc } from "@/lib/chapter";
import { Ex, H2, Note, P, Syntax } from "./parts";

// ---------- Sockets › Socket options, QUIC ----------
//
// Spec 14.10: the socket options of decision 0167 (no delay on by
// default, TCP keepalive, sharing a port, multicast groups), and QUIC
// connections, client and server, with their streams.

const SPEC = "docs/spec/14-standard-library/10-net.md";
const TESTS = "tests/conformance/14-standard-library";
const list = "m-0 flex list-disc flex-col gap-1.5 pl-5";

export const socketOptionsDoc: LessonDoc = {
  lead: "Four settings tune a socket: whether each write goes out at once, how soon a silent peer is noticed, whether listeners share a port, and which multicast groups a UDP socket hears. For everything else, the system's defaults hold.",
  simple: <>A socket&apos;s options are like a mailroom&apos;s rules: send each letter the moment it is written or wait to bundle a few, let several clerks share one counter, or sign up for a mailing list that reaches many people at once.</>,
  minutes: 4,
  before: ["networks/sockets/tcp", "networks/sockets/udp"],
  body: (
    <>
      <H2>Each write goes out at once</H2>
      <P>
        Every TCP connection starts with the system&apos;s delay for small writes (Nagle&apos;s algorithm) turned off,
        as in Go. So a request or an answer is sent when it is written, not 40 ms later. A program that writes many
        tiny pieces, and would rather send fewer packets, turns the delay back on with{" "}
        <C>conn.set_no_delay(false)</C>:
      </P>
      <Ex name="net/no-delay" />
      <ul className={list}>
        <li>The setting changes how the bytes go, never which bytes arrive.</li>
        <li>It holds for the connections <C>net.connect</C> and <C>net.connect_tls</C> make, those a listener accepts, and so those <Link href="/docs/networks/http/serving/">http.serve</Link> answers on.</li>
        <li><C>set_no_delay(true)</C> turns the delay off again. On a QUIC connection, which has no TCP under it, or on a closed one, it does nothing.</li>
      </ul>
      <H2>Seeing a lost peer early</H2>
      <P>
        A TCP connection whose other side is gone, such as a server that lost power, looks idle, not broken. A pooled
        connection then fails only when it is next used, and the system may wait hours before it gives up.{" "}
        <C>net.set_keepalive(conn, idle, interval, count)</C>, a function of <C>std.net</C>, asks the system to check:
        after <C>idle</C> with nothing received, it sends a probe every <C>interval</C>, and after <C>count</C> probes
        with no answer it drops the connection:
      </P>
      <Ex name="net/keepalive" />
      <ul className={list}>
        <li>A live peer answers the probes, and the program never sees them. A dropped connection&apos;s next <C>read</C> or <C>write</C> fails.</li>
        <li><C>idle</C> and <C>interval</C> count in whole seconds, rounded up, from 1 to 32,767; <C>count</C> goes from 1 to 127. Other values fail with <C>Failed</C> before the system is asked, as the <C>500</C> above does.</li>
        <li>It works on every TCP connection, made or accepted, plain or TLS. On a QUIC connection, which has keep-alive of its own, and on a closed one, it does nothing. On a <Link href="/docs/networks/sockets/unix-sockets/">Unix socket</Link> it fails with <C>Failed</C>.</li>
        <li>Keepalive is off until it is set. Setting it again changes the three values; there is no call to turn it off.</li>
        <li>It is a function, not a method of <C>Connection</C>, because it is written in Kavach, in <C>net.kav</C>, and a built-in type can&apos;t be given methods there yet.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="stdlib/net/net.kav" line={57} symbol="pub fn set_keepalive" />
        <SrcRef file="runtime/net/src/net/options.rs" line={35} symbol="set_keepalive" label="the system call" />
        <SrcRef file={`${TESTS}/net-keepalive-checks-a-silent-peer.kav`} label="keepalive, tested" />
      </div>
      <H2>Sharing a port</H2>
      <P>
        With <C>reuse_port: true</C>, several listeners that each ask for it may listen at the same address. On Linux
        the system spreads new connections across them, so a server can give each core its own listener and its own{" "}
        <C>accept</C> loop:
      </P>
      <Syntax code={'const first = try net.listen("0.0.0.0:8080", reuse_port: true)\nconst second = try net.listen("0.0.0.0:8080", reuse_port: true)   // Linux, macOS'} />
      <ul className={list}>
        <li>macOS lets them share the address, but doesn&apos;t promise to spread the connections.</li>
        <li>
          On Windows, <C>reuse_port: true</C> fails with <C>Failed(address, reason)</C>. Windows has no such option:
          its nearest one lets a second listener take the port while one of them gets every connection, so a server
          would seem to run on every core and use one.
        </li>
      </ul>
      <H2>Multicast groups</H2>
      <P>
        A UDP socket hears the datagrams sent to a multicast group once it joins it. <C>group</C> is an IPv4 multicast
        address (<C>224.0.0.0</C> to <C>239.255.255.255</C>) or an IPv6 one (<C>ff00::/8</C>), without a port:
      </P>
      <Syntax code={'const sock = try net.bind("0.0.0.0:5000")\ntry sock.join_multicast("239.1.2.3")\nconst d = try sock.receive()            // sent to 239.1.2.3:5000\ntry sock.leave_multicast("239.1.2.3")'} />
      <ul className={list}>
        <li>The group is joined on the system&apos;s default network interface.</li>
        <li>A socket hears a group&apos;s datagrams sent to its own port, so bind it at that port on every address, as <C>&quot;0.0.0.0:5000&quot;</C> does.</li>
        <li>An IPv4 group needs a socket bound to an IPv4 address, an IPv6 group an IPv6 one.</li>
        <li>Sending to a group is a plain <C>send</C> to the group&apos;s address and port. Datagrams sent from this machine come back to its own members too.</li>
        <li>Closing the socket leaves its groups.</li>
      </ul>
      <P>A text that is no multicast address fails before the system is asked:</P>
      <Ex name="net/not-a-group" />
      <Note>Joining a group changes what the machine&apos;s network card listens for, so the join above is shown, not run, on this page. The tests below run it.</Note>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={SPEC} line={93} label="spec 14.10 · socket options" />
        <SrcRef file="docs/decisions/0167-socket-options.md" label="decision 0167" />
        <SrcRef file="runtime/net/src/net/options.rs" line={17} symbol="set_no_delay" />
        <SrcRef file="runtime/net/src/net/options.rs" line={40} symbol="multicast" />
        <SrcRef file="runtime/net/src/net/listen.rs" line={66} symbol="listen" label="reuse_port" />
      </div>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={`${TESTS}/net-no-delay-changes-how-not-what-a-connection-sends.kav`} label="no delay, tested" />
        <SrcRef file={`${TESTS}/net-listeners-share-a-port-when-asked.kav`} label="sharing a port, tested" />
        <SrcRef file={`${TESTS}/net-udp-sockets-join-and-leave-multicast-groups.kav`} label="groups, tested" />
        <SrcRef file={`${TESTS}/net-joining-an-address-that-is-no-group-fails.kav`} label="not a group, tested" />
      </div>
    </>
  ),
};

export const quicDoc: LessonDoc = {
  lead: "QUIC carries many streams in one encrypted connection over UDP, each in order, none waiting for another's lost packets. It is what HTTP/3 runs on.",
  simple: <>A TCP connection is one queue: if one parcel goes missing, everything behind it waits. QUIC is a road with many lanes in one armoured truck: a lost parcel holds up only its own lane, and everything is locked inside.</>,
  minutes: 4,
  before: ["networks/sockets/tls", "networks/sockets/udp"],
  body: (
    <>
      <P>
        <C>net.connect_quic</C> opens a connection, offering protocols such as <C>h3</C>. Each request goes on a stream
        of its own. <C>net.listen_quic</C> is the server&apos;s side:
      </P>
      <Syntax
        code={
          '// The client\'s side.\nconst conn = try net.connect_quic("cloudflare-quic.com:443", ["h3"])\nconst s = try conn.open_stream(true)\ntry conn.write_stream(s, request, true)\nconst reply = try conn.read_stream(s)\n\n// The server\'s side.\nconst listener = try net.listen_quic("0.0.0.0:4433", cert, key, protocols: ["h3"])\nconst client = try listener.accept()\nconst stream = (try client.accept_stream()) ?? return\nconst request = try client.read_stream(stream)'
        }
      />
      <ul className={list}>
        <li>QUIC always runs over TLS 1.3. The client checks the server&apos;s certificate as <Link href="/docs/networks/sockets/tls/">connect_tls</Link> does, against the built-in roots and the PEM certificates in <C>roots:</C>.</li>
        <li>The server proves who it is with <C>cert</C> and <C>key</C>, as <C>listen_tls</C> does, and <C>key</C> takes a secret. It chooses the first of <C>protocols</C> a client offers; <C>conn.protocol()</C> says which.</li>
        <li><C>listener.accept()</C> gives each connection once its handshake is done.</li>
        <li><C>open_stream(two_way)</C> opens a stream, two-way or only for sending, and gives its number. It waits while the other side allows no more.</li>
        <li><C>accept_stream()</C> waits for the next two-way stream the other side opens, or gives <C>none</C> once the connection has ended. Like <C>accept</C>, it has no deadline unless <C>.timeout(d)</C> gives one, as it can to <C>net.connect_quic</C>.</li>
        <li><C>write_stream(s, data, done)</C> sends all of <C>data</C>; <C>done: true</C> ends the stream&apos;s sending side. <C>read_stream(s)</C> gives the bytes that came, or <C>none</C> once the other side has ended its side.</li>
        <li>A stream ended on both sides is forgotten: a read on it after its <C>none</C> fails. Streams only for sending that the other side opens are not read.</li>
        <li><C>read</C> and <C>write</C> fail on a QUIC connection, and the stream methods on a TCP one.</li>
        <li>A QUIC listener&apos;s connections share its UDP socket. Closing the listener refuses new clients and leaves the connections it accepted open.</li>
      </ul>
      <H2>Mutual TLS</H2>
      <P>
        As over TLS, a QUIC server can ask every client to prove who it is. <C>clients</C> on{" "}
        <C>net.listen_quic</C> holds the PEM certificates of the authorities it trusts; the client shows its own with{" "}
        <C>cert</C> and <C>key</C> on <C>net.connect_quic</C>:
      </P>
      <Syntax code={'const listener = try net.listen_quic("0.0.0.0:4433", cert, key, protocols: ["h3"], clients: ca)\nconst conn = try net.connect_quic("orders.internal:4433", ["h3"], roots: ca, cert: mine, key: my_key)'} />
      <ul className={list}>
        <li>A client without a certificate one of them signed fails its handshake, and <C>accept</C> never gives it.</li>
        <li><C>conn.client_cert()</C> gives the names on the client&apos;s certificate, and <C>conn.peer_certificate()</C> the certificate itself, as over <Link href="/docs/networks/sockets/tls/">TLS</Link>.</li>
        <li><C>key</C> takes a secret on both sides.</li>
      </ul>
      <P>Settings that aren&apos;t PEM fail before anything is sent, so this runs without a network:</P>
      <Ex name="net/quic-mutual-tls" />
      <P>
        Most programs never call these: <Link href="/docs/networks/http/serving-http-3/">http.serve</Link> answers
        HTTP/3 over QUIC, and <C>http.get3</C> asks over it.
      </P>
      <Note>
        A QUIC example needs certificates, which expire, so this one isn&apos;t run on this page. The HTTP/3 test below
        makes a fresh certificate authority and serves over QUIC every time Kavach&apos;s tests run.
      </Note>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={SPEC} line={52} label="spec 14.10 · QUIC" />
        <SrcRef file="docs/decisions/0022-http2-and-http3.md" label="decision 0022" />
        <SrcRef file="runtime/net/src/net/quic/listen.rs" line={27} symbol="listen" label="listening for QUIC" />
        <SrcRef file="runtime/net/src/net/quic/tests.rs" line={14} symbol="a_quic_handshake_agrees_on_http3" label="tested" />
        <SrcRef file="tools/cli/tests/tls.rs" line={219} symbol="one_handler_answers_http3_beside_tcp" label="served over QUIC, tested" />
        <SrcRef file={`${TESTS}/net-quic-listeners-prove-who-they-are.kav`} label="a certificate needed, tested" />
        <SrcRef file="tools/cli/tests/tls.rs" line={276} symbol="quic_clients_prove_who_they_are" label="mutual TLS, tested" />
        <SrcRef file={`${TESTS}/net-quic-mutual-tls-settings-are-checked.kav`} label="mutual TLS settings, tested" />
      </div>
    </>
  ),
};
