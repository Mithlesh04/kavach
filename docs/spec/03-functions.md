# 3. Functions

## 3.1 Declaring functions

```kavach
fn add(a: Int, b: Int) -> Int {
    a + b
}
```

- The last expression is the return value.
- `return` exits early.
- Parameters can't be reassigned, like `const` (1.4). To change a value, copy it: `let total = start`.
- There are no rest parameters (`...args` in JavaScript, `*args` in Python): a function that takes any number of values takes a list, as in Rust, Zig and Haskell. `fn total(prices: [Int])` is called `total([4, 8, 15])`; `total(4, 8, 15)` is a compile error that says to put the values in a list.
- A function is declared at the top of a file, or as a method in a type (2.4). A `fn` inside a function's body is a compile error (`wrong-place`, 13.6) that names the two ways that work: a lambda kept in a name, `const double = (n: Int) => n * 2` (3.3), or the `fn` moved to the top of the file.
- A function with no `->` returns nothing, and a call to it can't be used as a value.
- So a function without `->` must not end with a value. The compiler shows the fix:

```
error: double has no `->`, so it returns nothing, but its last line is a value
  fn double(x: Int) { x * 2 }
                      ^^^^^ this Int would be thrown away
  fix: fn double(x: Int) -> Int { x * 2 }
```

```kavach
fn grade(score: Int) -> String {
    if score < 0 {
        return "invalid"
    }
    if score >= 90 { "A" } else { "B" }
}
```

## 3.2 Named arguments and defaults

Any parameter can be passed by name. Positional arguments come first.

```kavach
fn greet(name: String, greeting: String = "Hello") -> String {
    `{greeting}, {name}!`
}

greet("Anna")                          // "Hello, Anna!"
greet("Anna", greeting: "Bonjour")     // "Bonjour, Anna!"
```

A default may read the parameters before it: `fn area(w: Int, h: Int = w) -> Int` makes `area(3)` a square. A parameter without a default may follow one with a default; a call then passes it by name, or passes every parameter before it: `fn label(prefix: String = "#", n: Int)` is called `label(n: 3)` or `label("No. ", 3)`.

## 3.3 Lambdas

```kavach
const double = x => x * 2
const add = (a, b) => a + b
const log = (msg: String) => {
    debug(msg)
    msg.len()
}
```

Lambda parameter types are inferred from where the lambda is used. They may also be written, in parentheses: `(n: Int) => n * 2`. Where nothing decides one and the body needs it, as in `const f = s => s.len()` that nothing calls, it is a compile error (`type-mismatch`, 13.6) that says to write it. A lambda has no contracts (7): name the function to give it one.

A lambda keeps a **copy** of each outside value it uses, taken when the lambda is created. Changing the variable later doesn't change the lambda, because values are never shared (6.1). To share a changing value, use `Shared<T>` (6.2). It keeps nothing else: a lambda that uses no outside value holds none, so storing it in a `Shared` made beside it makes no cycle.

```kavach
let limit = 10
const over = n => n > limit
limit = 0
over(5)          // false: the lambda still sees 10
```

A lambda can't change an outside variable either. Changing its copy, with `=`, `+=` or a method that changes a value (`push`, `add`, `remove`), lasts only for that call: each call starts again from the copy taken when the lambda was made. The compiler warns, since the change is almost always a mistake, and the same inside `spawn { … }` (9.5):

```kavach
let total = 0
const sums = [1, 2, 3].map(x => {
    total += x       // warning: `total` is a copy inside this lambda
    total
})
// sums is [1, 2, 3], and total is still 0
```

Give the value back instead, or use `Shared<T>` (6.2) when tasks must change the same thing.

A `try` or `fail` inside a lambda belongs to the lambda: it ends that call of the lambda with the error, and the lambda is a function that can fail (3.4). The error never jumps out of the function the lambda was written in, since the lambda may be called long after that function has returned ([decision 0085](../decisions/0085-function-types-with-errors-and-uses.md)). A built-in method given such a lambda passes its error on (5.2):

```kavach
const prices = try orders.map(o => try price(o))    // the first order that fails stops `map`
```

