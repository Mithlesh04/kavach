# 7. Contracts

A contract states what a function expects and promises, in one line each. When AI writes the body, people review the contract, which is short, and Kavach checks that the body keeps it.

## 7.1 require: what the caller must ensure

```kavach
pub fn withdraw(account: Account, amount: Decimal) -> Account ! BankError
    require amount > 0
{
    …
}
```

If a `require` is false when the function is called, the **caller** has a bug.

## 7.2 ensure: what the function promises

`result` refers to the return value.

```kavach
pub fn withdraw(account: Account, amount: Decimal) -> Account ! BankError
    require amount > 0
    ensure result.balance == account.balance - amount
{
    if amount > account.balance {
        fail BankError.InsufficientFunds(needed: amount - account.balance)
    }
    account with { balance: account.balance - amount }
}
```

- `ensure` is checked only when the function succeeds. It does not apply when the function returns an error.
- Parameters are values (chapter 6), so `account.balance` in an `ensure` is always the balance *before* the call. No special "old value" syntax is needed.
- An `inout` parameter (3.9) is the exception: the function changes it, so an `ensure` sees its new value, the one the caller gets back.

## 7.3 invariant: always true for a type

```kavach
type Account {
    owner: String
    balance: Decimal

    invariant balance >= 0
}
```

An invariant is checked whenever a value of the type is created or changed, and one that doesn't hold is a panic. When the compiler knows the values, it is a compile error instead (7.7). An `Account` with a negative balance cannot exist. A change to one field checks again only the invariants that name that field (or `self`): the others still hold, as they did before the change.

A generic type's invariant is checked for each type the value is made with. It may use the type's parameters, and its number parameters (2.9).

```kavach
type Range<T: Comparable> {
    low: T
    high: T

    invariant low <= high
}

const r = Range(low: 1, high: 3)       // a Range<Int>
const s = Range(low: "b", high: "a")   // error: this always breaks `invariant low <= high` (7.7)
```

An invariant that walks a collection (`times.all(…)`, `sum`, `count`, `contains` and other methods that read every item) costs a walk on each change. A change to such a value inside a loop is a warning: the loop would walk the collection each round, which grows with the square of its size. Build the collection first, then make the value once.

```kavach
type Track {
    times: [Int]

    invariant times.all(t => t >= 0)
}

fn fill(n: Int) -> Track {
    let track = Track(times: [])
    for i in 0..n {
        track.times.push(i)              // warning: walks `times` each round
    }
    let times: [Int] = []
    for i in 0..n {
        times.push(i)
    }
    return Track(times: times)           // checked once
}
```

**Making a value whose invariant may not hold.** Data read from outside (a binary file, a chip file format) may break a type's invariant, and that is no bug in the program. `try T(...)` and `T(...) catch e => ...` make the value, and when an invariant doesn't hold they fail with an `InvariantError` instead of panicking. Its text names the type and the invariant. Without `try` or `catch`, a broken invariant is a panic, as before. Only the value made there is checked this way: a value made inside its fields still panics.

```kavach
type Dump {
    count: Int

    invariant count >= 0
}

fn read(n: Int) -> Dump ! InvariantError {
    try Dump(count: n)
}

const d = Dump(count: -1) catch e => {
    print(e)                          // invariant of `Dump` failed: count >= 0
    Dump(count: 0)
}
```

## 7.4 How contracts are checked

| Build | Checked |
|---|---|
| `kavach run`, `kavach run --native`, `kavach test`, `kavach build` | Every contract, at run time |
| `kavach build --release` | The `require` and `ensure` of `pub` functions and methods, and every invariant (default) |

A release build checks less, so it runs faster; every other build checks everything, so a broken contract shows up while you develop and test ([decision 0258](../decisions/0258-debug-and-release-builds.md)). `[build.release]` in `kavach.toml` sets what a release build checks:

```toml
[build.release]
contracts = "public"    # "all" | "public" | "none"
```

- `"all"`: every contract, as `kavach build` checks.
- `"public"`, the default: a `pub` function's `require` and `ensure`, which guard what callers outside the module pass in and get back, and every invariant.
- `"none"`: only invariants. A program can catch an invariant's error (7.3), so leaving it out would change what the program does (for a maintainer's review).

```kavach
fn share(total: Int, people: Int) -> Int
    require people > 0          // not checked by `kavach build --release`
{
    total / people
}

pub fn refund(amount: Int) -> Int
    require amount >= 0         // checked by every build
{
    amount
}
```

A failed contract is a **panic** (5.6). Its message is the contract, and its place, in the form of 5.8, is the line of the `require` or `ensure`; for an `invariant`, it is the line that made or changed the value, as the message names the invariant; for a `require` of a standard-library function, it is the line of the call (5.6):

```
panic: contract failed: require amount <= balance (amount = 80, balance = 50)
  at bank.kav:12
```

