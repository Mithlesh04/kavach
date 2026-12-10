# 8. Capabilities and agents

Conformance tests for spec chapter [8. Capabilities and agents](../../../docs/spec/08-capabilities-and-agents/README.md). Format: [../README.md](../README.md). Built-in capabilities (8.1) are checked at compile time; declared capabilities and agents (8.2–8.8) run in the interpreter, with native code to follow.

| Spec | Test | Rule | Expects |
|---|---|---|---|
| 8.1 | [pub-functions-list-their-uses.kav](pub-functions-list-their-uses.kav) | A `pub` function must write its `uses` clause for what it uses beyond the package's defaults. | compile error |
| 8.1 | [uses-clause-limits-capabilities.kav](uses-clause-limits-capabilities.kav) | A function with a `uses` clause can only use the capabilities it lists, and the package's defaults. | compile error |
| 8.1 | [calls-need-the-callees-capabilities.kav](calls-need-the-callees-capabilities.kav) | A function may only call functions whose capabilities it also has. | compile error |
| 8.1 | [private-functions-infer-uses.kav](private-functions-infer-uses.kav) | A private function may leave out `uses`; the compiler infers it. | runs |
| 8.1 | [inferred-uses-reach-pub-functions.kav](inferred-uses-reach-pub-functions.kav) | Inferred capabilities count when a `pub` function calls a private one. | compile error |
| 8.1 | [debug-needs-no-capability.kav](debug-needs-no-capability.kav) | `debug()` needs no capability. | runs |
| 8.7, 2.11 | [reveal-lets-a-secret-through.kav](reveal-lets-a-secret-through.kav) | `reveal(value)` deliberately lets a secret through, where it would otherwise be refused. | runs |
| 8.1 | [reading-files-is-granted-apart.kav](reading-files-is-granted-apart.kav) | `uses Fs.read` allows reading files only. | compile error |
| 8.1 | [file-access-stays-inside-its-folder.kav](file-access-stays-inside-its-folder.kav) | With `uses Fs("folder")`, file operations (also in callees and tasks) must stay inside the folder, or fail with `Denied`. | runs |
| 8.1 | [rename-and-copy-stay-inside-the-folder.kav](rename-and-copy-stay-inside-the-folder.kav) | Inside `uses Fs("folder")`, both paths of `fs.rename`, `fs.copy`, `fs.copy_all` and `fs.symlink` must be in the folder, or the call fails with `Denied` for the one outside. | runs |
| 8.1 | [file-folders-are-written-in-the-code.kav](file-folders-are-written-in-the-code.kav) | The folder of `uses Fs("…")` is written in the code as text, never taken from a value. | compile error |
| 8.1 | [network-access-keeps-to-its-host.kav](network-access-keeps-to-its-host.kav) | With `uses Net(host: "…")`, every address named (also in callees and tasks) must have that host, compared as text, or the call fails with `Denied`. | runs |
| 8.1 | [network-access-keeps-to-its-port.kav](network-access-keeps-to-its-port.kav) | With `uses Net(port: n)`, every address listened at, bound, connected to or sent to must have port `n`, or the call fails with `Denied`. | runs |
| 8.1 | [network-hosts-are-written-in-the-code.kav](network-hosts-are-written-in-the-code.kav) | The host of `uses Net(host: …)` is written in the code as text, never taken from a value. | compile error |
| 8.1 | [network-ports-go-from-1-to-65535.kav](network-ports-go-from-1-to-65535.kav) | The port of `uses Net(port: n)` is a whole number from 1 to 65535, written in the code. | compile error |
| 8.1 | [network-narrowing-takes-host-and-port.kav](network-narrowing-takes-host-and-port.kav) | `uses Net(…)` takes only `host:` and `port:`. | compile error |
| 8.1 | [network-narrowing-needs-host-or-port.kav](network-narrowing-needs-host-or-port.kav) | `uses Net(…)` names a host, a port or both: `Net()` is not allowed. | compile error |
| 8.1 | [methods-need-their-capabilities.kav](methods-need-their-capabilities.kav) | Calling a method needs the capabilities the method uses, as calling a function does. | compile error |
| 8.2 | [capability-errors-have-denied.kav](capability-errors-have-denied.kav) | Every capability method declares an error type with `Denied(reason: String)`. | compile error |
| 8.2 | [capability-calls-outside-agents-are-denied.kav](capability-calls-outside-agents-are-denied.kav) | Outside a running agent, a declared capability call fails with `Denied`. | runs |
| 8.3 | [agent-handlers-need-can.kav](agent-handlers-need-can.kav) | A handler may only use what its agent lists in `can`, also through functions it calls. | compile error |
| 8.8 | [agent-start-takes-each-implementation.kav](agent-start-takes-each-implementation.kav) | `start` takes one implementation for every declared capability the agent can use. | compile error |
| 8.8 | [agent-handlers-use-its-implementations.kav](agent-handlers-use-its-implementations.kav) | A handler's capability calls go to the implementations the agent was started with. | runs |
| 8.8, 5.6 | [a-handler-that-panics-fails-its-send.kav](a-handler-that-panics-fails-its-send.kav) | A handler that panics is stopped: the send fails with `panicked: … at …`, and the agent goes on serving. | runs |
| 8.8, 5.6 | [a-caught-panic-leaves-the-senders-values.kav](a-caught-panic-leaves-the-senders-values.kav) | After a send fails with a handler's panic, the sender goes on with all its own values as they were (on Windows, Cranelift's unwind tables once gave them back from the wrong slots). | runs |
| 8.3 | [limits-refuse-calls.kav](limits-refuse-calls.kav) | A call that breaks a `limit` rule is not executed; it fails with `Denied`, naming the rule. | runs |
| 8.3 | [limit-windows-count-calls-that-ran.kav](limit-windows-count-calls-that-ran.kav) | `sum(…)` and `count` count the calls that ran in the window, this one included. | runs |
| 8.3, 5.6 | [a-limit-total-that-overflows-panics.kav](a-limit-total-that-overflows-panics.kav) | A `sum` whose total doesn't fit the amount's type panics, naming the rule, and the call isn't made. | runs |
| 8.3 | [held-counts-calls-under-way.kav](held-counts-calls-under-way.kav) | `held <= n` counts the calls under way at once, this one included: a call past it is refused while the others run, and one made after they returned runs. | runs |
| 8.3 | [held-takes-no-window.kav](held-takes-no-window.kav) | `held` counts calls under way now, so a rule with `held` takes no window. | compile error |
| 8.3 | [approvals-need-a-person.kav](approvals-need-a-person.kav) | When an `approve` condition holds, a person must approve; with no one to ask the call is refused. | runs |
| 8.3 | [a-method-may-have-two-approvals.kav](a-method-may-have-two-approvals.kav) | A method may have more than one `approve` line; each whose condition holds needs its role, so with no one to ask, the first that holds refuses the call. | runs |
| 8.3 | [limit-rules-are-typed-like-code.kav](limit-rules-are-typed-like-code.kav) | `limit` rules and `approve` conditions are checked like code, with the limited method's parameter types. | runs |
| 8.7 | [secrets-stay-out-of-text.kav](secrets-stay-out-of-text.kav) | A secret can't be interpolated into text anywhere. | compile error |
| 8.7 | [secrets-go-only-to-secret-parameters.kav](secrets-go-only-to-secret-parameters.kav) | A secret can only be passed to a parameter or field marked `secret`. | compile error |
| 8.7 | [secret-parameters-and-copies-are-secret.kav](secret-parameters-and-copies-are-secret.kav) | A `secret` parameter is a secret, and so is a variable set from one. | compile error |
| 8.7 | [secrets-pass-to-secret-parameters.kav](secrets-pass-to-secret-parameters.kav) | A secret may go to a `secret` parameter; `reveal(…)` lets one through. | runs |
| 8.7 | [returning-a-secret-says-so.kav](returning-a-secret-says-so.kav) | A function that returns a secret says `-> secret T`; returning one without it is refused. | compile error |
| 8.7 | [secret-results-stay-secret.kav](secret-results-stay-secret.kav) | The result of a `-> secret T` function is a secret where it is called. | compile error |
| 8.7 | [secret-results-pass-where-secrets-may-go.kav](secret-results-pass-where-secrets-may-go.kav) | A secret result goes on to `secret` parameters, other `-> secret` functions and `reveal`. | runs |
| 8.7, 3.3 | [lambdas-return-no-secrets.kav](lambdas-return-no-secrets.kav) | A lambda can't return a secret. | compile error |
| 8.7, 14.10 | [tls-keys-take-secrets.kav](tls-keys-take-secrets.kav) | The private `key` of `net.listen_tls` and `net.connect_tls` takes a secret. | runs |
| 8.7, 2.11 | [secret-method-results-are-secret.kav](secret-method-results-are-secret.kav) | A method's result is secret when its receiver is. | compile error |
| 8.7 | [built-in-methods-take-no-secret.kav](built-in-methods-take-no-secret.kav) | A built-in method's parameters aren't `secret`, so `name.contains(card)` is refused. | compile error |
| 8.7 | [values-holding-a-secret-are-secret.kav](values-holding-a-secret-are-secret.kav) | A list, tuple, dict or record holding a secret is secret. | compile error |
| 8.7 | [branches-giving-a-secret-are-secret.kav](branches-giving-a-secret-are-secret.kav) | An `if` or `match` whose branch gives a secret is secret. | compile error |
| 8.7 | [assigning-a-secret-makes-a-variable-secret.kav](assigning-a-secret-makes-a-variable-secret.kav) | A variable given a secret later, with `=`, is secret. | compile error |
| 8.7 | [adding-a-secret-makes-a-variable-secret.kav](adding-a-secret-makes-a-variable-secret.kav) | A variable given a secret with `+=` is secret. | compile error |
| 8.7 | [variables-are-secret-above-the-assignment.kav](variables-are-secret-above-the-assignment.kav) | A variable given a secret anywhere in its function is secret everywhere in it. | compile error |
| 8.7 | [storing-a-secret-in-a-list-makes-it-secret.kav](storing-a-secret-in-a-list-makes-it-secret.kav) | A list a secret is stored in, with `xs[i] = …`, is secret. | compile error |
| 8.7 | [loops-over-a-secret-take-secrets.kav](loops-over-a-secret-take-secrets.kav) | The names a `for` takes from a secret are secret. | compile error |
| 8.7 | [names-taken-from-a-secret-are-secret.kav](names-taken-from-a-secret-are-secret.kav) | The names an `if let` or `match` takes from a secret are secret. | compile error |
| 8.7 | [fields-take-a-secret-only-when-secret.kav](fields-take-a-secret-only-when-secret.kav) | A field that isn't `secret` can't be given a secret, later as when the record is made. | compile error |
| 8.7, 2.4 | [with-puts-a-secret-in-a-secret-field.kav](with-puts-a-secret-in-a-secret-field.kav) | `with` puts a secret in a `secret` field as the record's literal does: the copy isn't secret. | runs |
| 8.7, 2.4 | [with-puts-no-secret-in-a-plain-field.kav](with-puts-no-secret-in-a-plain-field.kav) | `with` can't put a secret in a field that isn't `secret`, as the record's literal can't. | compile error |
| 8.7 | [secret-values-go-where-secrets-may.kav](secret-values-go-where-secrets-may.kav) | Values made from a secret still go to `secret` parameters, `reveal(…)`, and lambdas or dot lambdas given to a method of a secret. | runs |
| 8.7, 3.3 | [dot-lambdas-over-a-secret-take-secrets.kav](dot-lambdas-over-a-secret-take-secrets.kav) | The value a dot lambda given to a method of a secret takes is a secret. | compile error |
| 8.7, 3.3 | [dot-lambdas-return-no-secrets.kav](dot-lambdas-return-no-secrets.kav) | A dot lambda can't return a secret, as a lambda can't: `customers.map(.card)` is refused. | compile error |
| 2.11, 2.6, 2.12 | [union-fields-can-be-secret.kav](union-fields-can-be-secret.kav) | A union variant's field marked `secret` prints as `<secret>`, and JSON writes it `"<secret>"`. | runs |
| 2.11, 8.7 | [union-secret-fields-stay-secret.kav](union-secret-fields-stay-secret.kav) | A name a `match` takes from a union variant's `secret` field is a secret. | compile error |
| 8.4 | [ask-answers-with-a-dict-or-a-tuple.kav](ask-answers-with-a-dict-or-a-tuple.kav) | `ask<T>` answers with a dict or a tuple, alone or inside a record: they travel in a wire shape of their own. The shape and the answers turned back are in `tools/cli/tests/ai_shapes.rs`, which needs a fake model. | runs |
| 8.4 | [ask-fails-with-ai-error.kav](ask-fails-with-ai-error.kav) | `ask` fails with an `AiError`, so a function failing with `AiError` passes it on with `try`, and a `match` names its variants. | runs |
| 8.3, 8.4 | [agents-choose-their-model.kav](agents-choose-their-model.kav) | An agent's `model` and a call's `model:` are `Model` values known when the program is built: written there, or from a function with no parameters. | runs |
| 8.4 | [a-model-must-be-known-when-built.kav](a-model-must-be-known-when-built.kav) | A `Model` made from a value known only at run time is a compile error. | compile error |
| 8.3 | [tokens-are-for-limit-ai.kav](tokens-are-for-limit-ai.kav) | `tokens` in a limit rule counts what AI calls took: only for `limit Ai`, a compile error on another capability. | compile error |
| 8.4 | [model-has-no-temperature.kav](model-has-no-temperature.kav) | `Model` has no `temperature`: setting it is a compile error that says to use `effort`. | compile error |
| 8.4 | [a-model-that-always-thinks-refuses-thinking-off.kav](a-model-that-always-thinks-refuses-thinking-off.kav) | `thinking: false` on a model that always thinks first is a compile error. | compile error |
| 8.4 | [thinking-off-goes-up-to-high-effort.kav](thinking-off-goes-up-to-high-effort.kav) | `thinking: false` with `effort: XHigh` or `Max` is a compile error. | compile error |
| 8.4 | [ai-errors-tell-troubles-apart.kav](ai-errors-tell-troubles-apart.kav) | `AiError` has a variant for each kind of trouble, the same for every provider, so a program tells them apart with `match`. | runs |
| 8.4 | [providers-are-known-when-built.kav](providers-are-known-when-built.kav) | A `Model`'s `provider` is worked out when the program is built; one made from a value known only at run time is a compile error. | compile error |
| 8.4 | [a-providers-check-refuses-a-model.kav](a-providers-check-refuses-a-model.kav) | A provider's `check` runs when the program is built: each text it gives is a compile error where the model is given. | compile error |
| 8.4 | [anthropic-writes-the-messages-request.kav](anthropic-writes-the-messages-request.kav) | `Anthropic()`, the provider of a `Model` that names none, writes a request for Anthropic's Messages API from the `Model`'s settings. | runs |
| 8.4 | [anthropic-reads-each-kind-of-trouble.kav](anthropic-reads-each-kind-of-trouble.kav) | `Anthropic()` reads each reply into what it means: an answer with its usage, a refusal, an answer cut off, or the kind of trouble, with the wait `retry-after` asks for. | runs |
| 8.4 | [a-provider-wraps-another.kav](a-provider-wraps-another.kav) | A program changes one part of a provider by wrapping it in a type of its own that passes the other methods on. | runs |
| 8.3, 8.4 | [a-model-list-is-tried-in-turn.kav](a-model-list-is-tried-in-turn.kav) | An agent's `model` and a call's `model:` can be a list of models, tried in turn; a model may be in it more than once. How the list is tried is in `tools/cli/tests/ai_providers.rs`, which needs a fake model. | runs |
| 8.4 | [a-model-list-needs-a-model.kav](a-model-list-needs-a-model.kav) | An empty list of models is a compile error. | compile error |
| 8.4 | [a-model-list-holds-only-models.kav](a-model-list-holds-only-models.kav) | Each item of a list of models is a `Model`. | compile error |
| 8.4 | [anthropic-prices-are-dated.kav](anthropic-prices-are-dated.kav) | `Anthropic()`'s prices are a dated table in US dollars, from Kavach; a model it doesn't list has no price. | runs |
| 8.4 | [a-cost-prints-its-note.kav](a-cost-prints-its-note.kav) | Printing a cost prints its dollars and the note that says how far to trust it. Costs of real asks, the program's own prices, totals and `cost` limits are in `tools/cli/tests/ai_costs.rs`, which needs a fake model. | runs |
| 8.4 | [ai-spent-starts-at-nothing.kav](ai-spent-starts-at-nothing.kav) | `ai.spent()` gives the run's totals, and `ai.spent(by: name)` an agent's; before any ask, nothing and no cost. | runs |
| 8.4 | [anthropic-writes-the-count-request.kav](anthropic-writes-the-count-request.kav) | `Anthropic()` counts tokens with Anthropic's token counting endpoint: the Messages request without `max_tokens`, `stop_sequences` and `extra`. | runs |
| 8.4 | [anthropic-reads-a-count.kav](anthropic-reads-a-count.kav) | `Anthropic()` reads a count from the counting call's reply; a reply without one has none, and `read` says what went wrong. | runs |
| 8.4 | [anthropic-estimates-a-count.kav](anthropic-estimates-a-count.kav) | `Anthropic()`'s estimate is one token for every 4 characters of the prompt and instructions, rounded up, and says how it was made. | runs |
| 8.4 | [a-count-prints-how-far-to-trust-it.kav](a-count-prints-how-far-to-trust-it.kav) | Printing a count prints its tokens and how far to trust it; an estimate starts with "about". Counting against a model, failures and the audit log are in `tools/cli/tests/ai_count.rs`, which needs a fake model. | runs |
| 8.4 | [aws-signature-scopes-are-plain-names.kav](aws-signature-scopes-are-plain-names.kav) | The `service` and `region` of `Auth.AwsSignature` are letters, digits and `-`; anything else fails the call with `Failed(status: 0, …)` before any variable is read. Signed requests, credentials and `NoKey` are in `tools/cli/tests/ai_signing.rs`, which needs a fake server and fake credentials. | runs |
| 8.4 | [google-token-scopes-are-one-line.kav](google-token-scopes-are-one-line.kav) | The `scope` of `Auth.GoogleToken` is text that is not empty and has no control characters; anything else fails the call with `Failed(status: 0, …)` before any variable is read. Tokens, key files, caching and `NoKey` are in `tools/cli/tests/ai_google.rs` and `runtime/net/src/ai/tests/google.rs`, which need a fake token server and a fake key. | runs |
| 8.4 | [ai-count-needs-ai.kav](ai-count-needs-ai.kav) | `ai.count` needs the `Ai` capability. | compile error |
| 8.4 | [a-count-takes-a-prompt-and-a-model.kav](a-count-takes-a-prompt-and-a-model.kav) | `ai.count` takes one prompt and an optional `model:`; any other option is a compile error. | compile error |
| 8.3 | [cost-is-for-limit-ai.kav](cost-is-for-limit-ai.kav) | `cost` in a limit rule counts what AI calls cost: only for `limit Ai`. | compile error |
| 8.3 | [a-cost-limit-is-a-decimal.kav](a-cost-limit-is-a-decimal.kav) | `cost` is a `Decimal` of US dollars. | compile error |
| 8.3 | [a-rule-reads-tokens-or-cost.kav](a-rule-reads-tokens-or-cost.kav) | A rule reads `tokens` or `cost`, not both. | compile error |
| 8.5 | [agent-settings-change-with-with.kav](agent-settings-change-with-with.kav) | An agent's `settings` are an `AgentSettings`; a function shares them, and `with { … }` changes fields for one agent. | runs |
| 8.5 | [agent-settings-are-known-when-built.kav](agent-settings-are-known-when-built.kav) | An agent's `settings` are worked out when the program is built. | compile error |
| 8.3, 8.5 | [asks-under-way-is-known-when-built.kav](asks-under-way-is-known-when-built.kav) | `asks_under_way` is an `UnderWay` variant written in the settings; a value known only at run time is a compile error. Each way's behaviour is in `tools/cli/tests/token_budget.rs`, which needs a fake model. | compile error |
| 8.6 | [audit-log-that-cant-be-written-refuses.kav](audit-log-that-cant-be-written-refuses.kav) | An audit log that can't be written refuses the agent's calls: the call whose entry failed has run, and the next one is refused with `Denied`. | runs |
| 8.6 | [audit-signing-key-must-be-set.kav](audit-signing-key-must-be-set.kav) | An agent whose audit records are signed with a key in an environment variable that is not set doesn't start: the program stops with a panic, so no record goes unsigned. | panic |
| 3.4, 8.1 | [function-types-limit-what-functions-use.kav](function-types-limit-what-functions-use.kav) | With `uses` in a function type, a function value may use only what the type lists. | compile error |
| 3.4, 8.1 | [a-function-types-limit-holds-inside-a-list.kav](a-function-types-limit-holds-inside-a-list.kav) | A function type's `uses` limit holds inside other types: a list of functions whose type sets no limit doesn't fit a list of functions limited to `Random`. | compile error |
| 3.4, 8.1 | [a-function-in-a-list-keeps-the-items-limit.kav](a-function-in-a-list-keeps-the-items-limit.kav) | A function written in a list keeps to the `uses` limit of the list's item type, as it does when given alone. | compile error |
| 3.4, 8.1 | [a-function-in-a-dict-keeps-the-values-limit.kav](a-function-in-a-dict-keeps-the-values-limit.kav) | A function written as a dict's value keeps to the `uses` limit of the dict's value type. | compile error |
| 3.4, 2.9 | [a-type-argument-keeps-a-functions-limit.kav](a-type-argument-keeps-a-functions-limit.kav) | A function type's `uses` limit holds inside a type argument: a `Box<fn() -> Int>` doesn't fit a `Box<fn() -> Int uses Random>`. | compile error |
| 3.4, 8.1 | [a-function-parameters-limit-is-compared-the-other-way.kav](a-function-parameters-limit-is-compared-the-other-way.kav) | A function that takes a function fits a function type only if it accepts every function that type passes it. | compile error |
| 3.4, 8.1 | [branches-join-functions-to-the-wider-limit.kav](branches-join-functions-to-the-wider-limit.kav) | When the branches of an `if` give a function with a `uses` limit and one without, the `if` gives a function with no limit. | compile error |
| 3.4, 8.1 | [functions-inside-other-types-keep-their-limits.kav](functions-inside-other-types-keep-their-limits.kav) | Functions that keep to a `uses` limit fit it inside lists, dicts, tuples and type arguments, and a function with a narrower limit fits a wider one. | runs |
| 8.1 | [function-values-carry-their-makers-rights.kav](function-values-carry-their-makers-rights.kav) | The code that makes a function value pays for what it uses; a pure function can call what it is given. | runs |
| 8.1 | [functions-print-without-uses.kav](functions-print-without-uses.kav) | A function without `uses` may use the package's default capabilities, `Console` unless `kavach.toml` says otherwise. | runs |
| 8.1 | [no-default-capabilities/](no-default-capabilities/src/main.kav) | With `default = []` in `[capabilities]`, a function has no default capabilities, so a `pub` function that prints must write `uses Console`. | compile error |
| 8.1 | [defaults-are-part-of-signatures/](defaults-are-part-of-signatures/src/main.kav) | A default capability counts in what another package's function uses, so a package whose defaults lack it must write `uses` to call that function. | compile error |
| 8.1, 8.3 | [agents-get-no-default-capabilities.kav](agents-get-no-default-capabilities.kav) | An agent gets no default capabilities: its handlers may use only what its `can` lists. | compile error |
| 8.1, 2.8 | [no-defaults-reach-implementations/](no-defaults-reach-implementations/src/main.kav) | Without default capabilities, an implementation that prints needs an interface method that lists `Console`. | compile error |
| 8.1, 2.4 | [field-defaults-charge-their-construction.kav](field-defaults-charge-their-construction.kav) | A field's default value is worked out where a value is made without that field, so making it needs what the default uses. | compile error |
