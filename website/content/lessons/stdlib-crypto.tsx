import Link from "next/link";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import type { LessonDoc } from "@/lib/chapter";
import { Ex, H2, Note, P } from "./parts";
import { ModuleTable } from "./spec-table";

// ---------- Cryptography ----------

const CRYPTO_SPEC = "docs/spec/14-standard-library/19-crypto.md";

export const cryptoDoc: LessonDoc = {
  lead: "std.crypto hashes, signs and seals data, and stores passwords safely. It comes from vetted libraries, and needs no capability.",
  simple: <>Cryptography is like the locks, seals and signatures of the post office: a seal shows a letter was opened, a signature shows who sent it, and a lock keeps it private. <C>std.crypto</C> gives you tested ones, so you never build your own.</>,
  minutes: 5,
  before: ["standard-library/bytes"],
  body: (
    <>
      <H2>Passwords</H2>
      <P>
        Never store a password itself. Store its hash, and check a login against it. <C>hash_password</C> uses
        Argon2id with a new salt each time, so the same password never gives the same text twice. The password goes
        in through a <Link href="/docs/agents/secrets/secret-parameters/"><C>secret</C> parameter</Link>, so it
        can&apos;t be printed on the way:
      </P>
      <Ex name="crypto/passwords" />
      <P>
        The hash isn&apos;t a secret by itself, and <C>check_password</C> takes it plain or secret. Whoever steals a
        hash can guess at the password for as long as they like, so a <C>secret</C> field, as here, is a good place
        for it.
      </P>
      <H2>Keys are secrets</H2>
      <P>
        A key that <C>ed25519_secret()</C>, <C>p256_secret()</C> or <C>aes_key()</C> makes is a{" "}
        <Link href="/docs/agents/secrets/">secret</Link>. It can&apos;t be printed or logged:
      </P>
      <Ex name="crypto/key-print.fails" />
      <P>
        A field, a parameter or a result that holds one is marked <C>secret</C>, and the compile error says so when
        it isn&apos;t. Here <C>secret key: Bytes</C> fixes it:
      </P>
      <Ex name="crypto/key-plain.fails" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>A function that makes a key and returns it says <C>-&gt; secret Bytes</C>.</li>
        <li>To save a key on purpose, write <C>reveal(key)</C>, where review can see it.</li>
        <li>The data you hash, sign, seal or compare may be a secret too. A public key, a signature and sealed data are for others to see, so their parameters take no secret.</li>
        <li>A key read with <C>env</C> or from a file is given to these functions as it is. One written in the program gets a warning: see <Link href="/docs/agents/secrets/keys-in-the-program/">Keys in the program</Link>.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="tests/conformance/14-standard-library/crypto-new-keys-are-secret.kav" label="new keys, tested" />
        <SrcRef file="tests/conformance/14-standard-library/crypto-only-keys-take-secrets.kav" label="what takes a secret, tested" />
        <SrcRef file="tests/conformance/14-standard-library/crypto-check-password-takes-a-secret-hash.kav" label="a secret hash, tested" />
      </div>
      <H2>Sealing data</H2>
      <P>
        <C>encrypt</C> seals data with AES-256-GCM. Only the same key opens it. Another key, or sealed data that was
        changed even by one bit, fails with <C>Tampered</C> instead of giving wrong data. A key of the wrong size
        fails with <C>BadKey</C>:
      </P>
      <Ex name="crypto/seal" />
      <H2>Signatures</H2>
      <P>
        A signature proves who wrote some data. The secret key signs; anyone with the public key can check, but
        can&apos;t sign:
      </P>
      <Ex name="crypto/sign" />
      <P>
        Ed25519, by its design, gives the same signature each time one key signs the same data, so a test can compare
        its signatures. P-256 mixes a fresh random value into each signature, so signing the same data twice gives two
        different signatures, both valid. Test a P-256 signature with <C>p256_verify</C>, never by comparing it:
      </P>
      <Ex name="crypto/p256-twice" />
      <P>
        Sizes, in bytes. A secret key is a PKCS #8 document that holds its public key too. A P-256 public key is the
        uncompressed point, <C>0x04</C> first, and its signature is <C>r</C> then <C>s</C>, 32 bytes each, as JWTs
        (<C>ES256</C>) carry it. An AES key is 32 bytes. Even a secret key&apos;s length is a secret, so showing it
        takes a <C>reveal</C>:
      </P>
      <Ex name="crypto/sizes" />
      <SrcRef file={CRYPTO_SPEC} label="spec 14.19 · sizes and signing" />
      <H2>Hashes, tokens and comparing</H2>
      <Ex name="crypto/hashes" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>Bytes</C> prints in hexadecimal, so the SHA-256 digest of <C>abc</C> is shown as it is usually written.</li>
        <li>A digest has its length in its type: <C>sha256</C> gives a <C>Bytes&lt;len: 32&gt;</C>, which goes wherever <C>Bytes</C> may. See <Link href="/docs/standard-library/bytes/">Bytes</Link>.</li>
        <li><C>hmac_sha256</C> proves a message came from someone who knows the key, as payment webhooks do.</li>
        <li>Compare secrets with <C>crypto.equal</C>, not <C>==</C>: it takes the same time wherever they differ, so a secret can&apos;t be guessed a byte at a time from how long the answer takes.</li>
        <li><C>token()</C> gives 32 random bytes as 43 letters of URL-safe text: a session id or a reset link.</li>
        <li><C>random_bytes(n)</C> fails with a <Link href="/docs/errors/running-out-of-memory/">MemoryError</Link> when <C>n</C> is past 1 GB, or the system won&apos;t give that many, before asking for any; not handled, it is a panic.</li>
        <li>A negative <C>n</C> breaks its contract, <C>require n &gt;= 0</C>: a panic. A known negative <C>n</C>, as <C>random_bytes(-1)</C>, is a compile error.</li>
      </ul>
      <H2>Every function</H2>
      <ModuleTable file="19-crypto.md" number="14.19" first="Function" />
      <P><C>CryptoError</C> is <C>BadKey(reason)</C> for a key of the wrong kind or size, or <C>Tampered</C>.</P>
      <Note>
        Keep keys outside the program, in the environment or a secret store: see{" "}
        <Link href="/docs/tools/environment-variables/">Environment Variables</Link>.
      </Note>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={CRYPTO_SPEC} label="spec 14.19 · std.crypto" />
        <SrcRef file="tests/conformance/14-standard-library/crypto-hashes-signs-and-seals.kav" label="tested" />
        <SrcRef file="tests/conformance/14-standard-library/crypto-checks-rsa-signatures.kav" label="RSA checks, tested" />
        <SrcRef file="runtime/net/src/crypto.rs" line={60} symbol="fn random_bytes" />
        <SrcRef file="tests/conformance/14-standard-library/crypto-random-bytes-too-many-fails-with-a-memory-error.kav" label="too many bytes, tested" />
        <SrcRef file="docs/decisions/0093-std-crypto.md" label="decision 0093" />
      </div>
    </>
  ),
};