The **values** follow the contract in `kavach run`, `kavach run --native` and an unoptimized build (`kavach build --debug`), where a person is looking for the mistake (a maintainer, 2026-12-31). `kavach build` and `kavach build --release` show the contract alone: a program in use may hold data its log shouldn't. The rules:

- The values shown are the contract's names, their fields and their lengths (`amount`, `self.balance`, `items.len()`), each once, in the order written. What a call gives, or a lambda in the contract names, isn't shown.
- A value is shown when it has an order (1.8) or is of a union whose variants have no fields: numbers, text in quotes, dates. A list, a dict or another record may be long, and is left out.
- A value is on one line, a line break in it written `\n`, so a text can't add lines of its own to a log. Past 200 characters it is cut, with a `…`.
- A contract about a secret (8.7) shows no values. Nor does one that fails on a GPU (15), which gives none back; `kavach run` runs that code itself, and shows them.
- They are printed, and nothing more: the error `.wait()` gives for a task that panicked (9.1) and a crash report (14.30) hold the contract and its place alone, so a program reads the same text in every build.

### Static checking (roadmap)

- **Phase 3:** the compiler proves simple contracts at compile time and removes their run-time checks.
- **Phase 4:** an SMT solver can prove harder contracts for critical code (`kavach verify`).

Contracts written today keep working unchanged as checking gets stronger.

## 7.5 Contracts must be pure

A contract must not change anything or use any capability. It can only read values and call functions that have no `uses` clause. A function value may be called in a contract only when its type says it uses nothing, `fn(Int) -> Int uses ()`, as calling an unknown function value could do anything its maker could (8.1):

```kavach
fn check(f: fn(Int) -> Int, x: Int) -> Int
    require f(x) > 0        // error: `f` may use capabilities; give it the type `fn(Int) -> Int uses ()`
{ x }

fn checked(f: fn(Int) -> Int uses (), x: Int) -> Int
    require f(x) > 0        // allowed: `f` uses nothing
{ x }
```

"For all" and "there exists" need no special syntax. Use collection methods:

```kavach
ensure result.all(.amount > 0)
require orders.any(.status == Status.Paid)
```

## 7.6 example: a concrete case

`require` and `ensure` describe every call. `example` shows one specific call and its expected result:

```kavach
pub fn withdraw(account: Account, amount: Decimal) -> Account ! BankError
    require amount > 0
    ensure result.balance == account.balance - amount
    example withdraw(Account(owner: "Anna", balance: 100), 30).balance == 70
    example withdraw(Account(owner: "Anna", balance: 10), 50) fails BankError.InsufficientFunds(needed: 40)
{ … }
```