A `return` inside a lambda belongs to the lambda too: it ends that call of the lambda with its value, as in Rust, Swift and JavaScript, and the function the lambda was written in goes on. The `return` gives the lambda's result type, and the last value must fit it as a value fits where it goes: after a `return none`, a last value `x` of type `Int` makes the lambda's result an `Int?` (2.7):

```kavach
const labels = xs.map(x => {
    if x < 0 {
        return "minus"      // this item's label; `map` goes on with the next
    }
    "plus"
})
```

### Dot shorthand

In an argument, an expression starting with `.` is a lambda over one value:

```kavach
orders.filter(.status == Status.Paid)       // same as: orders.filter(o => o.status == Status.Paid)
orders.sum(.amount)                  // same as: orders.sum(o => o.amount)
names.map(.upper())                  // same as: names.map(n => n.upper())
```

## 3.4 Functions are values

```kavach
const op: fn(Int, Int) -> Int = add
const result = op(2, 3)
```

A generic function (2.9) used as a value takes its types from where it is used: `const ints: fn([Int]) -> Int? = first`.

A function type says what its functions can fail with and what they may use, in the order of a signature (3.5): `fn(NewOrder) -> Order ! ApiError uses Db`. Several capabilities go in parentheses, `uses (Net, Db)`, so that a `,` after the type still ends it ([decision 0085](../decisions/0085-function-types-with-errors-and-uses.md)).

- A function that can fail fits only a function type that says so, with an error its own fits (5.2). A function that can't fail fits any.
- Only a function can be called. Calling a value of another type is a compile error, even when it hides a function of the same name: `const x = 5`, then `x(1)`, says "`x` is an `Int`, not a function, so it can't be called".
- A function value takes its arguments by position only: its type has no parameter names, so `op(a: 2, b: 3)` is an `arguments` compile error.
- Calling a function value that can fail is a call that can fail: handle it with `try`, `catch` or `match` (chapter 5).
- A function type written as a return type takes the `!` and `uses` after it, as the type is read first: `fn maker() -> fn(Int) -> Int uses Clock` returns a function that may use `Clock`, and lists nothing for `maker`. Brackets put them on the function itself: `fn maker() -> (fn(Int) -> Int) uses Clock`. When a `pub` function must list a capability its return type took this way, the compile error says so and shows the brackets.
- The error can be a type parameter, so generic code keeps the error type of the function it is given, and a `match` on it stays exhaustive.
- With `uses`, a function value may use only what its type lists. Without it, the type sets no limit. `uses ()` lists nothing: such a function value may use no capability at all, not even the package's defaults (8.1), so a contract may call it (7.5). Either way, the code that makes the value, by naming a function or writing a lambda, must have what the function uses (8.1). The limit holds inside other types too: a `[fn() uses ()]` takes only functions that use nothing, a parameter's limit is compared the other way, and a type argument's limit must be the same, so a `Box<fn() uses ()>` is not a `Box<fn()>` ([type rules](../architecture/type-rules.md)).

```kavach
type ApiError = OutOfStock(item: String) | Bad(reason: String)

fn create(o: NewOrder) -> Order ! ApiError uses Db { … }

fn route<P, R, E>(input: P, handler: fn(P) -> R ! E) -> R ! E {
    try handler(input)
}

const strict: fn(NewOrder) -> Order = create               // error: `create` can fail with `ApiError`
const loose: fn(NewOrder) -> Order ! ApiError uses Fs = create   // error: `create` uses `Db`, and this type allows only `Fs`
const order = route(new_order, create) catch e => match e {
    ApiError.OutOfStock(item) => …,
    ApiError.Bad(reason) => …,
}
```

A record field holding a function is called like a method: with `type Handler { on: fn(Int) -> Int }`, both `h.on(x)` and `(h.on)(x)` call the field's function. A method of the same name on the type wins over the field.

**Functions of different types together.** A dict holds one type of value, so `{"add": (a: Int, b: Int) => a + b, "greet": (name: String) => "Hello " + name}` is a compile error that says where such functions go:

- When the names are fixed, put the functions in a **record**: each field keeps its own function type, so each call is checked.
- When the names come from data (routes, commands), use a **dict of a union** of their shapes, and `match` to call each in its own way.

```kavach
type Ops {
    add: fn(Int, Int) -> Int
    greet: fn(String) -> String
}

const ops = Ops(add: (a, b) => a + b, greet: name => "Hello " + name)
print(ops.add(2, 3))          // 5
print(ops.greet("Anna"))      // Hello Anna

type Op = Binary(f: fn(Int, Int) -> Int) | Unary(f: fn(String) -> String)

const table: {String: Op} = {
    "add": Op.Binary(f: (a, b) => a + b),
    "greet": Op.Unary(f: name => "Hello " + name),
}
for (name, op) in table {
    const shown = match op {
        Op.Binary(f) => `{f(10, 4)}`,
        Op.Unary(f) => f("Liam"),
    }
    print(`{name}: {shown}`)  // add: 14, then greet: Hello Liam
}
```

## 3.5 The full signature

Every part after the parameters is optional, but when present, the order is always the same:

```kavach
pub fn transfer(from: Account, to: Account, amount: Decimal)   // name and parameters
    -> (Account, Account)                                      // return type
    ! TransferError                                            // errors it can return (chapter 5)
    uses Payments                                              // capabilities it needs (chapter 8)
    require amount > 0                                         // contracts (chapter 7)
    ensure result.0.balance == from.balance - amount
    example transfer(alice, bob, 10).1.balance == bob.balance + 10   // examples (7.6)
{
    …
}
```

Reading only the signature tells you what a function takes, returns, can fail with, can touch, promises, and how it behaves on a real input. That is what people review when AI writes the body.

## 3.6 Visibility

Functions, types and fields are private to their module unless marked `pub` (chapter 10).

## 3.7 Using results

A call that returns a value must use it. To throw a value away on purpose, write `const _ =`:

```kavach
add(1, 2)              // error: the result of add is unused
const _ = add(1, 2)      // fine: clearly on purpose
print("done")          // fine: print returns nothing
```

A forgotten result is a common bug, for example making an updated copy with `order with { … }` and never using it. Errors are stricter still: they must be handled (chapter 5).

The exceptions are methods called for the change they make, whose result is an extra: `Shared.update` (6.2), and a list's `pop`, `remove` and `remove_many`. [14.2](14-standard-library/02-built-in-methods.md#142-methods-of-built-in-types) lists them:

```kavach
queue.remove(0)                  // fine: the item is gone, and nobody needs it
counter.update(n => n + 1)       // fine: the new value isn't needed
names.filter(n => n != "Liam")   // error: the result is unused, and `names` didn't change
```

## 3.8 Recursion

Functions may call themselves. Tail calls are **not** guaranteed to be optimized, so very deep recursion can run out of stack. That is a panic (5.6) with a clear message, never memory corruption. For long loops, use `for` or `while`. The same panic ends work on a value nested too deeply for the stack: printing, comparing, hashing or copying it, and writing it as JSON (2.12).

## 3.9 inout parameters

A parameter marked `inout` lets a function change the caller's variable ([decision 0038](../decisions/0038-inout-parameters.md)):

```kavach
fn bump(inout n: Int) {
    n += 1
}

fn swap(inout a: Int, inout b: Int) {
    const t = a
    a = b
    b = t
}

let count = 0
bump(count)                    // count is now 1
let x = 1
let y = 2
swap(x, y)                     // x is 2, y is 1
```

