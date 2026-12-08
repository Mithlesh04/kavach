import Link from "next/link";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import type { LessonDoc } from "@/lib/chapter";
import { OpTable } from "./operator-tables";
import { Ex, H2, Note, P } from "./parts";

// ---------- Sockets › Unix sockets, IP addresses and networks ----------
//
// Spec 14.10: Unix sockets, with the user on the other side (decision
// 0188), and the IpAddress and Cidr types of std.net. The peer-user
// sample prints only a Bool, never a user id.

const SPEC = "docs/spec/14-standard-library/10-net.md";
const TESTS = "tests/conformance/14-standard-library";
const list = "m-0 flex list-disc flex-col gap-1.5 pl-5";

export const unixSocketsDoc: LessonDoc = {
  lead: "A Unix socket connects two programs on one machine, named by a path instead of a host and a port. net.connect_unix and net.listen_unix give the same Connection and Listener as TCP, and on Linux the server learns which user connected.",
  simple: <>A Unix socket is like an intercom between two rooms of one house: no address on the street, just a name on the wall. Only programs on the same machine can use it, and the house can tell you who pressed the button.</>,
  minutes: 4,
  before: ["networks/sockets/tcp"],
  body: (
    <>
      <P>
        PostgreSQL listens on one (<C>/var/run/postgresql/.s.PGSQL.5432</C>), and so does D-Bus. Both calls come from{" "}
        <C>std.net</C>. Here one program is both sides, with a socket file in its own folder:
      </P>
      <Ex name="net/unix" />
      <ul className={list}>
        <li>A Unix socket&apos;s connections are <C>Connection</C>s, as TCP&apos;s are: <C>read</C>, <C>write</C>, <C>close</C>, <C>.timeout(d)</C> and <C>start_tls</C> work the same.</li>
        <li><C>listen_unix</C> makes the socket file. Closing the listener, or its last holder letting it go, removes it, so the last line prints <C>false</C>.</li>
        <li><C>conn.peer()</C> and <C>listener.address()</C> give the path, on both sides: the program that connects has no path of its own.</li>
        <li>The path is absolute or relative to the working folder, at most about 100 bytes (107 on Linux and Windows, 103 on macOS). A longer one fails with <C>Failed</C>.</li>
        <li>Windows 10 and later has Unix sockets too: the same calls work there, and the socket file is removed the same way.</li>
      </ul>
      <H2>When it fails</H2>
      <P>Nobody listening at the path is <C>Refused</C>, whether no file is there or one a stopped program left behind:</P>
      <Ex name="net/unix-refused" />
      <P>
        <C>listen_unix</C> fails with <C>Failed</C> when any file is already at the path, even a socket file left
        behind. That is why the first sample removes an old one first, with <C>fs.remove</C>:
      </P>
      <Ex name="net/unix-taken" />
      <H2>Who connected</H2>
      <P>
        <C>conn.peer_user()</C> gives the user id of the program on the other side, as the system recorded it when they
        connected: an <C>Int?</C>. The other program can&apos;t change it, so a server can trust it, as
        PostgreSQL&apos;s <C>peer</C> sign-in does. This sample prints only whether one was found where it should be:
      </P>
      <Ex name="net/peer-user" />
      <ul className={list}>
        <li>On Linux it is the user id. On macOS and Windows it is <C>none</C> for now, so the sample checks that <C>found</C> is <C>true</C> exactly on Linux.</li>
        <li>A TCP connection carries no user, so it is <C>none</C> there on every system:</li>
      </ul>
      <Ex name="net/tcp-no-user" />
      <H2>Capabilities</H2>
      <P>
        Unix sockets need <C>Net</C>, as TCP does. A narrower <C>uses Net(host:, port:)</C> names hosts and ports,
        which a Unix socket has none of, so under one both calls fail with <C>Denied</C>. See{" "}
        <Link href="/docs/agents/capabilities/narrower-network-access/">Narrower network access</Link>.
      </P>
      <Note>
        Not yet: passing open files to the other program over a Unix socket (<C>SCM_RIGHTS</C>), and the peer&apos;s
        user on macOS and Windows.
      </Note>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={SPEC} line={183} label="spec 14.10 · Unix sockets" />
        <SrcRef file="docs/decisions/0188-peer-credentials-through-rustix.md" label="decision 0188" />
        <SrcRef file="runtime/net/src/net/unix.rs" line={18} symbol="pub fn connect_unix" />
        <SrcRef file="runtime/net/src/net/unix.rs" line={50} symbol="pub fn listen_unix" />
        <SrcRef file={`${TESTS}/net-unix-sockets-have-no-host-or-port.kav`} label="no host or port, tested" />
      </div>
    </>
  ),
};