// ---------- Base64 ----------

export const base64Doc: LessonDoc = {
  lead: "std.base64 writes bytes as text and reads them back, in the standard alphabet or the URL-safe one. Tokens, cookies and email use it.",
  simple: <>Some places only carry plain letters, like a form that takes text only. Base64 turns any bytes into letters, digits and a few signs, so they travel safely, and turns them back into the same bytes at the other end.</>,
  minutes: 3,
  before: ["standard-library/bytes"],
  body: (
    <>
      <Ex name="base64/encode" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>url: true</C> uses <C>-</C> and <C>_</C> instead of <C>+</C> and <C>/</C>, so the text can go in a URL. Tokens such as JWTs use it, with <C>pad: false</C>.</li>
        <li>It needs no capability: it changes nothing outside the program.</li>
      </ul>
      <H2>Strict decoding</H2>
      <P>
        Decoding is strict, so one value has one text, which signed tokens rely on. Padding may be left out, but when
        it is there it must be right:
      </P>
      <Ex name="base64/strict" />
      <P>
        Text with several faults fails with the first of these four that it has, in the order above: a bad character
        anywhere wins over a bad length, and bad padding over extra bits. An <C>=</C> is padding, never a bad
        character, even where it doesn&apos;t belong. <C>a+bcd</C> has a bad length, but in the URL-safe alphabet its{" "}
        <C>+</C> is a bad character, and that comes first:
      </P>
      <Ex name="base64/first-fault" />
      <SrcRef file="docs/spec/14-standard-library/20-base64.md" line={19} label="spec 14.20 · the first fault" />
      <ModuleTable file="20-base64.md" number="14.20" first="Function" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/14-standard-library/20-base64.md" label="spec 14.20 · std.base64" />
        <SrcRef file="tests/conformance/14-standard-library/base64-encodes-and-decodes.kav" label="tested" />
      </div>
    </>
  ),
};
