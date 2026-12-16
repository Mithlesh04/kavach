# 14.19 std.crypto

Hashes, message authentication, password hashing, signatures and encryption, from vetted libraries: `ring`, which TLS already uses, and `argon2` for passwords ([decision 0093](../../decisions/0093-std-crypto.md)). None of it is written by hand, and none of it needs a capability: it changes nothing outside the program (8.1).

A parameter marked `secret` takes a secret or a plain value; `-> secret` says the result is one (*Keys are secrets*, below).

| Function | Gives |
|---|---|
| `crypto.sha256(secret data) -> Bytes<len: 32>`, `crypto.sha384(secret data) -> Bytes<len: 48>`, `crypto.sha512(secret data) -> Bytes<len: 64>` | The SHA-256, SHA-384 or SHA-512 digest of `data` (`Bytes`), its length in its type (2.13). SHA-384 is what channel binding (RFC 5929) needs for a certificate signed with it |
| `crypto.hmac_sha256(secret key, secret data) -> Bytes<len: 32>` | HMAC-SHA-256 of `data` with `key` |
| `crypto.equal(secret a, secret b) -> Bool` | Whether two `Bytes` are the same, taking the same time wherever they differ, so a secret can't be guessed byte by byte from timing |
| `crypto.random_bytes(n) -> Bytes ! MemoryError` | `n` random bytes from the system's secure generator; a `MemoryError` when `n` is past 1 GB or the system won't give `n` bytes, a panic when not handled (5.10). A negative `n` breaks its contract, `require n >= 0`: a panic, and a compile error when `n` is known (7.7). |
| `crypto.token() -> String` | 32 random bytes as URL-safe base64 text, 43 characters with no `=` padding: a session id, a reset link, an API key |
| `crypto.hash_password(secret password) -> String` | The password hashed with Argon2id, a new salt each time, as one text (`$argon2id$v=19$…`) to store |
| `crypto.check_password(secret password, secret hash) -> Bool` | Whether `password` is the one `hash` was made from; `false` for a `hash` that isn't one |
| `crypto.ed25519_secret() -> secret Bytes` | A new Ed25519 secret key |
| `crypto.ed25519_public(secret key) -> Bytes ! CryptoError` | The public key that goes with the secret key `key` |
| `crypto.ed25519_sign(secret key, secret data) -> Bytes ! CryptoError` | The signature of `data` |
| `crypto.ed25519_verify(public, secret data, signature) -> Bool` | Whether `signature` is `data` signed by the key `public` goes with |
| `crypto.p256_secret() -> secret Bytes`, `p256_public(secret key)`, `p256_sign(secret key, secret data)`, `p256_verify(public, secret data, signature)` | The same with ECDSA on P-256 and SHA-256, as JWTs (`ES256`) and WebAuthn use |
| `crypto.rsa_verify(n, e, secret data, signature, pss: false) -> Bool` | Whether `signature` is `data` signed with RSA and SHA-256 by the public key with modulus `n` and exponent `e` (big-endian `Bytes`, as a JWK's `n` and `e` decode): PKCS #1 v1.5 (`RS256`), or PSS (`PS256`) with `pss: true`. Keys of 2048 to 8192 bits; any other, an empty `n` included, gives `false`. Only checking: OpenID Connect providers sign ID tokens this way, and a service signs its own with Ed25519 or P-256 |
| `crypto.aes_key() -> secret Bytes` | A new 256-bit AES key |
| `crypto.encrypt(secret key, secret data) -> Bytes ! CryptoError` | `data` sealed with AES-256-GCM: a new random nonce, then the ciphertext and its tag |
| `crypto.decrypt(secret key, sealed) -> Bytes ! CryptoError` | `data` back; fails with `Tampered` when `sealed` was changed or the key is another |

`CryptoError` is `BadKey(reason)` for a key of the wrong kind or size, or `Tampered`.

**Sizes.** A secret key is a PKCS #8 document that holds its public key too: 83 bytes for Ed25519, 138 for P-256. A public key is 32 bytes for Ed25519, and 65 for P-256 (the uncompressed point, `0x04` first). A signature is 64 bytes for both; for P-256 it is `r` then `s`, 32 bytes each, as JWTs (`ES256`) carry it. An AES key is 32 bytes.

**Ed25519 signing is deterministic; P-256 signing is not.** Ed25519, by its design, gives the same signature each time the same key signs the same data, so tests can compare its signatures. P-256 mixes a fresh random value into each signature, so signing the same data twice gives two different signatures, both valid: test a P-256 signature with `p256_verify`, never by comparing it.

```kavach
const key = crypto.p256_secret()
const first = try crypto.p256_sign(key, "order 7".bytes())
const again = try crypto.p256_sign(key, "order 7".bytes())
print(first == again)   // false: each P-256 signature differs
print(crypto.p256_verify(try crypto.p256_public(key), "order 7".bytes(), again))   // true
```

```kavach
use std.crypto

fn main() ! Error uses Env, Console {
    const password = try env("APP_PASSWORD")
    const stored = crypto.hash_password(password)
    print(crypto.check_password(password, stored))          // true
    print(crypto.check_password("", stored))                // false

    const key = crypto.aes_key()
    const sealed = try crypto.encrypt(key, "card 4242".bytes())
    print(try crypto.decrypt(key, sealed) == "card 4242".bytes())   // true

    const signing = crypto.ed25519_secret()
    const signature = try crypto.ed25519_sign(signing, "order 7".bytes())
    print(crypto.ed25519_verify(try crypto.ed25519_public(signing), "order 7".bytes(), signature))   // true
}
```

**Keys are secrets** (decided by a maintainer, 2026-12-16). The parameters `key` and `password` are `secret` (8.7), and so is the data hashed, signed, sealed or compared, as a program signs and seals secrets too. A public key, a signature and sealed data are for others to see, so their parameters take no secret. The hash `hash_password` gives is not a secret, and `check_password` takes it plain or secret (decided by a maintainer, 2026-12-16): a stolen hash can be guessed at for as long as a thief likes, so a program may keep it in a `secret` field. The result of `ed25519_secret()`, `p256_secret()` and `aes_key()` is a secret, as if they were `-> secret Bytes`: it can't be printed or logged, and a field, a parameter or a result that holds one is marked `secret`. The compile error says so.

```kavach
type Signer {
    secret key: Bytes
}

fn new_key() -> secret Bytes {
    crypto.aes_key()
}

fn seal(secret key: Bytes, text: String) -> Bytes ! CryptoError {
    try crypto.encrypt(key, text.bytes())
}

const signer = Signer(key: crypto.ed25519_secret())
print(signer.key)                            // compile error: a secret
try fs.write_bytes("signer.key", reveal(signer.key))   // saved on purpose, and visible in review
```

A key the program reads itself, with `env` (10.13) or from a file, is given to these functions as it is: a plain value fits a `secret` parameter. One written in the program gets a warning (8.7).