export const ipDoc: LessonDoc = {
  lead: "IpAddress holds an IPv4 or IPv6 address, and Cidr a network: an address and how many of its first bits name the network. A server checks a client's address against an allow-list with them.",
  simple: <>An IP address is a house number on the internet. A network, such as 10.0.0.0/8, is a whole street: every house number that starts the same way. contains asks whether a house is on the street.</>,
  minutes: 4,
  before: ["networks/sockets/tcp"],
  body: (
    <>
      <P>
        Both types come from <C>std.net</C>, written in Kavach in <C>net.kav</C>. They are what PostgreSQL&apos;s{" "}
        <C>inet</C> and <C>cidr</C> hold:
      </P>
      <Ex name="net/ip-allow" />
      <H2>Every function and method</H2>
      <OpTable
        title="Reading, checking and writing"
        sample="net/t-ip"
        formHeader="Written"
        resultNote={`ten is net.parse_cidr("10.0.0.0/8"). Each example is printed.`}
        rows={[
          ["net.parse_ip(text)", "Read an address", "IPv4 as four numbers", 'net.parse_ip("192.0.2.7")'],
          ["net.parse_ip(text)", "Read IPv6", "Written back short: lower case, no leading zeros, the longest run of zeros as ::", 'net.parse_ip("2001:DB8:0:0::1")'],
          ["net.parse_cidr(text)", "Read a network", "An address, /, and the prefix's length in bits", 'net.parse_cidr("2001:db8::/32")'],
          ["net.parse_cidr(text)", "One address", "An address alone is a network of that one address", 'net.parse_cidr("192.0.2.7")'],
          ["network.contains(ip)", "Contains", "Whether the address's first prefix bits are the network's", 'ten.contains(try net.parse_ip("10.1.2.3"))'],
          ["network.contains(ip)", "Another family", "An IPv4 network holds no IPv6 address, even one that carries IPv4", 'ten.contains(try net.parse_ip("::ffff:10.0.0.1"))'],
          ["{ip}, ip.display()", "As text", "As print and templates write it", '`client {try net.parse_ip("::1")}`'],
          ["ip.version", "Version", "4 or 6", '(try net.parse_ip("192.0.2.7")).version'],
          ["network.prefix", "Prefix", "How many first bits name the network", '(try net.parse_cidr("192.0.2.7/24")).prefix'],
        ]}
      />
      <ul className={list}>
        <li>A network keeps its address as written: <C>192.0.2.7/24</C> is that address, in the network <C>192.0.2.0/24</C>. <C>contains</C> compares only the first <C>prefix</C> bits.</li>
        <li><C>IpAddress</C> has the fields <C>version</C> and <C>w0</C> to <C>w3</C>, the address&apos;s 128 bits, 32 at a time (IPv4 is in <C>w3</C>). <C>Cidr</C> has <C>address</C> and <C>prefix</C>. Two are equal when their fields are.</li>
        <li><C>std.net</C>&apos;s own addresses, such as <C>conn.peer()</C>, stay text with a port: <C>203.0.113.7:51234</C>.</li>
      </ul>
      <H2>Text that is no address</H2>
      <P>
        Anything else fails with <C>Failed(address: text, reason)</C>: a prefix longer than the address, a leading zero
        in IPv4 (which some systems read as octal), and a zone such as <C>%eth0</C>:
      </P>
      <Ex name="net/ip-refused" />
      <H2>In JSON</H2>
      <P>Both are text in JSON, as <C>display</C> writes them, and decoding reads text as the parse functions do:</P>
      <Ex name="net/ip-json" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={SPEC} line={156} label="spec 14.10 · IP addresses and networks" />
        <SrcRef file="stdlib/net/net.kav" line={85} symbol="pub type IpAddress" />
        <SrcRef file="stdlib/net/net.kav" line={106} symbol="pub type Cidr" />
        <SrcRef file="stdlib/net/net.kav" line={145} symbol="pub fn parse_ip" />
        <SrcRef file="stdlib/net/net.kav" line={157} symbol="pub fn parse_cidr" />
        <SrcRef file={`${TESTS}/net-ip-addresses-and-networks.kav`} label="tested" />
        <SrcRef file={`${TESTS}/net-addresses-are-text-in-json.kav`} label="JSON, tested" />
      </div>
    </>
  ),
};
