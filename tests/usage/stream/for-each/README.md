# stream.for_each

`s.for_each(f)` calls `f` on every item, in order, and gives nothing. See spec [2.22](../../../../docs/spec/02-types/22-streams.md).

The misuse case with `forEach` says `Known-bug: checker's other-language names don't cover Stream or Ring receivers`.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-print-each](basic-print-each.kav) | basic | positive | for_each(f) calls f on every item, in order. |
| n/a | forms | | One form: the method called on a stream (2.22) |
| n/a | layout | | Made by the tool from the other cases; a line break changes nothing here |
| n/a | inputs | | The sources (a list, a range, a variable, a field) are checked once in ../declare.cases.toml; the argument works as for the list method (14.2) |
| n/a | types | | Any item type works, as for the list method of the same name (14.2) |
| n/a | nest | | It gives nothing, so it can't stand inside another expression |
| [chain-each-item-before-the-next-read](chain-each-item-before-the-next-read.kav) | chain | positive | for_each's lambda runs on each item before the next item is read. |
| n/a | places | | A stream lives only in a variable, a parameter, a result or a field (2.22): see ../declare.cases.toml, and ../declare-past.cases.toml for the places refused |
| n/a | mix | | The chain and recipes cases use it with other methods and statements, named in their `Uses:` |
| [edges-a-range](edges-a-range.kav) | edges | positive | for_each over a range reads its numbers in order. |
| [edges-empty-stream](edges-empty-stream.kav) | edges | positive | for_each on an empty stream never calls its lambda. |
| [misuse-javascript-name](misuse-javascript-name.kav) | misuse | negative | forEach is JavaScript's name: Kavach's is for_each. |
| n/a | fails | | Reading a list or a range can't fail, and the method has no panic of its own; a failed read of a file belongs to std-fs (2.22) |
| [recipes-print-a-receipt](recipes-print-a-receipt.kav) | recipes | positive | Print each item of a receipt on its own line. |
| [recipes-print-an-invoice](recipes-print-an-invoice.kav) | recipes | positive | invoice lines printed, then the total |
| [recipes-send-library-reminders](recipes-send-library-reminders.kav) | recipes | positive | a reminder per book, by a union variant |
| n/a | stages | | No value of a stream is known while compiling, and a stream gives the same items, order and errors in the interpreter and native code (2.22), so no stage changes the result |
