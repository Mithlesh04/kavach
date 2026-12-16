# Security

Kavach is a language for safe software, so security reports come first.

## Reporting a problem

**Report it in private:** open the repository's [Security page](https://github.com/Mithlesh04/kavach/security) and choose **Report a vulnerability**. Only the maintainers see the report. Say:

- what you found
- steps to reproduce it, with what `kavach --version` prints
- the impact you expect

If that button isn't there, [open an issue](https://github.com/Mithlesh04/kavach/issues/new) that says only that you found a security problem and asks how to send the rest. Issues are public, so leave the details out.

## What happens next

1. We aim to reply within 3 working days, and say whether we can reproduce it.
2. We fix it in a new version of the newest release, and test that it stays fixed.
3. The release notes name the problem, the versions that have it, and you, if you want that.

Please keep the details private until a fixed version is out.

## Versions that get fixes

The newest release. Older ones don't get fixes of their own: update to the newest.

## Scope

- The compiler accepting a program that breaks a language guarantee (memory safety, capability checks, contracts, secrets).
- The runtime failing to enforce agent limits, approvals or audit logging.
- A plugin getting out of its sandbox.
- The standard library's handling of hostile input: network data, files, JSON, certificates.
- The install scripts, the release archives, and how packages are fetched and checked against `kavach.lock`.

Kavach has had no outside security audit. What else 1.0 doesn't promise is in [What Kavach 1.0 is, and what it isn't](docs/vision/version-1.md).
