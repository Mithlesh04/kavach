# 8.4 Typed AI calls: `ask<T>`

`ask<T>` sends a prompt to an AI model and returns a **checked value of type `T`**, not raw text.

```kavach
type RefundDecision {
    /// true if the refund should be issued
    approve: Bool
    /// one sentence, shown to the finance team
    reason: String
}

const decision = try ask<RefundDecision>(`Should we refund order {order.id}?`)
```

- Requires the `Ai` capability.
- Kavach builds an output schema from `T`. Doc comments (`///`) on types and fields become their descriptions for the model. A field with another name in JSON (2.12, *JSON names*) has that name in the schema and in the answer; one with several has the first in the schema, and any in the answer.
- The first try writes `T` into the prompt in a short form (its fields, types, choices and doc comments), which costs a third of the tokens of the provider's structured-output mode ([decision 0057](../../decisions/0057-ask-puts-the-type-in-the-prompt.md)). The response is validated against `T`, with every limit its types carry: a `UInt<bits: 12>` past 4095, or a `Decimal<digits: 10, places: 2>` with 3 places, doesn't fit (2.1). An answer that doesn't fit is asked again in structured-output mode, which holds the model to the schema (default: 2 retries), then fails with `AiError.InvalidOutput`.
- In the answer, a field set to `null` counts as missing, so it takes its default, or `none` (2.12): a field `tone: String = "plain"` that comes as `"tone": null` is `"plain"`. In structured-output mode some providers write `null` for every field the model leaves out. Only `ask` reads `null` this way. `json.decode` still refuses `null` in a field that isn't optional, even one with a default.
- Structured outputs take closed objects only, so a dict and a tuple travel in a shape of their own, the same for every provider (the wire shape, a maintainer, 2026-12-06). A dict `{K: V}` is a list of `{"key": K, "value": V}` records, and a tuple `(A, B)` a record whose fields are named by position, `{"0": A, "1": B}`. The answer is turned back before it is checked, so the program sees only the dict or the tuple. A dict's key may be of any type with a schema, and goes back as JSON writes keys (2.12). An answer that gives one key twice doesn't fit `T`: it is asked again, then fails with `InvalidOutput`. Sets, functions and `BigInt` have no schema (2.12), and models write `Bytes`' base64 badly, so an `ask` for a type that is or holds one is a compile error at the call (`type-mismatch`, 13.6). A record or union that holds itself has no schema either (2.12), so an `ask` for one is a compile error too, also when `T` is a type parameter that gets such a type (for a maintainer's review).

```kavach
// The model answers [{"key": "pen", "value": 3}, {"key": "ink", "value": 1}].
const stock = try ask<{String: Int}>("How many of each item are left?")
print(stock["pen"] ?? 0)   // 3
```
- The model is chosen in the code, with a `Model` value from `std.ai` ([decision 0056](../../decisions/0056-the-model-is-chosen-in-code.md), its settings [decision 0059](../../decisions/0059-model-settings-follow-the-providers.md)):

```kavach
type Model {
    name: String               // the provider's name for the model
    effort?: Effort            // none: the model's own; Low, Medium, High, XHigh or Max
    max_tokens?: Int           // none: 4,096; at most 128,000
    thinking?: Bool            // none: the model's own; false: answer without thinking first
    instructions?: String      // none: none; standing instructions sent with every ask
    stop?: [String]            // none: none; text that ends the answer where the model writes it
    timeout?: Duration         // none: 120 seconds for each try
    retries?: Int              // none: 4; tries again after a busy or dropped call, 0 to 10
    api_url?: String           // none: `KAVACH_AI_URL`, or the provider's address
    api_key_env?: String       // none: the provider's, "ANTHROPIC_API_KEY" for Anthropic
    extra?: String             // none: none; more request fields, as a JSON object
    provider?: Provider        // none: Anthropic(); whose API the model is reached through
}

type Effort = Low | Medium | High | XHigh | Max
```

```kavach
fn careful() -> Model {
    Model(
        name: "claude-opus-5-5",
        effort: Effort.High,
        instructions: "You review refunds for a shop. Be brief.",
        timeout: 60.seconds,
    )
}
```

  - `effort` is how hard the model works on an answer, and how many tokens it spends: the provider's main control of quality against cost. Without it, the model's own default.
  - A `max_tokens`, `retries` or `extra` the compiler refuses is reported at the value, where the `Model` is written, once, however many asks use it: in `const fast = Model(name: "claude-haiku-5-5", retries: 20)`, at `20`.
  - `temperature` is gone: current models take only their own, and newer API versions refuse it on every model. A `Model` that sets it is a compile error that says to use `effort`.
  - `api_url` and `api_key_env` send one model's calls elsewhere, to another account, a proxy or a gateway that speaks the provider's API.
  - `provider` says whose API the model is reached through: `Anthropic()` from `std.ai` unless the `Model` names another (*Providers*, below).
  - `extra` is added to each request as it is, for a provider setting Kavach doesn't name yet: `` extra: `\{"metadata": \{"user_id": "shop-7"}}` ``, on one line or over several (`\{` is a brace in a template, 1.7). The compiler checks that it is a JSON object.

  An agent's `model` (8.3) sets it for its handlers, and a call's `model:` sets it for that call: `ask<T>(prompt, model: quick())`. The call's wins over the agent's. Either can be a list of models, tried in turn (*Fallbacks*, below). The compiler works the value out when it builds the program, so it is a `Model(…)` written with plain values, a `const` set to one, or a call of a function with no parameters that gives one; anything else is a compile error that says so.

  Not every model takes every setting. The compiler refuses what a model it knows can't do: `thinking: false` on `claude-opus-5-5`, which always thinks first, and `thinking: false` with `effort: Effort.XHigh` or `Effort.Max`. A setting a model refuses at run time fails the call with `AiError.BadRequest` and the provider's message.

  `thinking: false` asks the model to answer without thinking first, which most current models do by default. It saves most of the output tokens of a short answer, but can cost some right answers: in the agent benchmark it took 55–85% fewer output tokens, and got one answer fewer right in two of four cases, every run (`benchmarks/agents/`). So the model's own default stays, and turning it off is the program's choice.

