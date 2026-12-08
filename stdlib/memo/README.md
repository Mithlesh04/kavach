# stdlib/memo/

`std.memo`: a function's last result, given again while it is asked about the same props ([spec 14.37](../../docs/spec/14-standard-library/37-memo.md), [decision 0197](../../docs/decisions/0197-std-memo.md)). Everything is Kavach code. It is the one module where `==` may compare values that hold functions, each as the very same function value; the checker allows it by the module's name.

| File | Contents |
|---|---|
| `memo.kav` | `Memo<P, R>` and its `call`; `memo.new` |
