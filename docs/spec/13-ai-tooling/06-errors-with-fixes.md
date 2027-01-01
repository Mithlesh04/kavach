# 13.6 Errors that carry their fix

Every message has a short, machine-readable form:

```
kavach check --format json
{"file":"src/a.kav","line":3,"col":11,"severity":"error","code":"unknown-name","message":"`totl` is not defined; did you mean `total`?","fix":{"replace":"totl","with":"total","safe":false}}
```

- One line per message, with no source excerpt. `kavach check --format json --context` adds it: `"source"`, the line of code the message is about, as it is written.
- `code` says what kind of mistake it is, so a tool can act on the kind without reading the wording. The codes are stable; the wording may change.

| Code | The message says |
|---|---|
| `syntax` | The parser couldn't read the code |
| `not-kavach` | A habit from another language (`let mut`, `len(xs)`, overloading), or something Kavach has taken away (12.7), with Kavach's way (the tables below) |
| `unknown-name` | A name that isn't defined, isn't defined yet, or isn't a module; a module that doesn't exist |
| `no-field`, `no-method` | A type has no such field or method |
| `type-mismatch` | A value of the wrong type, or a type missing what is asked of it |
| `arguments` | Arguments or fields missing, extra, or not what the function takes |
| `capability` | A capability used but not listed in `uses`, `can` or `kavach.toml` (8.1) |
| `can-fail` | An error not handled with `try`, `catch` or `match`, or handled where nothing fails |
| `cannot-change` | A change to a `const` or to what isn't a variable |
| `not-covered` | A `match` that misses a case |
| `private`, `secret` | A private name used outside its module, a `pub(read)` field changed there, or a record with a private or `pub(read)` field made there (10.1); a secret value leaving, or, as a warning, a key or a password written in the program (8.7) |
| `always-fails` | A call or index that would always fail, found at compile time (7.7) |
| `operators`, `variant`, `duplicate`, `no-value`, `wrong-place` | An operator a type doesn't have, or an operator's rules (1.8, 2.16), a variant written without its type, a name declared twice or a built-in name declared again (1.15), a value from a function that gives none, something used where it doesn't go |
| `unsafe`, `gpu`, `contract`, `agent-setting`, `literal` | The rules of `unsafe` (6.4), `gpu fn` (15), contracts (7), agents' settings (8.4), and literals: a literal checker's (10.15), or a number written where only some are allowed (below) |
| `unused`, `style`, `too-long` | A name never used (a warning), a name in the wrong style (an error, 1.5), a file named as no module can be (a warning, 10.1), a file or function over its limit (12.1: a file is an error, a function a warning, by default) |
| `embedded-file` | A file or folder named by `embed`, `embed_text` or `embed_dir`, or its path, that is wrong: missing or unreadable, a file where a folder goes or the other way round, outside the package, not written as text with `/` from the package's root, or not UTF-8 (10.16) |
| `settings` | A mistake in `kavach.toml`: a section or setting that is unknown, of the wrong type or out of range, or a dependency that can't be used (10.4, 10.11, 10.12) |
| `read-once` | A stream read again after it was read (2.22) |
| `select`, `board` | The rules of `select` (9.10): its waits, patterns and arms; and what a program built for a board can't have, the `no_heap` profile's refusals (10.19) |
| `deprecated`, `never-runs`, `unwrap` | Warnings: a call to a deprecated function (12.6), code that never runs (4.7), `.unwrap()` outside `test` and `example` (2.7) |
| `check` | Any other |

**Which code a mistake gets.** Where a mistake could be read as two kinds, this table decides. The compiler, the editor and the usage tests use the same code.

A wrong number gets one of three codes. The first that fits decides:

1. **`literal`: the place takes only some numbers,** whatever their type. Examples are a channel's capacity, a count of cores, a port, a type's width, a slice's step: `on cores(0)`, `xs[::0]`. So is anything else written where a number must be known while compiling: `Bytes<len: n>`.
2. **`type-mismatch`: the number doesn't fit the type it is given as:** `const n: Int8 = 300`.
3. **`always-fails`: the number is fine, and the call, index or operator it is used in would fail each time it runs:** `Int8(300)`, `Int("two")`, `sizes[5]` of three items, `math.isqrt(-4)`.