- Without a `model`, `ask` uses Anthropic's smallest current model, `claude-haiku-5-5`, with answers of at most 4,096 tokens, reasoning included. An answer cut off at the limit fails with `CutOff`, without asking again.
- A call the provider turns away as rate limited or overloaded, one the network drops, or one that takes longer than its `timeout`, is sent again after a wait that doubles each time (1, 2, 4 and 8 seconds, then 8 again), `retries` times (4 unless the `Model` says), as the providers' own libraries do; only after that does `ask` fail, with `RateLimited`, `Overloaded`, `Network` or `TimedOut`. Each wait is a random time between half and all of that, so calls turned away together don't all come back together. When the provider says how long to wait (Anthropic's `retry-after` header), the wait is at least that long, but never longer than the `Model`'s `timeout`.
- What is sent again depends on the kind of trouble, which the provider reads from its answer, not on the status alone: `QuotaUsedUp`, `BadKey`, `NotFound`, `BadRequest`, `TooLong`, `Refused` and `CutOff` are never sent again, as waiting can't change them.
- Many `ask`s at once (tasks, 9.1) can meet a provider's limit on calls at the same time. The `ask`s that go to one provider with one key share a gate: after a call is turned away as rate limited, no more calls are sent at once than the others under way then, which the provider took, and each call that succeeds lets a little more through, up to 256 at once. An `ask` waiting at the gate is not a retry. So 300 `ask`s started together all get their answer, as fast as the provider allows. Each provider and key has a gate of its own, so one provider's limit never slows the calls to another, nor to the same provider with another key.
- The key comes from the environment variable a `Model`'s `api_key_env` names, or else the provider's own (`ANTHROPIC_API_KEY` for Anthropic), looked up as the program sees variables: `--env`, the shell's environment, `[env.vars]` and the project's `.env` file (10.13). So a key kept in `.env`, out of the code and the repository, is found. A provider that needs no key, such as a server on the same machine, reads no variable.
- The variable `KAVACH_AI_URL` sends every call whose `Model` has no `api_url` to another address instead, such as a test server or a company proxy. The call keeps the path the provider wrote (`/v1/messages`), after `KAVACH_AI_URL`'s own path, and goes to `KAVACH_AI_URL`'s scheme, host and port.
- Under `kavach test`, in a test that calls the real model with `with Ai = real` (11.8; run only with `--real-ai`), `KAVACH_AI_URL` moves the calls of a `Model` with an `api_url` too, so a test can send them to a fake server on a port picked when it runs. `kavach run` keeps them at their `api_url`: a proxy set for the whole program doesn't move a model the code sent somewhere on purpose.
- `ask` fails with an `AiError`, from `std.ai` (like every standard type, its name needs no `use`). Each kind of trouble has a variant of its own, which means the same for every provider ([decision 0140](../../decisions/0140-ai-providers.md)):

```kavach
type AiError = NoKey(variable: String) |  // the key's variable is not set
    RateLimited(message: String) |        // still too many calls after the retries
    QuotaUsedUp(message: String) |        // the account's money or quota ran out
    Overloaded(message: String) |         // the provider is busy, after the retries
    BadKey(message: String) |             // the key is wrong, ran out, or may not do this
    NotFound(model: String) |             // no such model here
    BadRequest(message: String) |         // a setting or a schema the provider refused
    TooLong(message: String) |            // the prompt is past the model's context window
    Refused(reason: String?) |            // the model or a filter refused to answer
    CutOff(max_tokens: Int) |             // the answer stopped at `max_tokens`
    TimedOut(after: Duration) |           // no answer within `timeout`, after the retries
    Network(message: String) |            // no connection, or it dropped, after the retries
    InvalidOutput(answer: String) |       // still not a valid T after the retries
    Denied(reason: String) |              // a limit on `Ai` refused the call
    Failed(status: Int, message: String)  // anything else
```

  How Anthropic's answers map to these:

  | Anthropic's answer | `AiError` | Sent again? |
  |---|---|---|
  | status 429 | `RateLimited` | yes |
  | status 529, 500, or any other 5xx but 504 | `Overloaded` | yes |
  | status 504, or no answer within `timeout` | `TimedOut` | yes |
  | no connection, or it dropped | `Network` | yes |
  | status 402, or an error of type `billing_error` | `QuotaUsedUp` | no |
  | status 401 or 403 | `BadKey` | no |
  | status 404 | `NotFound` | no |
  | status 400 whose message says `prompt is too long` or `context limit` | `TooLong` | no |
  | any other 400, or 413 | `BadRequest` | no |
  | `stop_reason: "refusal"` | `Refused` (with no reason: Anthropic gives none) | no |
  | `stop_reason: "max_tokens"` | `CutOff` | no |
  | any other status | `Failed` | no |

  `TooLong` is a prompt, with the room asked for the answer, past what the model can read at once. The providers say it with a 400 and their own words, which a provider reads as `TooLong`: OpenAI's (and Azure's) `code: "context_length_exceeded"`, Gemini's `INVALID_ARGUMENT` whose message says `input token count` and `exceeds the maximum`, and Bedrock's `ValidationException` whose message says `too long`. None gives the model's limit as a field, only in its message, so `TooLong` has the message alone. A program that wants to know before sending counts the prompt (*Counting tokens before sending*, below).

