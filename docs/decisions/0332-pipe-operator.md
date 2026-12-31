# 0332. The pipe operator `|>`

- **Status:** Accepted (a maintainer, 2026-12-31)
- **Date:** 2026-12-31
- **Changes:** spec [1.8](../spec/01-basics/08-operators.md) and [1.1](../spec/01-basics/01-source-files.md); the pipe row of [decision 0013](0013-core-language-decisions.md)

## Context

Decision 0013 left a pipe out, as method chains and `extend` cover most of it, and noted that it could be added later without breaking code. A maintainer asked for it: the result of one function goes into the next, written in the order the work is done, with no conflict with functions, methods or operators that exist.

## Decision

- **The sign is `|>`.** `|` alone is bitwise or, a union of types, and several patterns of a `match` arm. `|>` was no valid Kavach before, so no program changes its meaning.
- **`x |> f(b)` is the call `f(x, b)`.** The parser writes it as that call, and nothing after the parser knows of it: the checker, both engines and the tools treat it as the call, so no rule about arguments, types, errors, capabilities or secrets needs an exception.
- **The parentheses are always written,** `x |> f()`, so a call looks like a call everywhere, and `x |> f` can't be mistaken for passing `f`.
- **The value goes into the first call after `|>`,** so `x |> f().trim()` reads left to right, as `f(x).trim()`.
- **It binds looser than every operator but `catch`,** and another operator after the call is an error that asks for parentheses.

## Consequences

- There are two ways to write a call. The spec, the examples and the standard library go on using `f(x)` and method chains; `|>` is for passing a value through several functions.
- `kavach fmt` keeps a `|>` as written, and indents a line that starts with one as it does a line that starts with `.`.

## Alternatives considered

- **`|`:** it has three meanings already, and `a | f()` is a valid bitwise or.
- **`x |> f` without parentheses:** shorter, but it makes a name a call, which Kavach does nowhere else, and `x |> make()` would be unclear: `make(x)`, or `make()(x)`.
- **A placeholder for another argument,** `x |> f(1, _)`: a second rule to learn, for what a name does as well. It can be added later.
- **The value into the last call,** `f().trim(x)`: a surprise on every chain that goes on with a method.
- **Letting `x |> f() + 1` mean `(x |> f()) + 1`:** then `|>` would bind looser on its left than on its right.