| Mistake | Code | Example |
|---|---|---|
| An argument of the wrong type | `type-mismatch` | `half("4")` |
| An argument missing or extra, or a name no parameter has | `arguments` | `half(4, 2)` |
| A function given where its type doesn't fit: too many parameters, another type | `type-mismatch` | `memo.new(f)` with an `f` of two parameters (14.37) |
| A function that can fail given where one that can't is asked for | `can-fail` | `memo.new(load)` with `fn load(p: String) -> Text ! Error` (3.4) |
| A list, text, `Bytes` or number that may not fit the size its type gives, given with no conversion | `can-fail` | `const key: Bytes<len: 32> = data`: write `try Bytes<len: 32>(data)` (2.9) |
| A `plugin.load<T>` whose `T` isn't an interface, or has a method that can't be refused | `type-mismatch` | `plugin.load<Scoring>(…)` with a record `Scoring` (8.10) |
| A value of a function that isn't one, called | `type-mismatch` | `total(3)` where `total` is an `Int` |
| A type with no JSON schema given to `ask<T>` or `json.schema<T>` | `type-mismatch` | `ask<Bytes>`, or a record that holds itself (8.4, 2.12) |
| A stream printed or indexed, or a slice of one that counts from its end | `type-mismatch` | `print(s)`, `s[#3:]`: write `s.to_list()` (2.22) |
| The two sides of an operator of different types | `type-mismatch` | `"Total: " + 5` |
| A value that isn't a `Bool` in a condition or for `and`, `or`, `not` | `type-mismatch` | `if queue`, `not queue` (4.1) |
| An optional where its value is needed | `type-mismatch` | `xs.first() + 1` (13.12) |
| A conversion the type doesn't have | `type-mismatch` | `Int(true)` (2.1) |
| A whole number a float can't hold exactly, where a float goes | `type-mismatch` | `const big: Float = 9007199254740993` (2.1) |
| Two number types that don't mix: a variable, or what arithmetic gives, beside another type or given as one | `type-mismatch` | `cents * 1.1` for an `Int` `cents`, `const half: Float = 7 / 2`, a `Decimal` beside a `Float` (2.1) |
| A `let` or `const` set to a number with no type, used as another number type | `type-mismatch` | `let total = 0`, then `total += price` for a `Decimal` `price`: write `let total: Decimal = 0` (1.7) |
| A `Char` given to `push` on a `TextBuilder` | `type-mismatch` | `b.push('a')`: write `b.push_char('a')` (2.18) |
| An operator the type doesn't have; a number on the left of a type that keeps it on the right | `operators` | `"ab" - "b"`, `-n` on a `UInt`, `<` on dicts, `==` on a stream (2.22); `2.0 * m` on a matrix (2.16) |
| Items or a key with no order, where one is asked for | `operators` | `max_by(p => p)` on records, `<` on optionals (1.8, 14.2) |
| `x % 2 == 1` on a signed number (a warning) | `operators` | `if n % 2 == 1` (1.8) |
| `==` or `!=` on two floats worked out while running (a warning) | `operators` | `if total == 0.3` (1.8) |
| An optional error type; `fail` given `none`, or a value that may be it | `can-fail` | `fn f() -> Int ! Int?`, `fail none` (5.1) |
| `fail` in a function with no `!` | `can-fail` | `fail Empty` in `fn first(xs: [Int]) -> Int` |
| A function with `inout` parameters used as a value | `wrong-place` | `const f = grow` (3.9) |
| A number literal outside its type's range, or with more digits than its type holds | `type-mismatch` | `const n: Int8 = 300` (2.1) |
| A conversion of a known value that doesn't fit, or of written text that can't be read | `always-fails` | `Int8(300)`, `Int("two")` (2.1) |
| A list whose items have no order sorted, or asked for its `min` or `max` | `operators` | `[{"a": 1}].sort()` (1.8) |
| Two values that hold a function compared | `operators` | `button_a == button_b` (1.8) |
| A pattern that may not match in `const`, `let`, `for` or `if let`; a record pattern by its type's name inside a list pattern | `wrong-place` | `const Shape.Circle(r) = s` (1.12) |
| A pattern that takes apart another kind of value than it is given | `type-mismatch` | `for [a] in [1, 2]`, `const (x, y) = 3` (1.12) |
| `...rest` before another item of a pattern | `syntax` | `const [...rest, last] = xs` (1.12) |
| A module constant read by one written above it, or by itself | `unknown-name` | `const a = b + 1` above `const b = 2` (1.13) |
| A module constant that holds a stream, or a value with one in it | `wrong-place` | `const names: Stream<String> = ["Anna"]` (1.13) |
| A variable set twice in one tuple assignment | `duplicate` | `(a, a) = (1, 2)` (1.14) |
| An `if`, `match` or `select` whose value is used, with a branch that gives none: an assignment, or a call that returns nothing | `no-value` | `const n = match k { 1 => 5, _ => total = k }` (4.3) |
| A `break` or `continue` with no loop around it | `wrong-place` | `xs.map(x => { break })` (4.6) |
| A label that names no loop around it; a loop's label used again inside it | `unknown-name`; `duplicate` | `break rows` outside `rows:` (4.6) |
| A label or `on` before a `for` in a list literal | `wrong-place` | `[on cores for x in xs { x }]` (2.2) |
| A method that changes its value called through `?.` | `wrong-place` | `groups.get("a")?.push(1)` (2.7) |
| An `extend` whose method the type has already | `duplicate` | `extend String { fn upper(self) … }` (2.5) |
| A method an `extend` adds in a module this file doesn't use | `no-method` | `"a".shout()` with no `use words` (2.5) |
| A frozen value changed; a fixed-length list given or losing an item | `cannot-change` | `limits["cpu"] = 4` (2.20), `v.push(4.0)` on a `[Float]<len: 3>` (2.2) |
| A key given to `unfreeze` of a value with none, or left out for a sealed one | `arguments` | `limits.unfreeze(key: k)` (2.20) |
| `fail` with a value that isn't of the function's error type; a `catch` handler that gives a value of another type | `type-mismatch` | `fail 3` in `fn f() ! AgeError` (5.1) |
| A count of cores or threads below 1; a GPU's number or a tensor's axis below 0 | `literal` | `on cores(0)` (4.9), `on gpu(-1)` (15.6), `t.sum(axis: -1)` (14.33) |
| A `Shared`, or a value that holds one, as a module constant | `wrong-place` | `const m = memo.new(f)` (1.13) |
| An `extend` of a list, dict, set or ring of one written item type | `wrong-place` | `extend [Int] { … }`: write `extend<T> [T]` (2.5) |
| A `Columns` type with a field it can't hold, or with `Drop`; `Columns` in an `extend` | `type-mismatch`; `wrong-place` | `type Named: Columns` with a `String` field; `extend P: Columns` (2.26) |
| A type, interface, capability or agent used as a value | `wrong-place` | `const b = Buyer()` where `Buyer` is an agent: write `Buyer.start()` (8.8) |
| An agent's clause, or a test's `with`, written another way | `syntax`; `not-kavach` for another framework's word | `can [Ai, Shop.refund]`: write `can Ai, Shop.refund`; `handle check(…)`: write `on check(…)` (8.3) |
| A model given by its name alone | `type-mismatch` | `model "claude-opus-5-5"`: write `model Model(name: "claude-opus-5-5")` (8.4) |
| `deprecated` before anything but a `fn` | `wrong-place` | `deprecated "…"` before a `const` (12.6) |
| `with X = real` on a capability other than `Ai` and `Env` | `arguments` | `with Window = real` (11.8) |
| `try` in a function whose error type doesn't hold the call's error | `can-fail` | `try load()` of a `LoadError` in `fn f() ! SaveError` (5.2) |
| A variant the value's union doesn't have, or of another union, in a `catch` or `match` | `unknown-name`, `type-mismatch` | `Status.Late`; `SaveError.Full` on a `LoadError` (2.6) |
| A method used as a value, without its `()` | `no-field` | `id.version`: write `id.version()` |
| A function in a contract that uses a capability | `contract` | `ensure shown(result)` where `shown` prints (7.5) |
| A `fn` declared inside a function's body | `wrong-place` | `fn main() { fn double(n: Int) -> Int { n * 2 } }`: write `const double = (n: Int) => n * 2`, or move `fn double` to the top of the file (3.1) |
| A type's width out of 1 to 65,535, or a range that holds no value | `literal` | `Int<bits: 70_000>`, `Int<range: 5..5>` (2.1) |
| A type's number without its name, or missing | `arguments` | `Grid<Float, 2, 3>`, `Grid<Float>`: write `Grid<Float, rows: 2, cols: 3>` (2.9) |
| A type's number known only while running | `literal` | `Bytes<len: n>` with `n` a `let` or a parameter (2.9) |
| A `Decimal`'s `digits` or `places` out of its range (a maintainer's choice, 2026-12-10) | `check` | `Decimal<digits: 80_000, places: 2>`, `Decimal<digits: 2, places: 3>` (2.1) |
| A size known while compiling given to `capacity`; a limit past 4,294,967,294 | `literal` | `List.capacity(5)`, `[Int]<max: 5_000_000_000>` (2.2) |
| A channel capacity of 0 or less, written or a constant | `literal` | `Channel<Int>(capacity: 0)` (9.4) |
| A fraction before a `Duration`'s unit | `literal` | `1.5.seconds`: write `1500.ms` (14.4) |
| A `Model`'s `max_tokens` or `retries` out of its range | `literal` | `max_tokens: 200_000` (8.4) |
| A port out of 1 to 65535 in `uses Net(…)` | `literal` | `uses Net(port: 70_000)` (8.1) |
| Some of a capability's methods with a body and some without; a `self` in one with a body | `capability` | `fn send(to: String) ! EmailError { … }` beside `fn check(to: String) ! EmailError` (8.2) |
| A contract or an `example` on a capability's method | `contract` | `require to != ""` on `Email.send` (8.2, 7.8) |
| A host, port or folder in `uses` that isn't written as plain text or a number | `capability` | `uses Net(host: h)` (8.1) |
| A written slice step of 0 | `literal` | `xs[::0]` (2.19) |
| A written index past a `Bytes<len: n>` | `always-fails` | `key[32]` (2.13) |
| A typed constant whose value overflows | `always-fails` | `const big: Int = 9223372036854775807 + 1` |
| A loop over `0..=xs.len()` that reads `xs[i]` (a warning) | `always-fails` | `for i in 0..=xs.len()` (4.4) |
| A written negative index | `not-kavach` | `xs[-1]`: write `xs[#1]` (2.19) |
| `=` in a condition | `not-kavach` | `if x = 4`: write `==` (4.1) |
| Something Kavach has taken away | `not-kavach` | `Int.parse(text)`: write `Int(text)` (12.7) |
| A copy of an item or a field, changed and never read again (a warning) | `check` | `let t = todos[0]`, then `t.done = true`: write `todos[0].done = true` (6.1) |
| A task given back by the lambda that spawned it; a task nobody waits for, stopped at its first wait (a warning) | `check` | `ids.map(id => spawn load(id))` (9.2) |
| An `is` check that is always true (a warning) | `check` | `n is Int` where `n` is an `Int` (2.15) |
| A `pub(read)` field changed outside its type's module: assigned, changed in place, passed `inout` or set with `with` | `private` | `a.balance = 100`, `a.history.push(3)` (10.1) |
| A record with a private or `pub(read)` field made outside its type's module | `private` | `bank.Account(balance: 1, …)`: call a `pub fn` of `bank` that makes one (10.1) |
| A `select` arm whose wait isn't `take()` or `put(v)`; a `select` with no wait, two `after`s or two `else`s; an `else` with no `Taken.Item(…)` arm; a pattern that may not match; a pattern on a `put` | `select` | `select { r.try_take() => … }` (9.10) |
| A value, call or capability a board doesn't have, in a project built for a board | `board` | `xs.push(4)` on a list without a `max` (10.19) |
| A contract in the wrong place: `require` or `ensure` in a body, `invariant` in a function or before a field, a clause out of order around a `require` or `ensure`, a contract or an `example` on a method with no body | `contract` | `ensure` before `uses` (7.8) |