```kavach
const decision = ask<RefundDecision>(prompt) catch e => match e {
    AiError.InvalidOutput(_) => RefundDecision(approve: false, reason: "The model gave no clear answer."),
    _ => fail e,
}
```

- A reply is read to at most 32 MB, so a hostile or broken endpoint can't fill the memory. A larger one fails the try with `Failed(status: 0, …)`, whose message names the limit, and is not sent again: `Failed(status: 0, message: "the reply is larger than 32 MB, the most a reply may be (spec 8.4)")`. The same holds for a Google token fetch (below) (for a maintainer's review).

## Providers

A provider is how `ask` speaks to one AI service's API. It is a Kavach interface from `std.ai`, which `std.ai`'s `Anthropic` implements, and so can a program or a package ([decision 0140](../../decisions/0140-ai-providers.md)). So a new provider, or a change in a provider's API, needs new Kavach code, not a new Kavach release.

```kavach
/// How `ask` talks to one AI provider: it only translates.
pub interface Provider {
    /// The settings of `model` this provider can't take, each with why.
    fn check(self, model: Model) -> [String]
    /// The variable holding the key when the `Model` names none.
    fn key_variable(self) -> String
    /// Where the key goes in a request; the runtime puts it there.
    fn auth(self, model: Model) -> Auth
    /// The request for one `ask`.
    fn request(self, call: AskCall) -> HttpCall
    /// What came back: an answer, or why there is none.
    fn read(self, call: AskCall, reply: HttpReply) -> Reply
    /// The price of a model's tokens; none: not known (*Prices*, below).
    fn price(self, model: String) -> Price?
    /// The request that counts a call's input tokens; none: the provider
    /// has no counting call (*Counting tokens before sending*, below).
    fn count_request(self, call: AskCall) -> HttpCall?
    /// The count in that request's reply; none: the reply has none.
    fn read_count(self, call: AskCall, reply: HttpReply) -> Int?
    /// A count made without the network; none: no way to make one.
    fn estimate(self, call: AskCall) -> Estimate?
}

/// One `ask`, as the provider sees it.
pub type AskCall {
    model: Model
    prompt: String
    schema: Json        // the JSON Schema built from `T`
    strict: Bool        // true: hold the answer to `schema` with the provider's own mode;
                        // false: the type is already written into `prompt` (decision 0057)
}

pub type HttpCall {
    url: String
    headers: {String: String}
    body: String
}
pub type HttpReply {
    status: Int
    headers: {String: String}
    body: String
}

/// Where the key goes. The runtime reads it and puts it there.
pub type Auth = NoKey |                              // a server that takes none
    Bearer |                                         // `authorization: Bearer <key>`
    InHeader(name: String) |                         // `x-api-key`, `api-key`, `x-goog-api-key`
    AwsSignature(service: String, region: String) |  // signed by the runtime (below)
    GoogleToken(scope: String)                       // a token the runtime gets (below)

pub type Reply = Answer(text: String, usage: Usage) |
    Refused(reason: String?, usage: Usage) |  // the model or a filter said no
    CutOff(usage: Usage) |                    // stopped at `max_tokens`
    Problem(kind: Trouble, message: String, wait: Duration?)

/// What went wrong, as the provider means it, not as its status says.
pub type Trouble = RateLimited | QuotaUsedUp | Overloaded | BadKey |
    NotFound | BadRequest | TooLong | TimedOut | Other(status: Int)

/// Tokens as the provider counts them; none: it didn't say.
pub type Usage {
    input?: Int          // every input token, cached ones included
    output?: Int         // every output token, thinking included
    cached_input?: Int
    thinking?: Int
}
```

- **A provider only translates.** Its methods are plain functions: they use no capabilities, so provider code can't send anything itself. The runtime does everything else, for every provider alike: it reads the key and puts it where `auth` says, so provider code never holds it; and it sends the request, waits, retries, keeps the gates, applies `limit Ai`, and writes the journal (8.5) and the audit log (8.6). A dry run, a generated test or a `test` block without `with Ai = real` (8.5, 11.5, 11.8) calls no provider method.
- **`request`** is called once for the first try of an `ask`, with `strict: false`, and once more for each try after an answer that isn't a valid `T`, with `strict: true`. A request turned away as busy is sent again as it was.
- **`read`** is called for every reply, whatever its status. Header names in `reply.headers` are in lowercase. The provider decides what the reply means: an `Answer`'s `text` is checked against `T` (it may have text or a code fence around its JSON), and a `Problem`'s `kind` decides whether the call is sent again (above). `wait` is the provider's own hint, read from wherever it gives one; the runtime waits at least that long, but never longer than the `Model`'s `timeout`. A connection that fails or a `timeout` that passes never reaches `read`: the runtime makes those `Network` and `TimedOut` itself.
- **`Usage`** means the same for every provider: the adapter adds what its provider leaves out (cached tokens, thinking) back in. A count the reply doesn't have is `none`, never a made-up number; `limit Ai` and the audit log count it as 0.
- **`check`** runs when the program is built, on each `Model` the program writes, with its provider. Each text it gives is a compile error at that `Model`. `Anthropic`'s refuses `thinking: false` on `claude-opus-5-5`, and `thinking: false` with `effort: Effort.XHigh` or `Effort.Max` (above). A `check` that panics is a compile error that says so.
- **A `Model`'s provider is worked out when the program is built,** as the rest of the `Model` is: a type's constructor written with plain values (`Anthropic()`, `ShopAi(base: Anthropic(), team: "eu")`), a `const` set to one, or a call of a function with no parameters that gives one. Anything else is a compile error that says so.
- **`Anthropic()`** speaks Anthropic's Messages API: `POST <api_url>/v1/messages` (`https://api.anthropic.com` unless the `Model` says), `anthropic-version: 2023-06-01`, the key in `x-api-key`, and the settings of `Model` as above. With `strict: true` the schema goes in `output_config.format`.
- **Changing one part.** An interface's methods have no default bodies (2.8), so a program changes one part of a provider by wrapping it and passing the other methods on:

```kavach
/// Anthropic, through the shop's gateway, which wants its own header.
type Gateway: Provider {
    base: Anthropic

    fn request(self, call: AskCall) -> HttpCall {
        const r = self.base.request(call)
        let headers = r.headers
        headers["x-shop-team"] = "refunds"
        HttpCall(url: r.url, headers: headers, body: r.body)
    }
    fn check(self, model: Model) -> [String] { self.base.check(model) }
    fn key_variable(self) -> String { "SHOP_GATEWAY_KEY" }
    fn auth(self, model: Model) -> Auth { self.base.auth(model) }
    fn read(self, call: AskCall, reply: HttpReply) -> Reply { self.base.read(call, reply) }
    fn price(self, model: String) -> Price? { self.base.price(model) }
    fn count_request(self, call: AskCall) -> HttpCall? { self.base.count_request(call) }
    fn read_count(self, call: AskCall, reply: HttpReply) -> Int? { self.base.read_count(call, reply) }
    fn estimate(self, call: AskCall) -> Estimate? { self.base.estimate(call) }
}

fn gateway() -> Model {
    Model(name: "claude-haiku-5-5", provider: Gateway(base: Anthropic()),
          api_url: "https://ai.shop.example")
}
```

- The key goes to the address in the provider's request. So a package's provider decides where a program's key is sent, as a package's code does with any secret it is given: use providers from packages you trust.

### Signing AWS requests: `Auth.AwsSignature`

A provider for an AWS service, such as Bedrock, gives `Auth.AwsSignature(service:, region:)`. The runtime signs each of its requests with AWS Signature Version 4 (SigV4), as AWS's own libraries do, so provider code never holds the secret.

```kavach
type Bedrock: Provider {
    fn auth(self, model: Model) -> Auth { Auth.AwsSignature(service: "bedrock", region: "us-east-1") }
    // … the other methods
}
```

- **The credentials** come from the first of these that has them, as AWS's own libraries find them:
  1. AWS's standard variables: `AWS_ACCESS_KEY_ID`, `AWS_SECRET_ACCESS_KEY`, and `AWS_SESSION_TOKEN` for short-term credentials. When `AWS_ACCESS_KEY_ID` is set, the secret must be too: without it, the call fails with `NoKey(variable: "AWS_SECRET_ACCESS_KEY")`.
  2. A profile in AWS's shared files: the profile `AWS_PROFILE` names, else `default`. It is `[name]` in the credentials file (`AWS_SHARED_CREDENTIALS_FILE`, else `.aws/credentials` in the home folder), and `[profile name]` in the config file (`AWS_CONFIG_FILE`, else `.aws/config`), where the default profile is `[default]`. Its `aws_access_key_id`, `aws_secret_access_key` and `aws_session_token` are the credentials; a setting in both files is the credentials file's. The home folder is `HOME`, else `USERPROFILE`.
