# std-crypto

Usage cases for `std.crypto`: hashes, message authentication, password hashing, signatures and encryption. It needs no capability. Spec [14.19](../../../docs/spec/14-standard-library/19-crypto.md).

Digests and HMACs are checked against the values their standards publish (FIPS 180-4 and its examples, RFC 4231 and well-known vectors). Random keys, salts, tokens, nonces and signatures are never printed: cases check that what is sealed opens again, and what is signed verifies.

| Folder | Item | About |
|---|---|---|
| [sha256](sha256/README.md) | `std.crypto.sha256` | SHA-256 digests |
| [sha384](sha384/README.md) | `std.crypto.sha384` | SHA-384 digests |
| [sha512](sha512/README.md) | `std.crypto.sha512` | SHA-512 digests |
| [hmac-sha256](hmac-sha256/README.md) | `std.crypto.hmac_sha256` | HMAC-SHA-256 |
| [equal](equal/README.md) | `std.crypto.equal` | comparing bytes in constant time |
| [random-bytes](random-bytes/README.md) | `std.crypto.random_bytes` | secure random bytes |
| [token](token/README.md) | `std.crypto.token` | URL-safe random tokens |
| [hash-password](hash-password/README.md) | `std.crypto.hash_password` | Argon2id password hashes |
| [check-password](check-password/README.md) | `std.crypto.check_password` | checking a password |
| [ed25519-secret](ed25519-secret/README.md) | `std.crypto.ed25519_secret` | new Ed25519 secret keys |
| [ed25519-public](ed25519-public/README.md) | `std.crypto.ed25519_public` | an Ed25519 key's public key |
| [ed25519-sign](ed25519-sign/README.md) | `std.crypto.ed25519_sign` | Ed25519 signatures |
| [ed25519-verify](ed25519-verify/README.md) | `std.crypto.ed25519_verify` | checking Ed25519 signatures |
| [p256-secret](p256-secret/README.md) | `std.crypto.p256_secret` | new P-256 secret keys |
| [p256-public](p256-public/README.md) | `std.crypto.p256_public` | a P-256 key's public key |
| [p256-sign](p256-sign/README.md) | `std.crypto.p256_sign` | ECDSA P-256 signatures |
| [p256-verify](p256-verify/README.md) | `std.crypto.p256_verify` | checking P-256 signatures |
| [rsa-verify](rsa-verify/README.md) | `std.crypto.rsa_verify` | checking RSA signatures |
| [aes-key](aes-key/README.md) | `std.crypto.aes_key` | new AES-256 keys |
| [encrypt](encrypt/README.md) | `std.crypto.encrypt` | sealing with AES-256-GCM |
| [decrypt](decrypt/README.md) | `std.crypto.decrypt` | opening sealed data |

## Not covered yet

- The items added last (`ed25519_secret`, `ed25519_public`, the four `p256_` functions, `rsa_verify`, `aes_key`) have `basic`, a negative or failure case and `recipes` only; each README lists what is left.