**Habits from other languages.** Each is a `not-kavach` error whose message names Kavach's way. A word is refused only where it is the habit: `public fn` is refused, and a variable named `public` or `console` is the program's own.

| Habit | Written | Kavach's way |
|---|---|---|
| `var`, `let mut`, `:=` | `var n = 0`, `n := 0` | `let n = 0` (1.4) |
| `null`, `nil`, `None`, `undefined`, `NULL` | `return null` | `none` (2.7) |
| `;` at the end of a statement | `n += 1;` | `n += 1` (1.1) |
| `&&`, `\|\|`, `!`, `===`, `!==` | `a === b` | `and`, `or`, `not`, `==`, `!=` (1.8) |
| `++`, `--` | `count++` | `count += 1` (1.8) |
| `? :` | `ok ? "yes" : "no"` | `if ok { "yes" } else { "no" }` (4.1) |
| `switch`, `case` | `switch day { case 1: … }` | `match day { 1 => … }` (4.3) |
| A C-style `for` | `for (i = 0; i < n; i++)` | `for i in 0..n` (4.4) |
| A loop's names with no brackets, `of` | `for k, v in d`, `for i, x in enumerate(xs)`, `for (const x of xs)` | `for (k, v) in d`, `for (i, x) in xs.enumerate()`, `for x in xs` (4.4) |
| A block after a `:`, `do` | `for x in xs:` | `for x in xs { … }`, `while true { … }` (4.4, 4.5) |
| `throw`, `raise`, `try { … } catch`, `except`, `finally` | `throw Empty` | `fail Empty`, and `catch` after the call (5) |
| `defer`, `with open(…)` | `defer f.close()` | nothing: a file closes by itself (6.1); `fs.read_text(path)` (14.3) |
| `yield`, `global`, `@name` over a function | `yield 1`, `global count`, `@cache` | a list, or a channel's `Receiver` (2.22, 9.4); an `inout` parameter (3.9); the function's own code |
| `case`, `default` and `when` in a `match` | `case 1: …`, `default: …`, `n when n > 2` | `1 => …`, `_ => …`, `n if n > 2` (4.3) |
| `Some`, `Ok`, `Err`, `?` and `!` after a value | `Some(5)`, `Ok(x)`, `Int(text)?`, `name!` | `5`, `x`, `try Int(text)`, `name ?? "nobody"` (2.7, 5) |
| Another language's range | `0..<3`, `0...3`, `1 to 3`, `0..10 step 2`, `xs[..2]` | `0..3`, `0..=3`, `1..=3`, `(0..10)[::2]`, `xs[:2]` (1.8, 2.19) |
| A record in braces | `Point { x: 1 }` | `Point(x: 1)` (2.4) |
| `extends`, `implements`, references, any number of arguments | `<T extends Number>`, `x: &mut Int`, `*args`, `limit?: Int` | `<T: Number>` (2.9), `inout x: Int` (3.9), `args: [Int]`, `limit: Int? = none` (3.2) |
| Several names or values with no parentheses | `let a, b = 1, 2`, `print "hi"`, `a = b = 2` | `let (a, b) = (1, 2)` (1.14), `print("hi")`, one line for each (1.4) |
| `...`, `<>`, `not in`, `typeof` | `[...xs, 3]`, `P(...p, b: 3)`, `a <> b`, `x not in xs`, `typeof x` | `xs + [3]`, `p with { b: 3 }`, `!=`, `not xs.contains(x)`, `x is Int` (1.8, 2.2, 2.4, 2.15) |
| Another language's lambda | `(x) -> x * 2`, `fn(x: Int) { … }`, `xs.map { it * 2 }` | `x => x * 2`, `xs.map(x => x * 2)` (3.3) |
| A conversion before the value, a message in an `assert` | `(Int) x`, `x as Int`, `assert ok, "bad"` | `Int(x)` (2.1), `assert ok` (11.8) |
| `async`, `await` | `await load()` | `load()`: any function can wait; `spawn` and `.wait()` run work at once (9) |
| `class`, `extends`, `struct` | `class Dog extends Pet` | `type Dog { … }`, and an interface (2.4, 2.8) |
| `enum` | `enum Color { Red, Green }` | `type Color = Red \| Green` (2.6) |
| `new`, `instanceof` | `new User()`, `x instanceof Circle` | `User(name: "Anna")` (2.4), `x is Circle` (2.15) |
| `while let`, `&self` | `while let x = xs.pop() { … }`, `fn len(&self)` | `while true { if let x = xs.pop() { … } else { break } }` (4.2, 4.5), `self` or `inout self` (2.5) |
| a format in a template | `` `{price:.2f}` `` | `` `{price.text(places: 2)}` `` (14.2) |
| collections by other names | `HashMap<String, Int>()`, `Vec`, `Queue`, `a \| b` on sets | `{:}`, `[]`, `a.union(b)` (2.2, 14.2) |
| fields after `is` | `m is Msg.Text(body)` | `m is Msg.Text`, and `match m { Msg.Text(body) => … }` (2.15, 4.3) |
| a block of tasks | `parallel { f(1) }` | `spawn f(1)` (9.1), `xs.parallel_map(f)` (9.3) |
| a tool of an agent | `tool search(q: String)` | a method of a `capability`, and a `can` line (8.2, 8.3) |
| Another language's type | `string`, `number`, `int`, `any`, `string[]`, `Map<string, number>`, `list[str]`, `string \| null` | `String`, `Float`, `Int`, `String \| Int`, `[String]`, `{String: Float}`, `[String]`, `String?` (2) |
| `public`, `private`, `export` | `export fn total()` | `pub fn total()`; the rest is private (10.1) |
| `import`, `from … import`, `#include`, `require` of a file | `from maths import add` | `use maths.{add}` (10.2) |
| `mod`; a path from the file's own folder; every name at once | `mod orders`, `use ./orders`, `use orders.*` | `use orders`, `use orders.{total}` (10.1, 10.2) |
| `del`, `delete` | `del xs[0]`, `delete ages["anna"]` | `xs.remove(0)`, `ages.remove("anna")` (2.2) |
| `def`, `function`, `func`, `lambda`, `elif` | `function total(xs)`, `lambda x: x + 1` | `fn total(xs: [Int]) -> Int`, `x => x + 1`, `else if` (3.1, 3.3, 4.1) |
| `=` after an argument's name | `print("a", end="")` | `print("a", end: "")` (3.2) |
| Another language's print | `console.log(x)`, `System.out.println(x)`, `Console.WriteLine(x)`, `println!("{}", x)`, `fmt.Println(x)`, `printf("%d", x)`, `println(x)` | `print(x)` (1.10) |
| A dict in brackets, `{}` kept in a variable | `["Anna": 31]`, `[:]`, `let counts = {}` | `{"Anna": 31}`, `{:}` (2.2) |
| A function for what is a method or a conversion | `len(xs)`, `sorted(xs)`, `reversed(xs)`, `abs(x)`, `min(a, b)`, `append(xs, x)`, `str(x)`, `int(x)` | `xs.len()`, `xs.sort()`, `xs[::-1]`, `x.abs()`, `a.min(b)`, `xs.push(x)`, `String(x)`, `Int(x)` |
| A function or object everyone knows from JavaScript or Python | `input()`, `parseInt(s)`, `range(3)`, `sum(xs)`, `enumerate(xs)`, `setTimeout(f, 100)`, `fetch(url)`, `open(path)`, `Math.round(x)`, `JSON.parse(s)`, `process.env`, `this.name` | `io.read_line()`, `Int(s) catch 0`, `0..3`, `xs.sum(x => x)`, `xs.enumerate()`, `time.sleep(100.ms)`, `http.get(url)`, `fs.read_text(path)`, `math.round(x)`, `json.parse(s)`, `env("PORT")`, `self.name`, with the `use` each needs |
| A name another language's library has: a module, a function, a constant, a method or a field | `use std.env`, `process.exec("ls")`, `math.PI`, `r.status_code`, `now.isoformat()`, `Mutex(0)`, `thread.spawn(f)` | `env("PORT")` with no `use`, `process.run("ls", [])`, `math.pi`, `r.status`, `now.iso()`, `Shared(0)`, `spawn f()` |
| Text or a list times a number | `"-" * 20`, `[0] * 5` | `"-".repeat(20)`, `(0..5).map(_ => 0)` |
| Another language's operator | `a xor b`, `7 div 2`, `7 mod 2`, `x >>> 2`, `"%d items" % n` | `a != b`, `7 / 2`, `7 % 2`, `x >> 2` (1.8), `` `{n} items` `` (1.7) |
| `abstract class`, `data class`, `sealed interface`; `else:` | `abstract class Shape`, `data class Order` | `interface Shape { … }` (2.8), `type Order { … }` (2.4), `} else { … }` (4.1) |
| Another language's form for what can fail | `-> Int throws Error`, `Result<Int, Error>`, `catch (err) { … }`, `load() else { … }` | `-> Int ! Error`, `catch err => { … }` (5.1, 5.3) |
| A function's type without `fn`; fields in braces in a pattern; `else =>`, or `,` or `or` between patterns, in a `match` | `(Int) -> Int`, `Square { s } => s`, `else => 0`, `1, 2 => 0` | `fn(Int) -> Int` (3.4), `Square(s) => s` (2.6), `_ => 0`, `1 \| 2 => 0` (4.3) |
| `for { … }`, `repeat`; a module's path with `::` or in quotes | `repeat 3 { … }`, `use std::fs` | `while true { … }`, `for _ in 0..3 { … }` (4.4, 4.5), `use std.fs` (10.2) |
| f-strings, `r"…"`, `"""`, `\"` in quotes, text in single quotes | `f"{n} cups"`, `"\"hi\""`, `'hi'` | `` `{n} cups` ``, `` `"hi"` ``, `"hi"` (1.7) |
| `#` before a comment | `# note` | `// note` (1.2) |
| Overloading | a second `fn area` | another name, or a default argument (3.2) |