- Each variable is looked up as a key is (above): `--env`, the environment, `[env.vars]` and `.env`. A variable set to empty text counts as not set. The `Model`'s `api_key_env` and the provider's `key_variable` decide nothing here.
- **With neither,** the call fails with `AiError.NoKey(variable: "AWS_ACCESS_KEY_ID")`. A profile `AWS_PROFILE` names that neither file has, a profile with a key but no secret, one that gets its credentials another way (`role_arn`, `credential_process`, `sso_session`, `sso_start_url` or `web_identity_token_file`, not read yet), and a file that is there but can't be read fail it with `BadKey`, saying which, without the file's path: `the AWS profile "dev" that AWS_PROFILE names is in neither AWS file (spec 8.4)`. Nothing is sent.
- **The files** are read as AWS writes them: a `[section]` line starts a profile, `name = value` lines give its settings, and lines starting with `#` or `;` are comments. Names are not case sensitive. An indented line belongs to the setting above it (a nested setting, such as `s3`'s) and is skipped (a maintainer, 2026-12-07).
- **What is signed:** the method (`POST`), the path and query the request is sent to, the SHA-256 of the body, and the headers `host`, `x-amz-date`, `x-amz-security-token` (with a session token) and every header the provider wrote. The runtime adds `x-amz-date`, `x-amz-security-token` and `authorization: AWS4-HMAC-SHA256 Credential=<key id>/<date>/<region>/<service>/aws4_request, SignedHeaders=…, Signature=…`. A header the provider wrote with one of those names, or `host`, gives way to the runtime's.
- **The path is signed as it is sent,** with every byte but letters, digits, `-`, `.`, `_`, `~` and `/` percent-encoded once more, as AWS does for every service but S3. A query's names and values are sorted.
- **Each try is signed again,** just before it is sent, with the time then. So a call that waited at the gate, or is sent again after a busy reply, has a fresh signature.
- **`KAVACH_AI_URL`:** the request is signed for the address it is actually sent to, after `KAVACH_AI_URL` changes it. So a test server or a proxy that checks signatures finds one that matches.
- **The time** is the machine's clock, in UTC. AWS refuses a request signed more than 5 minutes from its own time; the provider reads that reply as it reads any other. The runtime doesn't correct the clock.
- **`service` and `region`** are made of letters, digits and `-`. Anything else, or an empty one, fails the call with `Failed(status: 0, …)` before any variable is read.
- The secret and the signature never appear in an error, the journal or the audit log. A counting call (`ai.count`, below) is signed in the same way.

### Google access tokens: `Auth.GoogleToken`

A provider for a Google Cloud service, such as Vertex AI, gives `Auth.GoogleToken(scope:)`. The runtime gets an OAuth access token for `scope`, from the credentials Google's own libraries would find ("Application Default Credentials"), and sends it as `authorization: Bearer <token>`. Provider code never holds the credentials or the token.

```kavach
type Vertex: Provider {
    fn auth(self, model: Model) -> Auth {
        Auth.GoogleToken(scope: "https://www.googleapis.com/auth/cloud-platform")
    }
    // … the other methods
}
```

- **Where the credentials are found,** in this order, for each call:
  1. The file the variable `GOOGLE_APPLICATION_CREDENTIALS` names. When the `Model` has an `api_key_env`, the file that variable names instead, and nothing else is looked at, so two accounts can be used at once.
  2. `gcloud`'s default file, which `gcloud auth application-default login` writes: `application_default_credentials.json` in the folder `CLOUDSDK_CONFIG` names, else in `%APPDATA%\gcloud` on Windows and `$HOME/.config/gcloud` elsewhere.
  3. The metadata server of a Google machine (Compute Engine, GKE, Cloud Run): `GCE_METADATA_HOST` (a host and port), else `169.254.169.254`. Whether it is there is asked once for each run: a `GET /` that must answer within 2 seconds with the header `metadata-flavor: Google`.
- Each variable is looked up as a key is (above); one set to empty text counts as not set. The provider's `key_variable` decides nothing here.
- **With none of them,** the call fails with `NoKey(variable: "GOOGLE_APPLICATION_CREDENTIALS")`, or the `api_key_env` variable's name. A file that isn't there, can't be read, or can't be used fails it with `BadKey`, saying which, without its path: `the Google credentials file that GOOGLE_APPLICATION_CREDENTIALS names is not there (spec 8.4)`, `gcloud's default credentials file has no refresh_token (spec 8.4)`. Nothing is sent.
- **The kinds of file,** by their `"type"`, and how each gets its token:

| `"type"` | Made by | The token |
|---|---|---|
| `service_account` | a service account's JSON key | a signed JWT, exchanged at `token_uri` (below) |
| `authorized_user` | `gcloud auth application-default login` | its `refresh_token`, `client_id` and `client_secret` posted with `grant_type=refresh_token` to `token_uri` |
| `external_account` | workload identity federation | a subject token, exchanged at `token_url` (Google's STS) |
| `impersonated_service_account` | `gcloud auth application-default login --impersonate-service-account` | its `source_credentials`' token, exchanged for the account's own |

- **A service account's token** is fetched as Google's "OAuth 2.0 for Server to Server Applications" says: a JWT with the header `{"alg":"RS256","typ":"JWT","kid":<private_key_id>}` and the claims `iss` (the `client_email`), `scope`, `aud` (the token server), `iat` (now) and `exp` (an hour on), signed RS256 with the RSA `private_key`, is posted as `grant_type=urn:ietf:params:oauth:grant-type:jwt-bearer&assertion=<jwt>` to the file's `token_uri`. The reply's `access_token` is the token.
- **A user's token** has the scopes the user agreed to at login, not `scope`: Google's refresh grant takes none.
- **Workload identity federation** reads the subject token from `credential_source`: a `file`, a `url` fetched with `GET` and the `headers` given, a program (`executable`), or AWS (`environment_id`), below. A file's or a `url`'s `format` is `{"type": "text"}` (the default) or `{"type": "json", "subject_token_field_name": …}`. The token is posted to `token_url` as Google's STS takes it: `grant_type=urn:ietf:params:oauth:grant-type:token-exchange`, `audience`, `scope`, `requested_token_type=urn:ietf:params:oauth:token-type:access_token`, `subject_token` and `subject_token_type`. A file's `client_id` and `client_secret` go in `authorization: Basic <base64 of id:secret>`; without them, a workforce pool's `workforce_pool_user_project` goes in `options={"userProject": …}`, as Google's libraries send them.
- **A program** (`"executable": {"command": …, "timeout_millis": …, "output_file": …}`) is run only when the variable `GOOGLE_EXTERNAL_ACCOUNT_ALLOW_EXECUTABLES` is `1`; else the call fails with `BadKey`, and nothing runs. The command is split at spaces and run without a shell, with `GOOGLE_EXTERNAL_ACCOUNT_AUDIENCE`, `GOOGLE_EXTERNAL_ACCOUNT_TOKEN_TYPE`, `GOOGLE_EXTERNAL_ACCOUNT_INTERACTIVE=0`, and with impersonation `GOOGLE_EXTERNAL_ACCOUNT_IMPERSONATED_EMAIL`, and with an `output_file` `GOOGLE_EXTERNAL_ACCOUNT_OUTPUT_FILE`, set. It must end within `timeout_millis` (30 seconds unless the file says; 5 to 120 seconds), with exit code 0, printing Google's reply: `{"version": 1, "success": true, "token_type": …, "id_token": …, "expiration_time": …}` (`saml_response` for a SAML token). A program past its time is stopped, and the try is `TimedOut`; any other exit, a reply with `success: false` (its `code` and `message` are in the error), or a token past its `expiration_time` is `BadKey`. Kavach doesn't read `output_file` itself: the program runs for each token fetched, and may keep its own (a maintainer, 2026-12-07).
- **AWS** (`"environment_id": "aws1"`): the region is `AWS_REGION`, else `AWS_DEFAULT_REGION`, else the zone at `region_url` without its last letter. The credentials are AWS's variables (*Signing AWS requests*, above), else the role named at `url`, whose credentials are at `url/<role>`. With an `imdsv2_session_token_url`, those addresses are asked with a session token got there with `PUT` and `x-aws-ec2-metadata-token-ttl-seconds: 300`. The subject token is a `POST` to `regional_cred_verification_url`, its `{region}` filled in, with the header `x-goog-cloud-target-resource: <audience>`, signed for the service `sts` and not sent: its `headers` (a list of `key` and `value`), `method` and `url` as JSON, percent-encoded. AWS's profiles are not read here, as Google's libraries don't read them (a maintainer, 2026-12-07).
- **Impersonation.** With a `service_account_impersonation_url` (an `external_account` may have one; an `impersonated_service_account` always does), the first token is got for `https://www.googleapis.com/auth/cloud-platform`, then posted as `authorization: Bearer` to that address with `{"scope": [<scope>], "lifetime": "3600s"}` and the file's `delegates`. The reply's `accessToken` is the token, and it lasts the hour asked for.
- **The metadata server's token** is `GET /computeMetadata/v1/instance/service-accounts/default/token?scopes=<scope>` with `metadata-flavor: Google`; scopes split by spaces are sent split by commas.
- **The token servers** (`token_uri`, `token_url`, the impersonation address; `https://oauth2.googleapis.com/token` and `https://sts.googleapis.com/v1/token` when a file has none) must be `https://` addresses, or `http://` on this machine only (`127.0.0.1`, `localhost`, `[::1]`), for a test server. A subject token's `url` may be `http://`, as Azure's metadata service is. `KAVACH_AI_URL` doesn't change any of them: a test gives a fake file whose addresses are its fake servers.
- **The token is kept** for the program's run, for each file (by its text) or metadata server, and scope, until 5 minutes before its `expires_in` ends; then the next call fetches a new one. A token the reply gives no `expires_in` for, or one that lasts 5 minutes or less, is used for one try only. Calls that need a token at the same time wait for one fetch.
- **A token the provider refuses** (its reply is 401) is no longer kept, so the next try or call fetches a new one. The reply is read by the provider as any other.
- **A fetch that fails** fails the try as the provider's trouble would: a token server's 400, 401 and 403 are `BadKey` (400 `invalid_scope` is `BadRequest`), 429 is `RateLimited`, 500, 502 and 503 `Overloaded`, 504 `TimedOut`, anything else `Failed`; a dropped connection is `Network`. They are sent again or moved on from as those troubles are (above). The message gives only the server's `error` and `error_description` (or, for impersonation, its `error.message`): `getting a Google access token failed: the token server said 400: invalid_grant: Invalid JWT Signature.`
- **The fetch comes first,** before the call passes its gate, on each try that has no token kept. A counting call (`ai.count`, below) gets its token in the same way.
- The keys, secrets, subject tokens, the JWT and the token never appear in an error, the journal or the audit log.
- **`scope`** is text with no line breaks or other control characters; several scopes are split by spaces, as Google takes them. An empty one fails the call with `Failed(status: 0, …)` before any variable is read.

## Fallbacks: a list of models

`model` takes a list of models too, tried in turn: `model [careful(), backup()]` in an agent, `ask<T>(prompt, model: [careful(), backup()])` in a call ([decision 0140](../../decisions/0140-ai-providers.md), choice 3). The first model is asked first. When it can't answer for a reason another model may not have, such as a rate limit or a bad key, the call goes to the next one. Several keys of one provider are the same model with another `api_key_env`:

```kavach
fn careful() -> Model {
    Model(name: "claude-opus-5-5", effort: Effort.High)
}

/// The same model, through the team's second account.
fn careful_second_key() -> Model {
    Model(name: "claude-opus-5-5", effort: Effort.High, api_key_env: "ANTHROPIC_API_KEY_2")
}

fn backup() -> Model {
    Model(name: "claude-haiku-5-5")
}

agent Reviewer {
    model [careful(), careful_second_key(), backup()]
    can Ai
    on check(text: String) -> Verdict ! Error { try ask<Verdict>(text) }
}
```

- **How it is written.** A list literal, `[…]`, where a model goes. Each item is a model written as above: a `Model(…)` with plain values, a `const` set to one, or a call of a function with no parameters that gives one. A model may be in the list more than once. An empty list is a compile error, `a list of models needs at least one model`. Each model's provider `check`s it (*Providers*, above).
- **When it moves on:** after `RateLimited`, `QuotaUsedUp`, `Overloaded`, `BadKey`, `NotFound`, `TooLong`, `TimedOut` or `Network`: after `TooLong` because the next model may read more at once (a maintainer, 2026-12-06). Never after `Refused`, so a fallback can't be used to get round a safety filter, nor after `Denied`, which is a limit: these fail the call as they do with one model. `BadRequest`, `CutOff`, `InvalidOutput`, `NoKey` and `Failed` don't move on either: they come from the request or the program's setup, which the next model shares (for a maintainer's review).

```kavach
const v = ask<Verdict>(text, model: [careful(), backup()]) catch e => match e {
    AiError.Refused(_) => Verdict(risky: true, reason: "refused"),   // backup() was never asked
    _ => fail e,
}
```

- **At once.** A model that is busy (`RateLimited`, `Overloaded`, `TimedOut`, `Network`) hands the call to the next model at once, so a second key never waits while it is free. The waits above start only when every model left is busy: the call waits until the first of their waits is over, then tries the models in turn again, each one whose wait is over. Each model waits and is sent again as its own `Model` says (`retries`, `timeout`, its provider's hint). A model is left out for the rest of the call once its `retries` are used up, or after `QuotaUsedUp`, `BadKey`, `NotFound` or `TooLong`, which waiting can't fix.
- **When every model fails,** the call fails with the error of its last try, which is the last model's when the models are tried once each (for a maintainer's review: decision 0140 says "the last model's").
- An answer that isn't a valid `T` is asked for again (above) from the start of the list: the first model left whose wait is over (for a maintainer's review).
- **Limits and gates.** However many models it tries, the call is one `ask`: `count` in `limit Ai` (8.3) counts it once, and `tokens` counts the tokens of every try. `UnderWay.Largest` counts it with the largest `max_tokens` in the list (for a maintainer's review). Each try passes the gate of its own provider and key (above), so a model that is busy never slows the next one.
- **The audit log** (8.6) has a line for each model the call moved on from, then one for the model that answered, or that was tried last.
- A dry run, a generated test or a `test` block without `with Ai = real` (8.5, 11.5, 11.8) asks no model; its audit line names the first model in the list.

- Every try's tokens and cost count, whichever model gave them (*Usage and cost*, below).

## Prices

Each provider gives the price of a model's tokens with its `price` method ([decision 0140](../../decisions/0140-ai-providers.md), choice 4). Prices are in US dollars, the currency of the providers' price pages, and each says when it was known and where from:

```kavach
/// The price of a model's tokens, in US dollars.
pub type Price {
    input: Decimal              // per `per` input tokens
    output: Decimal             // per `per` output tokens, thinking included
    cached_input?: Decimal      // per `per` input tokens read from the provider's cache; none: as `input`
    per: Int                    // usually 1,000,000
    as_of: Date                 // the day the price was read
    from: PriceSource
}

pub type PriceSource = Kavach | Program | Package(name: String)
```

- **`Anthropic()`'s prices** are a table in `std.ai`, dated, with its source: Anthropic's pricing page (`https://platform.claude.com/docs/en/about-claude/pricing`), read on 2026-11-22. It has the models of the current line whose names that page gives: `claude-fable-5-2`, `claude-opus-5-5`, `claude-sonnet-5-5` and `claude-haiku-5-5`. Any other name has no price.
- **A program's own prices win.** A program gives a price by wrapping the provider (*Changing one part*, above) and answering `price` for the models it knows, with `from: PriceSource.Program`, passing the others on:

```kavach
type ShopAi: Provider {
    base: Anthropic

    fn price(self, model: String) -> Price? {
        if model == "claude-haiku-5-5" {
            // The shop's negotiated price.
            return Price(input: 0.08, output: 0.40, per: 1_000_000,
                         as_of: Date(year: 2026, month: 11, day: 1), from: PriceSource.Program)
        }
        self.base.price(model)
    }
    // … the other methods, each passed to `self.base`
}
```

- **A price is worked out when the program is built,** as `check` is (*Providers*, above): once for each model the program names, and for the default model. So a built program carries the prices of its build, and their date says how old they are.
- **A model with no known price** has a cost of `none`, never 0.
- **A cost uses each model's standard price.** A setting passed through `extra` that changes Anthropic's price isn't seen, so the estimate is off: fast mode (Opus 5.5 at $8 and $40, Fable 5.2 at $16 and $80 per million tokens), US-only inference (`inference_geo: "us"`, 1.1 times) and the Batch API (half price) (for a maintainer's review).
- **A cost is an estimate.** A price is known as of a date and may have changed; a program's own price is only as good as what it gave; the provider's bill is what counts. So every cost carries a note that says so, and printing a cost prints it (*Usage and cost*, below).