- Inside the function, an `inout` parameter is a variable: it can be assigned and changed (`n += 1`, `items.push(4)`).
- The words before a parameter's name come in one order, `inout` first: `fn renew(inout secret token: String)` (8.7). `secret inout token`, and a word after the colon (`token: secret String`), are compile errors that show the right form.
- The argument is a place the caller could assign to: a `let` variable, or a field or list item of one (`bump(user.age)`, `bump(scores[0])`), but not a tuple's field (`bump(pair.0)`), a compile error (`arguments`, 13.6). A `const`, a value or a call is a compile error. So is a dict's entry (`bump(ages[k])`): it may be missing, and reading it gives an optional (2.2), so there is no place to give the value back to. Change the dict itself: `ages[k] = (ages[k] ?? 0) + 1`.
- When the function returns, the parameter's last value goes back to that place. Nothing is shared while the function runs: it changes its own copy, so no other name sees half a change. When the function fails (chapter 5), the place keeps its old value. Keeping it costs a copy of a list or map the function changes; a call written with `try` makes none, as `try` leaves the function and nothing reads the old value after it. Nor does one whose `catch` handler always leaves the function (`add(xs, n) catch _ => return none`) and doesn't read the place, unless the place is an `inout` parameter of the function itself and the handler can `return`.
- The same variable can't be given twice in one call when one of them is `inout` (`swap(x, x)`, or `bump(x)` beside another argument naming `x`): that would be two names for one value, and is a compile error. So `swap(xs[i], xs[j])` is refused too: write `xs.swap(i, j)` (2.2) or `(xs[i], xs[j]) = (xs[j], xs[i])` (1.14), and the error says so.
- **The variable must hold whatever comes back.** The function may put any value of the parameter's type in it. So a variable of a narrower type is a compile error, though its value would fit on the way in: a range given to an `inout` `Int` (2.1), a `String<max: 4>`, a `[Int]<len: 2>` or another type with numbers (2.9) given to the type without them, an `Int` given to an `inout` `Int?`, a record given to an `inout` interface:

  ```kavach
  fn sign(inout note: String) {
      note += ", Anna"
  }

  let code: String<max: 4> = "tea"
  sign(code)                     // error: `code` may not hold what comes back
  let copy: String = code        // give a copy instead, and take back what fits
  sign(copy)
  ```

- An `inout` parameter is itself a place: a function can pass it on as `inout` to another call, a recursive one too, and every change reaches the first caller's variable:

  ```kavach
  fn count_down(n: Int, inout total: Int) {
      if n == 0 {
          return
      }
      total += n
      count_down(n - 1, total)
  }

  let total = 0
  count_down(4, total)           // total is now 10
  ```

- A lambda can't change an outside variable, an `inout` parameter included: it keeps a copy (3.3), so a change inside it doesn't reach the outside, and the compiler warns. Have the lambda give back a value (`total += items.sum(x => x)`), or use `Shared<T>` (6.2).
- A function with `inout` parameters can't be used as a function value (3.4). So a lambda, which is one, can't have `inout` parameters: give the function a name.
- An interface method can have `inout` parameters. Each type that implements it marks the same parameters `inout` (2.8), so a call through an interface value (2.15) changes the caller's variable too.
- A method can take `self` as `inout`: `fn add(inout self, x: Int)`, called as `cart.add(3)`, changes the value it is called on, by these same rules (2.5).

## 3.10 The order things are worked out in

Everything is worked out once, left to right, as it is written. So code that prints, reads a file or draws a random number does it in the order it reads, the same in the interpreter and in native code.

```kavach
fn say(n: Int) -> Int {
    print(n)
    n
}

fn add(a: Int, b: Int) -> Int {
    a + b
}

const a = say(1).wrapping_add(say(2))     // prints 1, then 2
const b = add(say(3), say(4))             // prints 3, then 4
const c = say(5) + say(6)                 // prints 5, then 6
const p = Point(y: say(7), x: say(8))     // prints 7, then 8
```

