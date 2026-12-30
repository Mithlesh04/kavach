#!/bin/sh
# Times `kavach run` of two or more versions on smaller copies of the other
# suites' programs: the versions take turns, best of RUNS, on the cores CPUS.
#
#   CPUS=0-3 RUNS=5 sh benchmarks/run/compare.sh path/to/old/kavach path/to/new/kavach
#
# Linux; from the repository's root.
set -e
[ -n "$2" ] || { echo "usage: compare.sh <kavach> <kavach>…" >&2; exit 2; }
RUNS=${RUNS:-5}
CPUS=${CPUS:-0-3}
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
small() { sed "$3" "benchmarks/$1/kavach/$2.kav" > "$tmp/$2.kav"; }
small loops fib 's/fib(38)/fib(27)/'
small loops closures 's/10_000_000/1_000_000/'
small loops lists 's/20_000_000/1_000_000/'
small loops records 's/10_000_000/1_000_000/'
small loops maps 's/2_000_000/200_000/g'
small loops matrix 's/const n = 300/const n = 80/'
small loops text 's/1_000_000/100_000/'
small loops sort 's/5_000_000/300_000/;s/4_999_999/299_999/'
small loops floats 's/200_000_000/2_000_000/'
small everyday branches 's/200_000_000/2_000_000/'
small everyday callbacks 's/100_000_000/1_000_000/'
small everyday copies 's/100_000_000/1_000_000/'
small everyday alloc 's/20_000_000/500_000/'
small everyday stacks 's/0\.\.1000 /0..5 /;s/100_000/20_000/'
small chains datachain 's/10_000_000/300_000/'
small chains builderchain 's/10_000_000/300_000/'
small chains nestedchain 's/0\.\.10_000 /0..100 /'
small ui frame 's/^const warm_frames = 10/const warm_frames = 1/;s/^const timed_frames = 200/const timed_frames = 5/;/match draw_frames(m)/,/^    }$/d'
cp benchmarks/run/mixed.kav "$tmp/mixed.kav"

for k in "$@"; do "$k" --version; done
for f in "$tmp"/*.kav; do
    : > "$tmp/times"
    r=0
    while [ $r -lt "$RUNS" ]; do
        i=0
        for k in "$@"; do
            t0=$(date +%s%N)
            taskset -c "$CPUS" "$k" run "$f" > /dev/null 2>&1 || { echo "error: $k can't run $f" >&2; exit 1; }
            echo "$i $((($(date +%s%N) - t0) / 1000000))" >> "$tmp/times"
            i=$((i + 1))
        done
        r=$((r + 1))
    done
    printf '%-14s' "$(basename "$f" .kav)"
    sort -k1n -k2n "$tmp/times" | awk '!($1 in seen) { seen[$1] = 1; printf "%8d ms", $2 } END { print "" }'
done