## Usage and cost: `ai.ask_full<T>`

`ai.ask_full<T>` asks as `ask<T>` does, with the same `model:`, retries, fallbacks, limits and errors, and gives the answer with what it took ([decision 0140](../../decisions/0140-ai-providers.md), choice 7). `ask<T>` stays as it is.

```kavach
use std.ai

const a = try ai.ask_full<Verdict>(`Is this clause risky? {clause}`)
print(a.value.risky)
print(a.usage.output)     // 96
print(a.model)            // claude-haiku-5-5
print(a.cost)             // about $0.0000892 (estimate: prices as of 2026-11-22; the provider's bill is exact)
```

```kavach
/// An answer, with what it took.
pub type Asked<T> {
    value: T
    usage: Usage           // every try's tokens, added up
    cost: Cost?            // none: a model it used has no known price, or a reply gave no counts
    model: String          // the model that answered
}

/// What an `ask` cost, worked out from prices: an estimate.
pub type Cost: Display {
    dollars: Decimal       // in US dollars
    note: String           // how far to trust it
}
```

- **`usage`** adds up the `Usage` of every try that got a reply: an answer asked for again because it wasn't a valid `T`, and each model of a list. A count no reply gave is `none`.
- **`cost`** is each try's tokens at its own model's price: input tokens not read from the cache at `input`, those read from it at `cached_input`, and output tokens at `output`, each divided by `per`. It is `none` when a try's model has no price, or its reply had no input or output count.
- **With no model asked** (a dry run, a generated test, or a `test` block without `with Ai = real`), `value` is the generated or scripted answer (8.5, 11.8), `model` is the first model's name, and `cost` and every count in `usage` are `none`.
- **Printing a cost** prints `about $<dollars> (<note>)`. The note is `estimate: prices as of <date>; the provider's bill is exact`, with the oldest date of the prices used; a program's own price says `the program's prices as of <date>`, and a package's `prices from <name> as of <date>`.

### Totals per run and per agent

`ai.spent()` gives what every `ask` of the run took so far, and `ai.spent(by: "Reviewer")` what one agent's took, since the program started:

```kavach
/// What the `ask`s of a run, or of one agent, took.
pub type Spent {
    asks: Int              // the asks that reached a model
    usage: Usage           // their tokens, added up
    cost: Cost?            // the asks whose cost is known; none: no such ask
    unpriced: Int          // the asks whose cost isn't known, left out of `cost`
}