- **A method call:** the value it is called on first, then its arguments, left to right. This holds for every method: a number's, a text's, a list's, a program's own, and an operator a type implements (2.16), which is a call of its method.
- **A function call:** its arguments left to right, as written, named ones too, in whatever order the parameters are declared. Defaults (3.2) are worked out after the arguments written, in the parameters' order. A function worked out from an expression comes before its arguments: in `handler_for(kind)(job)`, `handler_for(kind)`, then `job`.
- **An operator:** its left operand before its right. `and`, `or` and `??` work out the right one only when it is needed. A chain of comparisons works out each operand once (1.8).
- **Indexing and slicing:** the value before its key, `xs` before `k` in `xs[k]`; a slice's parts after the value (2.19).
- **Values written out:** a record's fields, an anonymous record's (2.14), the items of a list or tuple, a dict's keys and values (each key before its value), and a text template's parts, in the order written.
- **Assignment:** `place = value` works out the place's keys first, left to right, then the value, then sets the place: `grid[row()][col()] = next()` calls `row`, `col`, then `next`. `place op= value` reads the place, works out the value, then sets the same place: each key is worked out once, though `place` is both read and set. A method that changes its value in place (2.2) works out the place's keys once, before its arguments: `rows[pick()].push(say(1))` calls `pick`, then `say`. The place itself is read only then, so a key out of range panics after the value or the arguments are worked out.
- **Tuple assignment** is the one exception to the order: its whole right side first, then each place, left to right (1.14).
- **An `inout` argument** (3.9) is a place like any other: its keys are worked out once, with the call's other arguments, in the order written. Its value goes back after the call to the place those keys named, and they are not worked out again. So `bump(xs[pick()])` calls `pick` once, and `grow(grid[say(1)][say(0)], say(37))` prints 1, 0, then 37.
- `spawn` works out a call's receiver and arguments the same way, before the task starts (9.1).

## 3.11 Hooks

A function marked `hook` is a **hook**: a function that keeps something for the place it is called from, such as a UI component's state. The compiler gives each place a hook is called a stable id, and checks that the call runs every time the code around it runs. These are React's rules of hooks, checked when the program is compiled ([decision 0161](../decisions/0161-hooks-marked-and-checked.md)).

```kavach
hook fn use_label(name: String) -> String {
    `{name}#{site_id()}`
}

fn render(big: Bool) -> [String] {
    const title = use_label("title")       // fine: runs every time `render` runs
    let items = [title]
    if big {
        items.push(use_label("extra"))     // error: `use_label` is a hook, so it can't be called inside `if`
    }
    items
}
```

- `hook` goes before `fn`, after `pub`: `pub hook fn use_state<T>(first: T) -> Shared<T>`. It is a keyword only there (1.6). Only a top-level function can be marked `hook`, and `main` can't be one, as nothing in the program calls it.
- **Where a hook is called.** Any function, test or top-level code may call a hook in its own straight-line code. A call with a key may be in more places (below). A call inside an `if` or `if let` branch, a `match` arm, a `?.` call (`row?.label(use_id())` skips its arguments when `row` is `none`), a `for` or `while` loop (a `while`'s condition too), a lambda or a `spawn` is a compile error; an `if` or `for` item in a list literal (2.2) counts as an `if` branch or a `for` loop, with a help line that says where to call it instead. An `if`'s condition, a `match`'s value and a `for`'s list run once each, so a hook may be called there. A contract, an `example` and a parameter's default can't call a hook either: call it in the body.
- **Calls that run only sometimes, without `if`.** Three more places are compile errors, as a call there may be skipped: after an early `return`, `try` or `fail` in the same function (each can leave the function before the call), on the right of `and`, `or` or `??`, and inside a `catch` handler.

```kavach
fn render(name: String?) -> String {
    const shown = name ?? use_label("anonymous")   // error: on the right of `??`
    const title = use_label("title")               // fine: before any `return`
    if shown == "" {
        return title
    }
    use_label(shown)                               // error: after an early `return`
}
```

- **A function that calls a hook is a hook.** It needs no `hook` mark: calling one makes it a hook, so its own callers follow these rules and it gets an id at each place it is called, as a marked hook does. `main` is the exception: it isn't a hook, as nothing calls it.

```kavach
fn header() -> String {                   // calls a hook, so it is one
    use_label("title")
}

fn main() {
    for n in 0..2 {
        print(header())                   // error: `header` is a hook, so it can't be called inside a loop
    }
}
```

- **A method that calls a hook is a hook** too, without the word: `hook fn` in a type is a compile error (`wrong-place`, 13.6) (a maintainer, 2026-12-06), as a function is: each place it is called, `row.label()` or `Row.blank()`, gets its own id, and the place follows the rules above. A call with a key may be in more places, as for a function: `row.label(key: row.name)`. A call with `?.` is skipped when the value is `none`, so a hook's call there needs a key.

```kavach
type Row {
    name: String

    fn label(self) -> String {               // calls a hook, so it is one
        use_label(self.name)
    }
}