- `example <call> == <value>` (or any `Bool` expression using the call) must be true.
- `example <call> fails <error>` must return that error.
- Examples come after `ensure` and follow the same purity rule (7.5). What an example calls doesn't count toward its function's `uses` (8.1): a capability an example uses is refused at the example, not blamed on the function.
- `kavach test` runs every example (chapter 11), the methods' too. Examples also appear in editor hover text and in docs, so they are documentation that can't go out of date.
- An example sees the clock a generated case does: 2026-01-01 00:00 UTC, frozen (11.5). So an example that reads the clock gives the same result on any day. Random numbers are a capability, so an example of a function that uses `Random` is refused, as any capability is (for a maintainer's review): test it in a `test` block, whose draws are seeded (11.5).
- In an example, a call that can fail needs no `try`: if it fails, the example fails. That is why `withdraw(…).balance == 70` above can read the balance directly.
- Examples are left out of non-test builds.

## 7.7 A call that always breaks a contract

When the compiler knows what a call passes (the known values of 1.8), a call for which a `require` of the function is false is a compile error (`always-fails`, 13.6). It would always panic, so it is found before the program runs, with the contract and the value. Parts joined with `and` are each checked, and a part needs only what it reads known: one that compares a parameter with a number, that parameter; one that compares two (`low <= high`) or calls a function, each of them. A part that reads a list only with `len()` or `is_empty()` needs only its length known: `[a, b]` breaks `require xs.len() >= 3`, whatever `a` and `b` are.

```kavach
fn half(x: Int) -> Int
    require x > 0
{
    x / 2
}

print(half(-4))     // error: this call always breaks `require x > 0` of `half`: `x` is -4
```

- A literal default that the call leaves out is a known argument too: with `fn half(x: Int = -4)`, `half()` is the same error.
- A method of the program's own is checked the same way: with `fn add(self, n: Int) require n > 0` on `Meter`, `meter.add(-4)` is the same error. A part that reads `self` is checked only while running.
- In a generic function, only a `require` that compares parameters is checked this way, with a number or with each other: with `fn biggest<T: Comparable>(a: T, b: T) -> T require a != b`, `biggest(2, 2)` is the same error. Any other `require` of a generic function, such as one that calls a function, is checked only while running.
- A call through a function value is checked only while running, even when the value is known: `const f = half`, then `f(-4)`, compiles and panics.

The same goes for a value a function returns. When the compiler knows it (the last expression of the body, of a branch at the end of it, or a `return`), and an `ensure` that compares `result` with a number is false for it, that is a compile error, even in a branch that may not run: whenever it runs, it panics.

```kavach
fn clamp_low(x: Int) -> Int
    ensure result >= 0
{
    if x < 0 {
        return -1       // error: this always breaks `ensure result >= 0` of `clamp_low`: `result` is -1
    }
    x
}
```

A `for` over a range of known numbers passes its first and last values too, as in 1.8: `for i in -3..0 { half(i) }` is an error, with `i` as the first value that breaks the `require`.

**The standard library's contracts** count too: a call of a standard function with a known value that breaks its `require` is a compile error, as for a program's own function. So are those that compare two parameters (`require until > from` of `random.int`, 14.15) or call a check of the library's own (`require level_fits(format, level)` of `compress.encode`, 14.21). Whatever a part of a standard-library `require` calls, even `all` or `any` over a list, it is checked while compiling when every argument that part reads is known (`key.categorical([1.0, -0.5])` is an error):

```kavach
const s = audio.sound([], 10, 1)                      // error: this call always breaks `require rate >= 1000` of `audio.sound`: `rate` is 10
print(random.int(7, 1))                               // error: always breaks `require until > from`
print(compress.encode(data, Format.Zstd, level: 23))  // error: always breaks `require level_fits(format, level)`
print(test.is_close(a, b, ulps: -1))                  // error: always breaks `require … ulps >= 0`
```

**Every other known panic** is a compile error with the same code ([decision 0282](../decisions/0282-certain-failures-are-compile-errors.md)), as 1.8 says for operators: a method of a built-in type (`clamp` with `lo` above `hi`), an operator, or a conversion (`Int8(300)`) given known values that always make it panic. The message is the one the run would give. So are:

- **A position or an index** outside a list whose length is known, or outside known text, and an item added to a list known to be full (2.2).
- **Known text too long for its type**, `String<max: n>` (2.1).
- **A record whose `invariant` known fields break** (7.3): `Account(balance: -5)`, `a with { balance: -5 }` and `a.balance = -5`. Its parts joined with `and` are each checked, as a `require`'s are, and a list field only counted needs only its length known. `self.balance` reads `balance`; any other use of `self`, such as `self.valid()`, needs every field known. A part that reads a field whose value isn't known is checked only while running. Under `try` or `catch` a broken invariant is an error value, so it is no compile error there.

```kavach
type Account {
    owner: String
    balance: Int

    invariant balance >= 0
}

fn open(owner: String) -> Account {
    Account(owner: owner, balance: -5)     // error: this always breaks `invariant balance >= 0` of `Account`, from its known fields: `balance` is -5
}

let line: String<max: 8> = "sum: "
line += "1000"                             // error: text of 9 bytes doesn't fit String<max: 8>
```

**Only what is certain.** It is an error only when the line fails every time it runs. A test before the line may be there to keep the bad value away, so a name that a test reads isn't known in two places:

- in the code the test decides about: the branches of an `if` or a `match`, the body of a `while`, the right side of `and`, `or` and `??`;
- after that code, when it leaves with `return`, `fail`, `break` or `continue`.

This holds for a `const` too. Everywhere else the name is known:

```kavach
const people = 0
if people > 0 {
    print(100 / people)     // no error: the `if` tests `people`
}
print(100 / people)         // error: this always panics: division by zero
```

```kavach
fn show_share(total: Int) {
    const people = 0
    if people == 0 { return }
    print(total / people)   // no error: the `if` above leaves when `people` is 0
}
```

A test that expects the panic passes the value through a parameter, so it isn't known: `fn half_of(x: Int) -> Int { half(x) }`.

A value the compiler can't know (read from input, worked out in a loop) is still checked when the program runs (7.4).

## 7.8 Where contracts go

`require` and `ensure` go in a function's signature, after `->`, `!` and `uses`, before `example` and the body's `{` (3.5). `invariant` goes in a record type's body, after its fields; a union has no body, so it has none. Written anywhere else, a contract is a compile error with the code `contract` (13.6), whose message says where it goes:

```kavach
fn half(n: Int) -> Int {
    require n > 0           // error: `require` goes in the function's signature, before its `{`
    n / 2
}
```

- A `require` or `ensure` inside a body, or an `invariant` in a function or before a field, is refused. A check inside a body is an `assert`.
- A method an interface or a capability declares with no body takes no contract and no `example`: nothing would check it. Write them on each method that implements it.
- A clause out of order around a `require` or `ensure`, such as `ensure` before `uses`, or `ensure` before `require`, is refused: `` `uses` must come before `ensure` ``.

## Open questions

- Loop invariants for the static checker (Phase 3).
- **For a maintainer's review** (2026-11-27): a function value is checked where a contract calls it, `f(x)` or `self.f(x)`. One a contract gives to a built-in method, `require xs.all(f)`, is not checked yet: should it need `uses ()` too?