const s = ai.spent()
print(`{s.asks} asks, {s.usage.input ?? 0} tokens in, cost {s.cost}`)
```

- An `ask` counts once it reached a model, whether it gave an answer or failed. A dry run, a generated test or a `test` block without `with Ai = real` (8.5, 11.5, 11.8) reaches none, so it adds nothing.
- `ask` and `ai.ask_full` count alike. The totals last while the program runs; a limit's totals across restarts are the agent's state file (8.3, 8.5).
- `ai.spent` needs no capability.
- A cost left out because it isn't known is counted in `unpriced`, and the note says so: `estimate: prices as of 2026-11-22; 2 asks with no known cost left out; the provider's bill is exact`.

## Counting tokens before sending: `ai.count`

`ai.count` counts a prompt's input tokens before it is sent, so a program can see whether it fits a model or a budget before it asks ([decision 0140](../../decisions/0140-ai-providers.md), choice 10):

```kavach
use std.ai

const prompt = `Is this clause risky? {clause}`
const n = try ai.count(prompt, model: careful())
if n.tokens > 50_000 {
    print(`too long: {n}`)      // too long: 61204 tokens (counted by the provider)
    return
}
const v = try ask<Verdict>(prompt, model: careful())
```

```kavach
/// A prompt's input tokens, counted before it is sent.
pub type Count: Display {
    tokens: Int
    exact: Bool        // true: the provider counted them; false: an estimate made without the network
    note: String       // how far to trust it
}

/// A count made without the network, and how it was made.
pub type Estimate {
    tokens: Int
    how: String        // "about 4 characters a token"
}
```