fn main() {
    for row in [Row(name: "a"), Row(name: "b")] {
        print(row.label())                   // error: `label` is a hook, so it can't be called inside a loop
        print(row.label(key: row.name))      // fine: each key has its own id
    }
}
```

- **A method that implements an interface can't call a hook.** Its call may not name it: a call through an interface value (2.15) or a type parameter's bound (2.9), and the calls the language makes itself (`drop`, `display` in a template, `compare` while sorting, an operator), can't tell which method runs, so they couldn't give it an id. So a method that implements an interface's method or a capability's (2.8, 2.16, 6.1, 8.2) and calls a hook is a compile error.

- **A hook isn't a function value.** `const f = use_label` is a compile error, as for a function with `inout` parameters (3.9), since a value could be called in a loop.
- **`site_id()`** gives the id of the call running the hook, an `Int`. It is a prelude function (10.2) that only a hook's own body may call, not a lambda or `spawn` inside it. To use the id in a lambda, keep it in a `const` first.
- **The ids.** The compiler numbers the places where hooks are called, 1, 2, 3 and on, in the order they are written in the program. With one hook's call inside another's argument, the argument's comes first, as it runs first (3.10): in `use_box(use_label("a"))`, `use_label` is 1 and `use_box` 2. A hook called from code that isn't a hook has its call's number as its id. A hook called from another hook, whose id is `outer`, has `outer * 1_000_003 + n`, where `n` is its call's number, wrapping as `wrapping_mul` and `wrapping_add` do (5.6). So a hook inside a hook has a different id for each place the outer hook is called from. A call through the hook's module, `ui.use_label("a")`, is a place like a plain call (10.2). The same program gives the same ids on every run, in the interpreter and in native code.

```kavach
hook fn use_pair() -> (String, String) {
    (use_label("a"), use_label("b"))       // two places, so two ids
}

fn main() {
    const (first, second) = use_pair()
    print(first == second)                 // false
}
```

- **Keys.** A hook called once per item takes a key, written as its call's last argument: `use_label(item, key: item.id)`. The key is an `Int` or a `String`; any other type is a compile error. Each key gets its own id at its place, so a call with a key may also be inside a loop, an `if` or `if let` branch or a `match` arm, after an early `return`, `try` or `fail`, on the right of `and`, `or` or `??`, and in a `catch` handler: a call that is skipped or runs again can't take another key's id. A lambda, a `spawn`, a contract, an `example` and a parameter's default still can't call a hook, with a key or without.
- **`key:` is only for a hook's call.** On a call of any other function it is a compile error, so a hook can't have a parameter named `key`. The key is worked out last, after the call's other arguments, as it is written last.
- **A key's id.** A call with a key has the id with the same 64 bits as `(Bytes.of<Int>(id) + k).xxhash64()` (XXH64 with seed 0, 2.13), where `id` is the id the call would have without a key and `k` is the key's bytes: `Bytes.of<Int>(key)`, 8 bytes little-endian, for an `Int`, and `key.bytes()`, its UTF-8, for a `String`. So two calls at one place with the same key have the same id and share what is kept for it, and different keys have different ids, unless their hashes happen to be equal, which is rare. A hook called from a hook with a key combines its number with that id, as above.

```kavach
fn main() {
    for name in ["a", "b", "a"] {
        print(use_label(name, key: name))  // the first and last lines show the same id
    }
}
```

## 3.12 Provided values

`provide Name = value { … }` gives a value to all the code its block runs, however deep in its calls. A function called inside reads it with `Name.current()`, so the value doesn't have to be passed down as an argument through every call between. React's context, a request's id, the locale and a UI theme are such values ([decision 0162](../decisions/0162-provided-values.md)).

```kavach
type Theme {
    dark: Bool
}

