# std-tasks

Usage cases for `std.tasks`: a thread's priority, asked of the system for `main` or a `spawn thread` block. Spec [9.9](../../../docs/spec/09-concurrency/09-thread-priority.md). How the cases are written: [format.md](../format.md).

**Safety.** `tasks.set_priority` changes how the system schedules the program's own threads, so every case that calls it while running says `Needs: process`, and runs only in a throwaway container. It is a request the system may refuse, and it never changes what a program prints (9.7), so no case expects a priority to be granted, and none expects timing.

| Folder | Item | About |
|---|---|---|
| [set-priority](set-priority/README.md) | `std.tasks.set_priority` | asks the system to run the calling thread at a priority |
| [priority](priority/README.md) | `std.tasks.Priority` | `Low`, `Normal` or `High` |

## Not covered yet

- `Taken<T>`, what `receive.take()` gives, is declared in `std.tasks` too, but the spec gives it with channels (9.4), not as part of `std.tasks`. Its cases are in [channel/take](../channel/take/README.md).
- That the request was granted: the spec gives no way to read a thread's priority, and a refusal changes nothing printed (9.9).