- **It is written as `ask` is,** without a type: `ai.count(prompt)`, or `ai.count(prompt, model: m)`. The model is chosen as for `ask`: the call's `model:`, else the running agent's `model`, else the default (`claude-haiku-5-5`), and worked out when the program is built. A list of models counts with its first model, the one asked first, and never moves on (for a maintainer's review).
- **What it counts:** the input tokens an `ask` with that model sends: the prompt and the `Model`'s `instructions`. Not the type `ask<T>` writes into its prompt (decision 0057), a few dozen tokens more, nor the answer.
- **How it counts:** with the provider's counting call, from `count_request`, where it has one. Else with its `estimate`, made without the network, and marked as one: `exact` is false. A provider with neither fails the call with `Failed(status: 0, "Shop can't count tokens: it has no counting call and no estimate (spec 8.4)")`.
- **The counting call is sent as an `ask`'s request is:** the runtime reads the key and puts it where `auth` says, sends it to `KAVACH_AI_URL` when that is set, and sends it again after a busy reply, as the `Model`'s `retries`, `timeout` and the provider's wait hint say (above). Counting calls pass a gate of their own for each provider and key, apart from the `ask`s' gate, as providers limit them apart (for a maintainer's review).
- **`read_count`** is called with each reply. When it gives `none`, the reply goes to `read`, so the provider says what went wrong as it does for an `ask`: a `Problem` is sent again or fails the call with its `AiError`, as above. A reply `read` finds no trouble in fails with `Failed(status: 200, "the counting call's reply had no count (spec 8.4)")`.
- **A counting call that fails** fails `ai.count` with its `AiError`; it doesn't fall back to the estimate, so a bad key or a used-up quota shows before the `ask` (for a maintainer's review).
- **`Anthropic()`** counts with Anthropic's token counting endpoint, `POST <api_url>/v1/messages/count_tokens`, which is free and has rate limits apart from the Messages API's. Its body is the Messages request's without `max_tokens` and `stop_sequences`, and without `extra`, which may hold a field the counting call refuses, such as `metadata`; the reply is `{"input_tokens": 412}`. This shape is from Anthropic's API reference (`https://platform.claude.com/docs/en/api/messages-count-tokens`) and its token counting guide (`https://platform.claude.com/docs/en/build-with-claude/token-counting`), read on 2026-11-22. Anthropic says its count can differ by a few tokens from what the message takes.
- **`Anthropic()`'s estimate** is one token for every 4 characters of the prompt and `instructions`, rounded up, with `how` `about 4 characters a token`. It is a rough guide: Anthropic's newer models take about 30% more tokens for the same text than older ones. `ai.count` uses it only for a provider that wraps `Anthropic()` without its counting call (for a maintainer's review).
- **Printing a count** prints `412 tokens (counted by the provider)`, or `about 103 tokens (estimate: about 4 characters a token)` for an estimate.
- **It needs `Ai`,** but it is not an `ask`: counting is free, so it adds nothing to `ai.spent`, and `limit Ai`'s rules (`count`, `tokens` and `cost`) and `approve` don't apply to it (for a maintainer's review). In an agent, it has an entry in the audit log (8.6), `Ai.count`, refused only while the audit log can't be written.
- A dry run, a generated test or a `test` block without `with Ai = real` (8.5, 11.5, 11.8) counts nothing and calls no provider method: the count is `about 0 tokens (dry run: nothing was counted)`.
- A count isn't kept in an agent's journal (8.5): an event run again after a restart counts again (for a maintainer's review).

The other providers are packages, each in a repository of its own (decision 0140, choice 8), kept locally for now: OpenAI-shaped Chat Completions (OpenAI, Azure, Ollama, llama.cpp, vLLM) and OpenAI's Responses API, Gemini, Bedrock, and Vertex for Google's own models.

*Not built yet* (decision 0140 sets how each works): in the Vertex package, not in Kavach, Vertex's `responseFormat` and Claude on Vertex (`rawPredict`), which wait for a user who needs them; for `Auth.GoogleToken`, a `sub` for domain-wide delegation; for `Auth.AwsSignature`, credentials from roles (the instance metadata service, containers, web identity, single sign-on, `role_arn` and `credential_process` in a profile): only the variables and the profiles above are read.