Another language's name for a method is `not-kavach` too, when Kavach has a method or form for the same job and the message names it (14.2): `append`, `add` and `push_back` name `push`; `splice` names `remove_many`, `remove` and `insert`, and `removeAt` names `remove` (2.2); `length`, `size` and `Count` name `len()`; `ToUpper`, `toUpperCase`, `uppercase`, `uppercased` and `to_uppercase` name `upper()`, and the same for `lower()`; `strip` names `trim()`; `padStart` and `padEnd` name `pad_left` and `pad_right`; `toString` names `String(x)`; `isEmpty` names `is_empty()`; `equals` names `==`; `reduce` names `fold`; `slice`, `take`, `skip` and `reverse` name a slice (2.19); and so on for the names 14.2 lists. A name with no such method is `no-method` or `no-field`.

```kavach
let queue = ["Anna"]
let served = 0
queue.append("Liam")        // error: not-kavach: a list's `append` is `push`: write `queue.push("Liam")`
print(queue.length)         // error: not-kavach: write `queue.len()`
served++                    // error: not-kavach: write `served += 1`
print(queue.iter())         // error: no-method: a list has no method `iter`
```

- When the compiler knows the fix (a typo, a missing `-> Int`, `const` that should be `let`, a missing `try`), the message includes it as an edit: the text to replace, what goes there, and whether it is `safe`. `kavach fix` applies every safe fix at once; a typo's closest name may not be the one meant, so that fix isn't safe.
- A message about a type that doesn't fit ends with what to write, where that is known, with the program's own names: `json.of(todo)` where a `Json` goes, `n ?? ""` or `if let value = n { … }` for a value that may be `none`, `people.sort_by(a => a.age)` for `people.sort((a, b) => a.age - b.age)`.
- A name's "never used" warning isn't shown on a line that has an error: most often the error is why.
- The same messages are shown to people in the friendly form (with the caret under the problem).
- A file with syntax errors gets only those. The later checks would report on code the parser couldn't read: a string left open turns the lines after it into text, so a name or a function length found there would mislead whoever fixes the first error, person or AI.
