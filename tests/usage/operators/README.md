# operators/

Usage cases for the operators of spec [1.8](../../../docs/spec/01-basics/08-operators.md), the optional operators of [2.7](../../../docs/spec/02-types/07-optionals.md), `is` of [2.15](../../../docs/spec/02-types/15-interface-values.md), and the operators a program's own types get through interfaces ([2.16](../../../docs/spec/02-types/16-operators.md)). One folder per operator or family of operators; each folder's README lists its cases. How a case is written is in [format.md](../format.md).

| Item | Folder | Covers | Spec |
|---|---|---|---|
| `operator.arithmetic` | [arithmetic/](arithmetic/README.md) | `+ - * / %` and a minus in front | 1.8, 2.1, 2.16 |
| `operator.power` | [power/](power/README.md) | `**` | 1.8, 2.1 |
| `operator.compare` | [compare/](compare/README.md) | `== != < <= > >=` and chains | 1.8, 2.16 |
| `operator.logic` | [logic/](logic/README.md) | `and or not` | 1.8 |
| `operator.bits` | [bits/](bits/README.md) | `& \| ^ << >> ~` | 1.8, 2.1 |
| `operator.range` | [range/](range/README.md) | `..` and `..=` | 1.8, 2.2 |
| `operator.default` | [default/](default/README.md) | `??` | 2.7, 1.8 |
| `operator.optional-chain` | [optional-chain/](optional-chain/README.md) | `?.` | 2.7 |
| `operator.is` | [is/](is/README.md) | `x is T` | 2.15 |
| `operator.compound-assignment` | [compound-assignment/](compound-assignment/README.md) | `+= -= *= /= %= **= &= \|= ^= <<= >>=` | 1.8, 2.16 |

Kept with the types that have them:

- **Indexing and slicing** (`x[i]`, `x[a:b:step]`, `x[#k]`): in each type's group, as `list/` and `string/` (2.19).
- **`@`, the matrix product**, and `@=`: in [matrix/](../matrix/README.md) (2.17, 14.33).
