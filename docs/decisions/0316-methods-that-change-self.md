# 0316. Methods that change `self`: `inout self`

- **Status:** Accepted (a maintainer, 2026-12-23)
- **Date:** 2026-12-23

## Context

A method can't change `self` today (spec 2.5). A method that adds an item makes a copy, changes it and returns it, and every caller writes the result back:

```kavach
fn add(self, x: Int) -> Cart {
    let out = self
    out.items.push(x)
    out
}

cart = cart.add(3)
```

This is long, and easy to get wrong: `cart.add(3)` alone compiles and does nothing. A maintainer asked for methods that change `self` as an item of its own (2026-12-16).

Two rules must stay true:

- A value never changes for another holder: a copy is its own (spec 6.1).
- A function changes only what its signature says it changes. `inout` parameters (3.9, [decision 0038](0038-inout-parameters.md)) already do this for arguments: the value is copied in, the function changes its copy, and the last value goes back to the caller's place when the call returns.

## Decision

**A method whose first parameter is `inout self` changes the value it is called on, by the rules of an `inout` parameter (spec 2.5, 3.9).**

```kavach
type Cart {
    items: [Int] = []

    fn add(inout self, x: Int) {
        self.items.push(x)
    }
}

let cart = Cart()
cart.add(3)                  // cart.items is [3]
```

1. **Inside the method, `self` is a variable.** Its fields can be set, its lists pushed onto, and it can be passed on as `inout`, or call another `inout self` method.
2. **The receiver is a place, as an `inout` argument is.** A `let` variable, a field or list item of one (`shop.cart.add(3)`, `carts[0].add(3)`), or an `inout` parameter. A `const`, a parameter, a value a call gives, a dict's entry and a tuple's field are compile errors, with the messages 3.9 already gives.
3. **Copies stay apart.** `let b = a` then `b.add(1)` changes only `b`. Nothing is shared while the method runs.
4. **A method that doesn't say `inout self` still can't change `self`.** The error now says how: mark the method `inout self`, or return a changed copy.
5. **The rest of 3.9 holds as written:** when the method fails, the receiver keeps its old value; the receiver's variable can't also be an argument of the call (`a.merge(a)`); the receiver's variable must hold what comes back; such a method isn't a function value; `x?.add(3)` is refused, as `x?.push(3)` is (2.7); an `ensure` sees the new `self` (7.2).
6. **Tasks:** `spawn cart.add(3)` changes the task's own copy, as an `inout` argument does (9.1). `.timeout` on such a call is refused (9.6).
7. **Interfaces: not yet.** An interface method can't take `inout self`, and an `inout self` method doesn't fulfil an interface's method. A call through an interface value would have to give the new value back into the interface value: that is left open (spec 2's open questions).
8. **Native code** treats `self` as one more `inout` parameter: the method returns its last value, and the caller stores it (decision 0038). No pointers, and nothing changes in the backends.

## Consequences

- `cart.add(3)` reads as it does in Swift, Rust or Python, and the signature still shows every change.
- Nothing new to learn: `inout` means the same for `self` as for any parameter.
- Methods that return a changed copy keep working. The two forms can live side by side.
- The checker, the interpreter and lowering treat the receiver as one more `inout` argument.

## Alternatives considered

- **`mutating fn add(self, …)`** (Swift): the same meaning (Swift's `mutating` is `inout self`), but a second keyword for what `inout` already says.
- **`&mut self` or `mut self`** (Rust, Mojo's later spelling): reads like a reference or a borrow, and Kavach has neither in safe code. `mut` is no Kavach word.
- **Found from the body:** any method that changes `self` changes the caller's value. The signature wouldn't show it, a `const` receiver's error would point far from its cause, and an interface couldn't say what its methods do.
- **C#'s struct methods:** a method may always change `this`, and a read-only receiver silently changes a hidden copy. Changes that are silently lost are what 6.1 rules out.
- **Kotlin and Java:** objects are references, so a method changes every holder. That is the sharing 6.1 rules out.
- **Keep returning a copy:** no new rule, but `cart.add(3)` alone does nothing, and every caller repeats `cart = …`.
