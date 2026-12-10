# ring.push

`r.push(x: T)` adds `x` as the newest item and gives nothing. When the ring is full, it drops the oldest item to make room, where a full list would panic. It changes the ring, so it needs a `let`; it works on a ring that is an item or a dict entry too ([2.2](../../../../docs/spec/02-types/02-collections.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-keep-last-messages](basic-keep-last-messages.kav) | basic | positive | the third push drops the first message |
| n/a | forms | | it has one form: the method call |
| n/a | layout | | made by the tool from the other cases |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 5 rows | literal, expression, own item, optional with ??, method result |
| [types.matrix.toml](types.matrix.toml) | types | positive, matrix | every built-in value type; empty, one, full, and made from more than it holds |
| [nest-on-list-items](nest-on-list-items.kav) | nest | positive | `feeds[0].push(3)` on rings in a list |
| n/a | chain | | push gives nothing, so nothing can follow it |
| [places-in-a-function](places-in-a-function.kav) | places | positive | a function pushes onto its own copy |
| n/a | mix | | the recipes use it with other features |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 9 rows | empty, max 1, max 0, full, Unicode, smallest Int8, none, empty list, a repeated value |
| [misuse-push-on-const](misuse-push-on-const.kav) | misuse | negative | push onto a `const` ring |
| [misuse-wrong-item-type](misuse-wrong-item-type.kav) | misuse | negative | text onto a ring of floats |
| n/a | fails | | it never fails while running |
| [recipes-tail-of-a-log](recipes-tail-of-a-log.kav) | recipes | positive | the last lines of a log |
| [recipes-recent-searches-without-repeats](recipes-recent-searches-without-repeats.kav) | recipes | positive | the last three searches, no repeats |
| [recipes-chat-scrollback](recipes-chat-scrollback.kav) | recipes | positive | a chat's last two messages |
| n/a | stages | | nothing in it is checked while compiling: it never fails, so a known ring and one worked out while running give the same |
| [conformance: a-ring-in-its-type-keeps-the-last-n](../../../conformance/02-types/a-ring-in-its-type-keeps-the-last-n.kav) | basic | positive | pushes in a loop drop the oldest |
| [conformance: a-ring-pushed-many-times-keeps-its-order](../../../conformance/02-types/a-ring-pushed-many-times-keeps-its-order.kav) | edges | positive | a hundred pushes, small number types |
| [conformance: ring-holds-records](../../../conformance/02-types/ring-holds-records.kav) | nest | positive | push on a record's ring field |
| [conformance: a-ring-sent-to-a-task-keeps-its-size](../../../conformance/02-types/a-ring-sent-to-a-task-keeps-its-size.kav) | places | positive | push in another task |
| [misuse-types.cases.toml](misuse-types.cases.toml) | misuse | negative, 7 rows | a value of the wrong type for seven item types |
