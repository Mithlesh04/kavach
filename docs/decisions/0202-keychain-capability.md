# 0202. The system's secret store, behind a `Keychain` capability

- **Status:** Accepted (a maintainer chose the Keychain capability and fake-only Windows tests, 2026-12-08)
- **Date:** 2026-12-08
- **Changes:** spec 8.1, 14.30 ("The system's secret store"), 11.5, 11.8

## Context

A desktop program that signs in to a service has to keep a token or password between runs. Kept in a file of its own, it sits in plain text where any program run by the person can read it, and it goes into backups. Every system has a store meant for this, locked with the person's login: Windows' Credential Manager, the Secret Service on Linux (GNOME Keyring, KWallet), the Keychain on macOS. The UI framework's asks (to-do step 7 item 2, ask 31) ask for it behind a capability.

Two questions: which capability guards it, and how a test runs code that uses it without touching the store of the machine that runs the test.

## Decision

- **A new capability, `Keychain`** (spec 8.1), as a maintainer chose (2026-12-08). What a person keeps there is private, as what they copied (`Clipboard`) and what is said near the machine (`Microphone`) are, so it gets its own name, and `kavach audit` shows which code can read it.
- **Three functions in `std.app`** (spec 14.30): `app.secret_get(service, name) -> secret String? ! AppError`, `app.secret_set(service, name, secret value) ! AppError` and `app.secret_remove(service, name) ! AppError`. The value goes in through a `secret` parameter and comes back as a secret result (8.7, [decision 0094](0094-secret-results.md)), so it never reaches `print` or a log unseen. Errors are `AppError.Unavailable`, as for the rest of `std.app`.
- **The same rules on every system.** `service` and `name` are not empty and hold no NUL; `service` holds no `/`, as Windows keys a credential by one name, `service/name`; a value is UTF-8 of at most 2,560 bytes, Windows' limit. They are checked before the store is asked.
- **Windows: Credential Manager through its API**, in `runtime/process`, with no new crate: `CredWriteW`, `CredReadW`, `CredDeleteW` and `CredFree` from `windows-sys`, already a dependency (a new feature, `Win32_Security_Credentials`). A generic credential named `service/name`, its user `name`, kept for this user on this machine (`CRED_PERSIST_LOCAL_MACHINE`). These calls are `unsafe`, each with a `SAFETY:` comment; this record allows them, beside [decision 0110](0110-std-system.md)'s system calls there.
- **Linux: the Secret Service over D-Bus**, over `zbus` as [decision 0198](0198-dbus-on-linux.md) chose; not built yet. Until then each call fails with `Unavailable`. **macOS:** not built; each call fails with `Unavailable`.
- **Tests never touch a real store.** `Keychain` is one of the devices every `test` block fakes (11.8), and generated tests fake it too (11.5): a store in memory, empty at the start. Under `kavach test` without a fake, a call fails rather than reach the machine. The Windows code's unit tests check only the arguments it would pass; nothing calls the API in a test, on any machine.

## Consequences

- A program keeps a person's secrets where the system protects them, with one call on Windows today.
- Code that reads the store says so in its signature, and the secret type rules keep the value out of logs.
- Linux and macOS programs get `Unavailable` until their stores are built; a program has to handle that error anyway, as a store can be locked.
- The real Windows calls are run only by hand: no test checks them against a real Credential Manager.

## Alternatives considered

- **`System.critical.read` and `.write`.** Those parts are about the machine and everyone on it (serial numbers, users, ending programs); a person's own passwords are a different thing, and every program that signs in would need a capability that also ends programs.
- **`Fs`.** The store isn't a file, and `Fs` would let any code that writes files read every password.
- **The `keyring` crate.** It covers all three systems, but brings its own dependencies (and on Linux its own D-Bus crate, while task 09 chooses one for the whole runtime), for four Windows calls.
- **Values as UTF-16, as some other tools keep them.** UTF-8 is what Kavach's text is, and fits more in Windows' 2,560 bytes; a value another program kept as UTF-16 fails with `Unavailable` rather than come back garbled.
