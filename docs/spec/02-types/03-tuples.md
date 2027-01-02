# 2.3 Tuples

```kavach
const pair = (200, "OK")
const (code, message) = pair
```

A tuple has two items or more, with no upper limit. There is no tuple of one item: `(x)` is `x` in parentheses, `(x,)` is a compile error, and `()` is nothing.

```kavach
const one = (5)              // an Int, not a tuple
const bad = (5,)             // error: a tuple holds two items or more
const four = (1, "a", true, 2.5)
```

A tuple's field is read by its place, counted from 0, with a whole number written after the `.`: `pair.0` is `200`. A tuple inside a tuple is read the same way: with `const p = (1, (2, 3))`, `p.1.0` is `2`. On a `let` it is a place, so `pair.0 = 404` sets it. An `inout` parameter (3.9) takes a whole variable instead, not a tuple's field.

Use tuples for short-lived groupings. If a tuple is passed around, make it a record.
