# 11.4 Shrinking and found cases

When a run fails, Kavach **shrinks** the input to the smallest one that still fails, then prints it:

```
✗ withdraw: ensure failed
    ensure result.balance == account.balance - amount
  smallest failing input:
    account = Account(owner: "", balance: 0.1)
    amount  = 0.2
  saved to tests/found/bank.kavf  (replayed on every run)
```

- Failing inputs are saved in `tests/found/`, one file per module (`tests/found/bank.kavf` for `bank.kav`, `billing.invoice.kavf` for `billing/invoice.kav`, and `tests.refund.kavf` for the story `tests/refund.kav`). These files are **generated**: commit them, but never edit them by hand. Their first line is a comment that says so.
- `tests/found/` is the project's own (10.3). A file in no project (no `kavach.toml` in its folder or above it) saves no found cases, so trying out a lone file, or running a conformance test, leaves no files behind: `kavach test` prints each case under its failure instead, ready to paste into an `example`:

  ```
  kavach test tools/fee.kav     # saves nothing
  ```

  ```
    found case, not saved (no kavach.toml): fee(9223372036854775807)
  ```
- Each line is one call, with its arguments written the way Kavach code writes values, so the file is easy to read in a review:

  ```
  withdraw(Account(owner: "", balance: 0.1), 0.2)
  Account.deposit(Account(owner: "a", balance: 0), -1)
  ```
- Every run replays all found cases first, so a fixed bug stays fixed.
- A found case whose value breaks a type's `invariant` (7.3), written after the case was saved, can't be built by any program, so it is no case any more: the run takes it out of its file and says so (`dropped a saved case that breaks the invariant …`).
- `kavach test --keep` turns a found case into an `example` clause on the function, so it becomes visible documentation. It does this once the case passes (after the fix): the example says what the call gives now, `== value` or `fails error`, and the case leaves `tests/found/`; a file there whose last case leaves is removed. A case that still fails stays found, and `--keep` says why and ends with exit code 1, as for any failing test (10.5; proposed, for a maintainer's review), whether or not other cases became examples.