fn label(text: String) -> String {
    const theme = Theme.current() ?? Theme(dark: false)
    if theme.dark { `[{text}]` } else { text }
}

fn page() -> String {
    label("home")
}

fn main() {
    print(page())                          // home
    provide Theme = Theme(dark: true) {
        print(page())                      // [home]
    }
    print(page())                          // home: the value ends with its block
}
```

- **`Name` is a type** the program declares: a record, a union or a distinct type (2.21), without type parameters. The value must be of that type. A type gives one value at a time, so two values that hold text need two types: `type RequestId = distinct String` and `type Locale = distinct String`. A built-in type, an alias or a type with parameters is a compile error. Code that can't name the type can't provide or read it, so a package that doesn't make the type `pub` keeps the value to itself.
- **`Name.current()`** gives a `Name?`: the value of the innermost `provide Name` block running around the call, or `none` when nothing provides one. The code that reads it decides what a missing value means, usually with `??` (2.7). It takes no arguments. A type that has its own `current` function can't be provided.
- **The block** is a plain block, as in 4.8: `try`, `return`, `break` and `continue` act as they would without it, and the expression's value is the block's value. `value` is worked out once, before the block starts.
- **The value ends with its block**, however the block ends: by its value, an error, a `return`, a `break` or a panic. Code that runs after the block doesn't see it.
- **Nesting.** An inner `provide` of the same type hides the outer one until the inner block ends. Values of different types don't affect each other.
- **Lambdas** read the value provided where they are called, not where they were made.
- **Tasks.** A task keeps the values provided where it was spawned, as they were at the spawn, even after the block ends. It has its own copies of them, as of any value it is given (9.5). A value a task provides is seen only by that task and the tasks it spawns.
- Generated tests and `example`s (11.2, 7.4) call a function with nothing provided. A `test` block can provide values, as any code can.
- `provide` is a keyword only at the start of an expression, before a type's name and `=` (1.6).

```kavach
type RequestId = distinct String

fn handle(job: String) -> String {
    const id = RequestId.current() ?? RequestId("-")
    `[{id.value}] {job}`
}

fn main() {
    const a = provide RequestId = RequestId("a1") {
        spawn handle("load")
    }
    const b = provide RequestId = RequestId("b2") {
        spawn handle("save")
    }
    print(a.wait() catch "failed")         // [a1] load
    print(b.wait() catch "failed")         // [b2] save
    print(handle("idle"))                  // [-] idle
}
```

## 3.13 No limit on parameters and arguments

A function may have any number of parameters, and a call may pass any number of arguments (a maintainer, 2026-12-08, [decision 0189](../decisions/0189-usage-test-corpus.md)). The language sets no maximum.

```kavach
fn sum_nine(a: Int, b: Int, c: Int, d: Int, e: Int, f: Int, g: Int, h: Int, i: Int) -> Int {
    a + b + c + d + e + f + g + h + i
}
print(sum_nine(1, 2, 3, 4, 5, 6, 7, 8, 9))     // 45
```

How deep calls may go is the stack's size: going past it is a panic that names the function (3.8, 5.6), never a crash.

## Open questions

- **For a maintainer's review: the order of 3.10.** Left to right as written was chosen under the standing rule to take the recommended option, as Java, C#, JavaScript and Go do. In particular, `place = value` works out the place's keys before the value, while a tuple assignment (1.14) keeps its right side first, as Python does for both.
- **Hook ids after an edit (3.11).** Ids follow the order of the calls, so an added call changes the ids of the calls after it, and state kept by id doesn't reliably survive `--hot` (10.5).
- **Provided values left out (3.12):** a type with type parameters (`provide Slot<Int> = …`); a type named through its module (`provide ui.Theme`, `ui.Theme.current()`), which needs `use ui.{Theme}` first; a clause that makes a missing value a compile error, which every function between the block and the read would have to carry.
- **Agents and provided values (3.12).** Whether the handlers of an agent started inside a `provide` block (8.3) see its values is not decided.

Decisions are recorded in [0013](../decisions/0013-core-language-decisions.md).
