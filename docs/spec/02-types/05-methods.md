# 2.5 Methods

Methods are declared inside the type body. `self` is the value the method is called on.

```kavach
type Rect {
    width: Float
    height: Float

    fn area(self) -> Float {
        self.width * self.height
    }

    /// A function without `self` is called on the type: Rect.square(2.0)
    fn square(size: Float) -> Rect {
        Rect(width: size, height: size)
    }
}
```

**Only a method has `self`.** Reading `self` in a function that doesn't take it as its first parameter is a compile error: `` `area` has no `self` ``.

**`self` can't change, unless the method says so.** In a method that takes `self`, it is the caller's value, as a parameter is (3.1), so assigning `self.count`, calling `self.items.push(x)` or another method that changes its value in place (2.2), or passing a part of `self` as `inout` (3.9) is a compile error. Its message says how to change it: mark the method `inout self`, or return a changed copy, with `with` (2.4) or from a copy in a `let`.

```kavach
type Stack {
    items: [Int] = []

    fn pushed(self, x: Int) -> Stack {
        let out = self
        out.items.push(x)          // `self.items.push(x)` is an error here
        out
    }
}

let s = Stack()
s = s.pushed(1)                    // [1]
```

**A method marked `inout self` changes the value it is called on** ([decision 0316](../../decisions/0316-methods-that-change-self.md)). `self` comes in as an `inout` parameter does (3.9): inside, it is a variable, and when the method returns its last value goes back to the place the method was called on.

```kavach
type Cart {
    items: [Int] = []

    fn add(inout self, x: Int) {
        self.items.push(x)
    }
}

let cart = Cart()
cart.add(3)                        // cart.items is [3]
let copy = cart
copy.add(4)                        // copy.items is [3, 4]; cart.items is still [3] (6.1)
```

- **It is called on a place**, as an `inout` argument is: a `let` variable, a field or list item of one (`shop.cart.add(3)`, `carts[0].add(3)`), an `inout` parameter, or `self` in another `inout self` method. A `const`, a parameter, a value a call gives, a dict's entry and a tuple's field are compile errors (`` `cart` is a `const`, so `add` can't change it: declare it with `let` ``).
- **The rest of 3.9 holds:** when the method fails, the place keeps its old value; the place's variable can't also be an argument of the call (`a.merge(a)`); the method isn't a function value; an `ensure` sees the new `self` (7.2). A call through `?.` (`cart?.add(3)`) is a compile error, as `?.push` is (2.7). A spawned call (`spawn cart.add(3)`) changes the task's own copy (9.1).
- **Not in interfaces yet.** An interface method can't take `inout self`, and an `inout self` method can't be the one that fulfils an interface's method (2.8): both are compile errors (Open questions).

Use `extend` to add methods to a union, to a record, also in the module that declares it, or to a type from another module:

```kavach
extend String {
    fn shout(self) -> String { self.upper() + "!" }
}
```

To extend a generic type, name its parameters after `extend`, as a generic function does: `extend<S> App<S>`. Each name stands for the type's own parameter in its place, so a type's many methods can be spread over files. A name that isn't one of the type's parameters is an error.

```kavach
// app.kav
use routes                  // whoever has an `App` has the methods of routes.kav too (below)

pub type App<S> {
    pub state: S
    pub routes: Int = 0
}

// routes.kav
use app.{App}

extend<S> App<S> {
    pub fn route(self) -> App<S> {
        self with { routes: self.routes + 1 }
    }

    pub fn state_of(self) -> S {
        self.state
    }
}
```

Lists, dicts, sets and rings take methods too. Name each item type after `extend`, as `extend<T> [T]`, `extend<K, V> {K: V}`, `extend<T> Set<T>` or `extend<T> Ring<T>`; the methods then work for every item type, and `T` is the item type of the one called on. A range has a list's added methods, as it has a list's own (2.2).

```kavach
extend<T> [T] {
    fn second(self) -> T? {
        if self.len() > 1 { self[1] } else { none }
    }
}

extend<K, V> {K: V} {
    fn has_all(self, keys: [K]) -> Bool {
        keys.all((k) => self.contains_key(k))
    }
}

const s = [10, 20, 30].second()                  // 20
const ok = {"a": 1, "b": 2}.has_all(["a", "z"])  // false
```

- An item type written out, as `extend [Int]`, is an error: the methods are for every list.
- A method with the name of one the collection already has (`len`, `push`, …) is an error, so `xs.len()` always means the same.
- Methods are added, never changed or taken away. A name the type already has, from its own body, another `extend` or the language (`upper` of a `String`), is a compile error (`duplicate`, 13.6), wherever the two are written.
- **To call a method another module adds, use that module** ([decision 0284](../../decisions/0284-added-methods-need-their-module.md)). Say `words.kav` adds `shout` to `String`. A file that writes `"hi".shout()` needs `use words`, or a `use` of a name in it. Without it, the call is a `no-method` error that names the module. Any `use` of a package brings the methods of all its modules.
- **The one exception: the type's own file uses that module.** Then the methods go with the type, and other files need no `use` for them. `app.kav` above says `use routes`, so a file with only `use app` can call `app.App(state: 1).route()`. A library can so spread one type's methods over several files, and its users needn't know.
