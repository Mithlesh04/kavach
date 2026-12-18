// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Durable agents stopped anywhere (spec 8.5, decision 0312): random
//! handlers, whose calls run one after another, in tasks, on other cores,
//! in `parallel_map`, under time limits, inside other calls and in workers
//! that share a channel, or in other durable agents that the handler sends
//! events to (decision 0314), are stopped before and after each payment, and
//! go on in either engine. In the end the result and the payments are
//! those of a run without a stop: the bank drops a repeated key, and no
//! key stands for two payments.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;

const PROGRAM: &str = "use std.agents
use std.cli
use std.fs
use std.time

type PayError = Declined | Denied(reason: String)

fn point() uses Fs, Env {
    fs.append_text(\"points\", `x\\n`) catch _ => {}
    const seen = fs.read_text(\"points\") catch _ => \"\"
    const stop = Int(cli.args()[0]) catch _ => 0
    if stop > 0 and seen.lines().len() >= stop {
        cli.exit(3)
    }
}

capability Pay {
    fn refund(n: Int, wait: Int) -> String ! PayError uses Fs, Env, Clock {
        time.sleep(wait.ms)
        point()
        const key = agents.call_key() ?? \"none\"
        fs.append_text(\"ledger\", `{key} {n}\\n`) catch _ => {}
        point()
        `r{n}`
    }
}

capability Shop {
    fn order(n: Int) -> String ! PayError uses Pay {
        const a = spawn Pay.refund(n + 10, 1)
        const b = try Pay.refund(n + 10, 0)
        const c = a.wait() catch _ => \"?\"
        `{b}+{c}`
    }

    fn sent(n: Int) -> String ! PayError uses Pay {
        Clerk.start().refund(n) catch _ => fail PayError.Declined
    }
}

agent Bank {
    can Pay

    on pay(n: Int) -> String ! Error {
        const a = spawn Pay.refund(n + 30, 1)
        const b = try Pay.refund(n + 30, 0)
        `{b}&{try a.wait()}`
    }
}

agent Clerk {
    can Pay

    on refund(n: Int) -> String ! PayError {
        const a = try Pay.refund(n + 20, 1)
        const b = Bank.start().pay(n) catch _ => \"?\"
        if n == 3 {
            fail PayError.Denied(reason: `{a}|{b}`)
        }
        `{a}|{b}`
    }
}

// A `match` can ask which error the other agent's handler gave.
fn _send(n: Int) -> String uses Pay {
    Clerk.start().refund(n) catch e => match e {
        PayError.Denied(reason) => `no {reason}`,
        _ => `{e}`,
    }
}

fn _two(n: Int, m: Int) -> String ! Error uses Pay {
    const a = try Pay.refund(n, 1)
    const b = try Pay.refund(m, 0)
    `{a}/{b}`
}

fn _worker(jobs: Receiver<Int>) -> Int ! Error uses Pay {
    let done = 0
    for n in jobs {
        const r = try Pay.refund(n, n)
        done += r.len()
    }
    done
}

capability Result {
    fn put(text: String) ! PayError uses Fs, Env {
        fs.write_text(\"result\", text) catch _ => {}
        point()
    }
}

agent Desk {
    can Pay, Shop, Result

    on go() -> String ! Error {
        let out: [String] = []
STEPS        try Result.put(out.join(\" \"))
        out.join(\" \")
    }
}

fn main() ! Error {
CLERK    const bot = Desk.start()
    if cli.args().contains(\"go\") {
        const _r = try bot.go()
    }
}
";

struct Rng(u64);

impl Rng {
    fn below(&mut self, n: u64) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        (self.0.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 33) % n
    }
}

/// The steps of a random handler. Orders are a few numbers, so that many
/// payments are equal; waits are different, so that tasks end in another
/// order than they began.
fn steps(rng: &mut Rng) -> String {
    let (mut code, mut tasks) = (String::new(), Vec::new());
    for k in 0..4 + rng.below(4) {
        let (n, m) = (1 + rng.below(3), 1 + rng.below(3));
        let wait = rng.below(6);
        let line = match rng.below(11) {
            0 => format!("out.push(try Pay.refund({n}, {wait}))"),
            kind @ 1..=3 => {
                tasks.push(k);
                match kind {
                    1 => format!("const t{k} = spawn Pay.refund({n}, {wait})"),
                    2 => format!("const t{k} = spawn cores Pay.refund({n}, {wait})"),
                    _ => format!("const t{k} = spawn _two({n}, {m})"),
                }
            }
            4 => format!(
                "for r in try [{n}, {m}, 2].parallel_map(n => try Pay.refund(n, 4 - n)) {{ out.push(r) }}"
            ),
            5 => format!("out.push(Pay.refund({n}, 3_000).timeout(150.ms) catch _ => \"late\")"),
            6 => format!("out.push(try Shop.order({n}))"),
            7 => format!("out.push(_send({n}))"),
            8 => {
                tasks.push(k);
                format!("const t{k} = spawn _send({n})")
            }
            9 => format!("out.push(Shop.sent({n}) catch e => `{{e}}`)"),
            _ => format!(
                "const (send{k}, jobs{k}) = Channel<Int>(capacity: 4)
        const a{k} = spawn _worker(jobs{k})
        const b{k} = spawn _worker(jobs{k})
        for n in [{n}, {m}, 2] {{ send{k}.put(n) }}
        send{k}.close()
        const sum{k} = (try a{k}.wait()) + (try b{k}.wait())
        out.push(`{{sum{k}}}`)"
            ),
        };
        code.push_str(&format!("        {line}\n"));
    }
    for k in tasks {
        code.push_str(&format!("        out.push(try t{k}.wait())\n"));
    }
    code
}

struct Desk {
    dir: PathBuf,
    exe: PathBuf,
}

impl Desk {
    fn new(seed: u64, steps: &str) -> Desk {
        let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
            .join(format!("kavach-stops-{seed}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("src")).unwrap();
        std::fs::write(dir.join("kavach.toml"), "[package]\nname = \"desk\"\n").unwrap();
        // The other agent starts first, or only where an event is sent to it.
        let clerk = match seed % 2 {
            0 => "    const _clerk = Clerk.start()\n",
            _ => "",
        };
        let program = PROGRAM.replace("STEPS", steps).replace("CLERK", clerk);
        std::fs::write(dir.join("src/main.kav"), program).unwrap();
        let exe = dir.join(format!("desk{}", std::env::consts::EXE_SUFFIX));
        let built = Command::new(env!("CARGO_BIN_EXE_kavach"))
            .current_dir(&dir)
            .args(["build", "src/main.kav", "-o"])
            .arg(&exe)
            .output()
            .unwrap();
        let said = String::from_utf8_lossy(&built.stderr);
        assert!(built.status.success(), "{said}\n{steps}");
        Desk { dir, exe }
    }

    /// Runs the program, native or not, until payment step `stop` (0:
    /// never): its exit code and what it said.
    fn run(&self, native: bool, stop: usize, go: &str) -> (Option<i32>, String) {
        let mut cmd = match native {
            true => Command::new(&self.exe),
            false => Command::new(env!("CARGO_BIN_EXE_kavach")),
        };
        if !native {
            cmd.args(["run", "src/main.kav"]);
        }
        let out = cmd
            .current_dir(&self.dir)
            .args([&stop.to_string(), go])
            .output();
        let out = out.unwrap();
        let said = String::from_utf8_lossy(&out.stdout).into_owned();
        (
            out.status.code(),
            said + &String::from_utf8_lossy(&out.stderr),
        )
    }

    fn fresh(&self) {
        let _ = std::fs::remove_dir_all(self.dir.join("agents"));
        for f in ["points", "ledger", "result"] {
            let _ = std::fs::remove_file(self.dir.join(f));
        }
    }

    /// The result, and how often each order was paid.
    fn outcome(&self, case: &str) -> (String, BTreeMap<String, usize>) {
        let read = |f| std::fs::read_to_string(self.dir.join(f)).unwrap_or_default();
        let mut keys: BTreeMap<String, String> = BTreeMap::new();
        for line in read("ledger").lines() {
            let (key, order) = line.split_once(' ').unwrap();
            let first = keys.entry(key.into()).or_insert(order.into());
            assert_eq!(first, order, "{case}: {key} stands for two payments");
        }
        let mut paid = BTreeMap::new();
        for order in keys.into_values() {
            *paid.entry(order).or_default() += 1;
        }
        (read("result"), paid)
    }
}

/// Stops the handler of `seed` at every payment step, and lets it go on.
fn stopped_everywhere(seed: u64) {
    let steps = steps(&mut Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15)));
    let desk = Desk::new(seed, &steps);
    let whole = |native| {
        desk.fresh();
        let (code, said) = desk.run(native, 0, "go");
        assert_eq!(code, Some(0), "{said}\n{steps}");
        desk.outcome("whole")
    };
    let want = whole(false);
    assert_eq!(whole(true), want, "{steps}");
    assert!(!want.0.is_empty(), "{steps}");
    for stop in 1.. {
        // Each engine after each, and a second stop now and then.
        let engines = [stop % 2 == 0, stop % 4 < 2];
        let case = format!("seed {seed}, stop {stop}, {engines:?}\n{steps}");
        desk.fresh();
        let (code, said) = desk.run(engines[0], stop, "go");
        if code == Some(0) {
            // One step at least: `Result.put`.
            assert!(stop > 1, "{case}");
            break;
        }
        assert_eq!(code, Some(3), "{case}{said}");
        if stop % 3 == 0 {
            let _ = desk.run(engines[1], stop + 3, "on");
        }
        let (code, said) = desk.run(engines[1], 0, "on");
        // `Clerk.refund(3)` fails, and an event run again has nobody to tell.
        let more = (said.lines()).find(|l| !l.starts_with("error in an event run again"));
        assert_eq!((code, more), (Some(0), None), "{case}");
        assert_eq!(desk.outcome(&case), want, "{case}");
    }
    let _ = std::fs::remove_dir_all(&desk.dir);
}

#[test]
fn a_stop_anywhere_changes_nothing() {
    // More, or others, with `KAVACH_STOP_SEEDS=100..200`.
    let given = std::env::var("KAVACH_STOP_SEEDS").unwrap_or_default();
    let bounds: Vec<u64> = given.split("..").filter_map(|n| n.parse().ok()).collect();
    let seeds = match bounds.as_slice() {
        [a, b] => *a..*b,
        _ => 1..13,
    };
    let next = std::sync::atomic::AtomicU64::new(seeds.start);
    std::thread::scope(|s| {
        for _ in 0..8 {
            s.spawn(|| {
                loop {
                    let seed = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    if seed >= seeds.end {
                        return;
                    }
                    stopped_everywhere(seed);
                }
            });
        }
    });
}
