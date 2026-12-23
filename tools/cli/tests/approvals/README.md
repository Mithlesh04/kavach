# Approvals tests

Approvals that wait (spec 8.3, decision 0072), run as one test target: `cargo test -p kavach-cli --test approvals`.

| File | What it tests |
|---|---|
| `main.rs` | A person approves or denies a waiting call, and a request runs out of time |
| `setup.rs` | What every test here needs: the program, its project, starting it, answering and reading it |
| `restarts.rs` | Across a restart: an answer given while the program was down, events cut short, joined and equal events run again |
| `alike.rs` | Calls at the same time, equal ones too, and one inside another: each has a request of its own |
| `leaving.rs` | A program that ends while an event waits for a person says so; one that calls `bot.wait()` waits for it |
| `in_code.rs` | Another program answers the requests in code (spec 14.16) |
| `controls.rs` | `kavach agents list`, `pause`, `resume` and `cancel`, each in the audit log, and `on agent.restarted(…)` |
| `roles.rs` | Two `approve` lines whose conditions hold: each role is asked in turn |
