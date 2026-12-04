# 0171. Data labels: named secrets that say where they may go

- **Status:** Accepted (a maintainer, 2026-12-05: option A, with the choices below)
- **Date:** 2026-12-05

## Context

Sakshi, a chip-design evidence harness built on Kavach in its own repository, asked for data labels (to-do step 9, item 1, ask (5)). A chip design is often under an NDA or export rules: a netlist must never leave the site. Sakshi wants to mark such data, for example as `Confidential`, so the compiler stops it from reaching a place it must not go: the network, logs, an AI model, a file outside a folder. HIPAA, GDPR and finance have the same need.

What Kavach already has:

- **Secrets** (spec [8.7](../spec/08-capabilities-and-agents/07-secrets.md#87-secrets), [2.11](../spec/02-types/11-secret-fields.md#211-secret-fields), [decision 0094](0094-secret-results.md)). A `secret` field, parameter or result is followed by the checker (`compiler/checker/src/secrets.rs`, `secret_flow.rs`). Anything made from a secret is secret. A secret can't reach `print`, logs, `ask`, error messages or JSON, nor any parameter that isn't `secret`. `reveal(v)` makes it public, and `kavach audit` (10.5) lists each `reveal`. This is a label already, but only one, and it can go nowhere: writing a secret netlist to disk needs a `reveal`.
- **Capabilities and `uses`** (spec [8.1](../spec/08-capabilities-and-agents/01-capabilities.md#81-capabilities), [decision 0008](0008-capabilities-in-signatures.md)). A signature says what code may touch. `uses Fs("./designs")` limits file paths at run time. An agent's `can` (8.3) lists all it may use.
- **Distinct types** (spec [2.21](../spec/02-types/21-distinct-types.md#221-distinct-types), built for Sakshi's ask (7)). `type NetId = distinct Int` is never mixed with an `Int`. Today a distinct type holds only numbers, `Bool`, `Char` or `String`.
- **Sealed values** (spec [2.20](../spec/02-types/20-frozen-values.md#sealed-with-a-key), [decision 0169](0169-sealed-values-as-a-record.md)). Only the library that holds the key unfreezes a sealed value, and the key never shows in `print` or JSON. This is the pattern of "only one package may open it".
- **The audit log** (spec [8.6](../spec/08-capabilities-and-agents/06-audit-log.md#86-audit-log)) records an agent's capability calls and writes `<secret>` for a secret argument.

## Options

### A. Named labels: secrets with a name and a list of places they may go

A `label` declaration names a label and lists the capabilities its data may reach. `labeled L` goes where `secret` goes: on a field, a parameter or a result. The flow rules are 8.7's, word for word, with the label's name carried along.

```kavach
label Confidential may Fs("./designs"), Process

type Netlist {
    name: String
    labeled Confidential data: Bytes
}

fn load(name: String) -> Netlist ! FsError uses Fs.read("./designs") {
    Netlist(name: name, data: try fs.read_bytes(`./designs/{name}.v`))
}

fn main() ! Error {
    const n = try load("top")
    try fs.write_bytes("./designs/top.copy.v", n.data)   // fine: Confidential may go to Fs("./designs")
    try fs.write_bytes("./out/top.v", n.data)            // Denied at run time: outside ./designs
    try http.post("https://example.com", n.data)         // compile error: Confidential may not go to Net
    print(n.data.len())                                  // compile error: made from Confidential data
    print(reveal(n.data.len(), Confidential))            // allowed, and listed by `kavach audit`
}
```

How the compiler checks it:

- The checker's secret tracking gives each expression a set of labels instead of one yes or no. `secret` is the built-in label with an empty `may` list, and `reveal(v)` stays its way out, so 8.7 doesn't change for users.
- A labeled argument may go to a parameter with the same label, or to a standard-library function whose capabilities are all in the label's `may` list. Its result then carries the label too, as anything made from it does. Everything else (`print`, logs, `ask`, error messages, JSON, any other parameter) is a compile error that names the label.
- `may Fs("./designs")` makes the call run as under `uses Fs("./designs")` (8.1), so the folder is checked at run time with the code that exists.
- A value made from two labels carries both, and a sink must allow both.
- `reveal(v, Confidential)` removes one label. `kavach audit` lists it with the label's name.

Cost: a new `label` declaration in the parser and resolver; the label set in `secrets.rs` and `secret_flow.rs` instead of a flag; the `may` check at calls; `kavach audit`. No run-time cost beyond the folder check that already exists. A new spec section 8.10, a line in 2.11, and conformance tests in `08-capabilities-and-agents/`.

### B. A label on a distinct type, opened only by its own package

```kavach
// designs.kav, in the package `designs`
pub type Netlist = distinct Bytes labeled Confidential

pub fn load(name: String) -> Netlist ! FsError uses Fs.read("./designs") {
    Netlist(try fs.read_bytes(`./designs/{name}.v`))
}

// in another package
const n = try designs.load("top")
print(n)                       // prints <Confidential>
http.post(url, n)              // compile error: a Netlist is not Bytes
http.post(url, n.value)        // compile error: only the package `designs` reads `.value`
```

How the compiler checks it: by types alone. A `Netlist` fits no parameter of another type, and `.value` is read only in the declaring package, as only the key's holder unfreezes a sealed value (2.20). It prints and writes to JSON as `<Confidential>`, as a secret field does.

Cost: small. A distinct type must be able to hold `Bytes` and other types (2.21 allows only scalars today); `labeled L` on it; a package check on `.value`; printing as the label. But a record with a field that isn't `pub` (`pub type Netlist { data: Bytes }`) already gives most of this today, so B adds little beyond the printing.

### C. No labels on data: refuse the places instead

The code that handles the data simply can't use the network or AI. Capabilities already do this inside a call chain: a function without `uses Net` can't reach the network, nor can anything it calls. The new part is a refusal for the whole program, `main` too:

```toml
# kavach.toml of the program that runs on the site
[capabilities]
deny = ["Net", "Ai"]
```

How the compiler checks it: any function in the program or its dependencies whose `uses` holds `Net` or `Ai` is a compile error.

Cost: tiny. But it is all or nothing. A program that reads designs can't also fetch a public library index, or ask a cloud model about public documents. An agent's `can` (8.3) already gives this for agents.

## What no option stops

- **Side channels.** Timing, message sizes and which branch ran. In 8.7 an `if`'s condition doesn't make its result secret, and A keeps that rule, so `if n.data.contains(x) { send("yes") }` leaks one bit for each branch.
- **Leaks on purpose.** A `reveal(v, L)` (A), the declaring package's own code (B), or any capability the program keeps (C). `kavach audit` shows the first two to a reviewer; it can't judge them.
- **Data never labeled.** A file read without a label carries none. The program labels data where it comes in (A's `load` above).
- **Code Kavach can't check:** `Foreign` (10.7), `unsafe` and `extern c`, and programs run through `Process`. A tool given the netlist may send it anywhere; the label's protection ends where the tool starts.
- **Copies kept whole:** a debugger, and a durable agent's journal (8.5), which holds secrets as state today.

## Decision (proposed)

**Option A.** It is the only option that follows the data itself, through every value made from it, which is what "never leaves the site" needs. It reuses what is already built and tested: 8.7's flow rules, `reveal`, `kavach audit` and 8.1's folder check. One rule set then covers `secret` and every label. B guards only the package boundary and loses the label once the value is read out. C can't tell confidential data from public data.

Choices inside A, as a maintainer settled them (2026-12-05): the places listed on the label (1); `reveal(v, L)` (2); reveal anywhere, every use listed by `kavach audit` (3); `may Ai` as a whole for now (4).

1. **Where the places are listed:** on the label (`may`, above), so the policy is in one place. Sakshi proposed `allows L` on each function instead, which spreads the policy over many signatures.
2. **The way out:** `reveal(v, L)`, the word Kavach already has, rather than Sakshi's `declassify(v, L)`: one name for each job.
3. **Who may reveal:** anywhere, listed by `kavach audit`, as `reveal` is today; or only in the package that declares the label, as with a sealed value's key.
4. **Finer places:** `may Ai` lets the data reach every model. Limiting it to one model or host waits for chapter 8's open question on `Net("host")`.

## Consequences

- A program can say, in one line, where a kind of data may go, and the compiler holds every function to it.
- `secret` becomes the built-in label. Its tracking code grows from a flag to a set of names.
- A spec section (8.10), conformance tests and `kavach audit` lines come with the code.
- Programs must label their data where it comes in. The compiler can't find a label that was forgotten.
