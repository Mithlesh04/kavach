# compiler/times (`kavach-times`)

How long each stage of the compiler takes, for work on the compiler (spec 10.11): with `KAVACH_TIMES=1`, each stage prints `time: check 41.2 ms` as it ends. The driver, lowering and both backends time their stages with it. It is a crate of its own so that the backends need nothing from the front end to use it ([decision 0164](../../docs/decisions/0164-split-kir-and-linking.md)).

| File | Job |
|---|---|
| `src/lib.rs` | `Clock`: stages that run one after another, each printing its time as it ends |
