# 11.7 The test report

`kavach test` first runs the examples and `test` blocks, and counts them (`3 passed, 0 failed`); a file with none gets no such line. It ends with what it could and could not check (one function is `1 function`):

```
142 functions   138 ✓   1 ✗   3 weakly tested
weakly tested (no contract or example; only checked for panics):
  orders.kav:40   fn label(status: Status) -> String
never reached:
  billing.kav:88   BankError.Frozen is declared but never returned
```

**`never reached`** lists each variant of an error type (`! BankError`) that no code of the program makes: callers handle a case that can't happen, or the code that should give it is missing. It says nothing of an error a capability or an interface declares, whose implementation may be elsewhere.

A function whose `example` fails counts as `✗` there, even when its generated cases pass (`✗ half: an example failed`), and the run fails, as with any other failure.

The goal is not a coverage percentage. The goal is that every **weakly tested** line is a conscious choice.

`kavach test --suggest` asks an AI model to propose `ensure` and `example` lines for weakly tested functions. Suggestions are shown for review and are **never written without the developer accepting them**.
