# 2. Types: streams

Conformance tests for section 2.22 of the spec: items read one at a time, their methods and slices. Part of the [02-types](README.md) list; format: [../README.md](../README.md)

| Spec | Test | Rule | Expects |
|---|---|---|---|
| 2.22 | [a-stream-reads-each-item-through-every-step.kav](a-stream-reads-each-item-through-every-step.kav) | Each item of a stream goes through every step before the next is read; on a list, each step runs over the whole list first. | runs |
| 2.22 | [a-list-a-range-or-a-receiver-is-a-stream.kav](a-list-a-range-or-a-receiver-is-a-stream.kav) | A list, a range or a channel's receiver can be given where a stream is expected, and is read item by item. | runs |
| 2.22 | [a-stream-method-stops-at-its-answer.kav](a-stream-method-stops-at-its-answer.kav) | A method that has its answer stops reading a stream. | runs |
| 2.22 | [to-list-keeps-a-streams-items.kav](to-list-keeps-a-streams-items.kav) | `to_list()` reads a stream to its end and keeps its items in a list. | runs |
| 2.22 | [a-stream-is-read-once.kav](a-stream-is-read-once.kav) | Reading a stream a second time is a compile error that says to keep it with `.to_list()`. | compile error |
| 2.22 | [a-stream-given-away-is-read.kav](a-stream-given-away-is-read.kav) | Giving a stream to a variable or a parameter gives it away. | compile error |
| 2.22 | [a-stream-read-in-each-arm-is-read-once.kav](a-stream-read-in-each-arm-is-read-once.kav) | Reading a stream in each arm of an `if` reads it once. | runs |
| 2.22 | [a-stream-read-in-a-loop-is-an-error.kav](a-stream-read-in-a-loop-is-an-error.kav) | Reading a stream in a loop that comes round again is a compile error. | compile error |
| 2.22 | [a-stream-is-not-a-list.kav](a-stream-is-not-a-list.kav) | A stream given where a list is expected is a compile error that says to write `.to_list()`. | compile error |
| 2.22 | [a-stream-has-no-method-that-needs-every-item.kav](a-stream-has-no-method-that-needs-every-item.kav) | A list method that needs every item, as `sort`, is a compile error on a stream that says to write `.to_list()` first. | compile error |
| 2.22 | [a-stream-in-a-list-or-a-lambda-is-an-error.kav](a-stream-in-a-list-or-a-lambda-is-an-error.kav) | A list, dict, set or tuple can't hold a stream, and a lambda or a task can't use one, for now. | compile error |
| 2.22 | [find-index-on-a-stream-gives-the-place.kav](find-index-on-a-stream-gives-the-place.kav) | `find_index` on a stream gives the place of its first match, counted from 0, or `none` when nothing matches. | runs |
| 2.22 | [a-failed-read-goes-to-the-statements-try.kav](a-failed-read-goes-to-the-statements-try.kav) | A stream opened and read in one statement sends a failed read to the `try` on the call that opened it. | runs |
| 2.22 | [a-failed-read-goes-to-the-statements-catch.kav](a-failed-read-goes-to-the-statements-catch.kav) | A stream opened and read in one statement sends a failed open or read to the `catch` on the call that opened it. | runs |
| 2.22, 4.3 | [a-failed-read-goes-to-a-match-on-ok-and-err.kav](a-failed-read-goes-to-a-match-on-ok-and-err.kav) | A failed read of a stream opened and read in the value of a `match` with `ok` and `err` goes to its `err` arm. | runs |
| 2.22 | [a-failed-read-goes-to-a-for-header-with-steps.kav](a-failed-read-goes-to-a-for-header-with-steps.kav) | A `for` header with `try` around a chain of steps that opens a stream takes its failed read. | runs |
| 2.22 | [json-items-broken-text-goes-to-the-statements-catch.kav](json-items-broken-text-goes-to-the-statements-catch.kav) | Broken JSON in a `json.items` stream read in the statement that makes it goes to that statement's `catch`. | runs |
| 2.22 | [flat-map-and-enumerate-step-a-stream.kav](flat-map-and-enumerate-step-a-stream.kav) | `flat_map` and `enumerate` are steps of a stream, item by item, and stop with the method's answer. | runs |
| 2.22 | [contains-and-index-of-read-a-stream-to-the-answer.kav](contains-and-index-of-read-a-stream-to-the-answer.kav) | `contains` and `index_of` read a stream until they find an equal item. | runs |
| 2.22 | [a-step-kept-in-a-value-is-read-later.kav](a-step-kept-in-a-value-is-read-later.kav) | Steps kept in a value, given or returned, still run item by item when the stream is read. | runs |
| 2.22 | [an-endless-range-is-not-a-stream.kav](an-endless-range-is-not-a-stream.kav) | A range that never ends is not a stream, for now. | compile error |
| 2.22 | [printing-comparing-or-indexing-a-stream-is-an-error.kav](printing-comparing-or-indexing-a-stream-is-an-error.kav) | Printing a stream, `==` on one and `s[i]` are compile errors that say to write `.to_list()`. | compile error |
| 2.22, 2.19 | [a-slice-of-a-stream-stops-reading-at-its-end.kav](a-slice-of-a-stream-stops-reading-at-its-end.kav) | `s[a:b:step]` on a stream gives a new stream, and its end reads no further item, before or after other steps, and after a `flat_map`. | runs |
| 2.22 | [a-stream-kept-with-any-steps-is-read-item-by-item.kav](a-stream-kept-with-any-steps-is-read-item-by-item.kav) | `enumerate`, `flat_map` and a slice kept in a value or given to a function run item by item when the stream is read. | runs |
| 2.22, 2.19 | [a-slice-of-a-stream-cant-count-from-its-end.kav](a-slice-of-a-stream-cant-count-from-its-end.kav) | `#k`, a negative step and a step of 0 in a slice of a stream are compile errors. | compile error |
| 2.22 | [a-stream-slice-step-below-one-panics.kav](a-stream-slice-step-below-one-panics.kav) | A step of a stream's slice worked out as less than 1 panics, whatever the stream reads. | panic |
| 2.22 | [a-list-where-an-optional-stream-is-expected-is-a-stream.kav](a-list-where-an-optional-stream-is-expected-is-a-stream.kav) | A list, a range or a receiver given where an optional stream is expected (a field `Stream<T>?`) is a present stream, read item by item, as one given where a stream is expected is. | runs |
| 2.22, 2.1 | [a-list-given-as-a-stream-takes-its-item-type.kav](a-list-given-as-a-stream-takes-its-item-type.kav) | A list literal given where a `Stream<T>` is expected has items of type `T`, so a literal too long for `Int` is a `UInt64` there. | runs |
| 2.22, 13.6 | [join-on-a-stream-of-numbers-is-a-type-mismatch.kav](join-on-a-stream-of-numbers-is-a-type-mismatch.kav) | `join` on a stream whose items aren't text is a type mismatch: the stream has `join`, its items lack what it asks. | compile error |
| 2.22, 13.6 | [min-on-a-stream-of-unordered-items-is-an-error.kav](min-on-a-stream-of-unordered-items-is-an-error.kav) | `min` on a stream whose items have no order is a compile error about the missing order, not a missing method. | compile error |
| 2.22, 3.3 | [a-streams-lambda-keeps-the-values-it-was-made-with.kav](a-streams-lambda-keeps-the-values-it-was-made-with.kav) | The lambdas a `for` loop's stream goes through keep the values of outside variables from when they were made, also when the loop's body changes them. | runs |
