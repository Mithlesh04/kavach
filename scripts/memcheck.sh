#!/bin/sh
# Copyright (c) 2026 Mithlesh and the Kavach contributors
# SPDX-License-Identifier: Apache-2.0 OR MIT
# https://kavachlang.com | https://github.com/Mithlesh04/kavach

# Runs the native runtime under memory, leak and thread checkers in a
# Linux container (docs/architecture/memcheck.md): AddressSanitizer,
# Valgrind, ThreadSanitizer and Miri, on runtime/native's own tests and
# on conformance programs built with `kavach build`.
# Usage: sh scripts/memcheck.sh [check...]     Twin: scripts/memcheck.ps1
#   checks: asan-lib asan valgrind tsan-lib tsan miri (default: all, in that order)
#   MEMCHECK_OUT    host folder for the log (default .kavach/memcheck)
#   MEMCHECK_SAMPLE one in this many of the other programs (default 8)
# Needs Docker and the `kavach-linux-gate` image. The build stays in the
# volume `kavach-memcheck-target`; `docker volume rm kavach-memcheck-target`
# frees it.

IMAGE=kavach-memcheck
NAME=kavach-memcheck
VOLUME=kavach-memcheck-target
CHECKS_ALL="asan-lib asan valgrind tsan-lib tsan miri"
# The test modules Miri runs: pure Rust, no foreign calls. Not the four
# that sort, read or hash 40,000 to 200,000 numbers, which would take Miri
# hours; the tests of threads loop less under Miri (`cfg!(miri)`). Nor
# `mapped_lists::`, which `lists::` matches too: they map a file, and
# Miri maps only anonymous private memory.
MIRI_TESTS="lists:: pool:: radix:: rt_memory:: small_blocks:: send:: table:: text:: text_items:: rt_maps:: rt_whole:: rt_numbers:: rt_json
    --skip mapped_lists::
    --skip radix::tests::sorts_like_the_standard_sort
    --skip rt_numbers::tests::plain_decimals_read_as_the_full_reader_does
    --skip table::tests::sequential_integer_keys_keep_the_cheap_hash
    --skip table::tests::integer_keys_survive_doubling_in_place"

# The image: the Linux gate's, plus Valgrind and a nightly Rust with its
# source (sanitizers rebuild the standard library) and Miri. The .ps1
# twin reads this Dockerfile from here, between the markers.
dockerfile() {
    cat <<'DOCKERFILE'
FROM kavach-linux-gate
USER root
RUN apt-get update -qq && apt-get install -y -qq valgrind > /dev/null && rm -rf /var/lib/apt/lists/*
USER kv
RUN rustup toolchain install nightly --profile minimal --component rust-src,miri --allow-downgrade > /dev/null
DOCKERFILE
}

# On the host: build the image and run this script inside the container.
if [ "$1" != "--inside" ]; then
    cd "$(dirname "$0")/.." || exit 2
    repo=$(pwd)
    out=${MEMCHECK_OUT:-$repo/.kavach/memcheck}
    mkdir -p "$out" || exit 2
    dockerfile | docker build -q -t "$IMAGE" - || exit 2
    # ThreadSanitizer turns address randomization off for its memory
    # layout, a `personality` call Docker's default seccomp profile
    # refuses; on a kernel with many random bits it can't run without.
    seccomp=
    case " ${*:-$CHECKS_ALL} " in *tsan*) seccomp="--security-opt seccomp=unconfined" ;; esac
    exec docker run --rm --name "$NAME" --cpus 4 --memory=8g --memory-swap=8g $seccomp \
        -e MEMCHECK_SAMPLE -v "$repo:/src:ro" -v "$VOLUME:/target" -v "$out:/out" \
        "$IMAGE" sh /src/scripts/memcheck.sh --inside "$@"
fi
shift

# Inside the container, as user `kv`: a copy of the source (the mount is
# read-only, and programs write files where they run).
checks=${*:-$CHECKS_ALL}
src=$HOME/src
rm -rf "$src" && mkdir -p "$src" || exit 2
tar -C /src --exclude=./.git --exclude=./target --exclude=./website \
    --exclude=./.kavach --exclude=node_modules -cf - . | tar -C "$src" -xf - || exit 2
cd "$src" || exit 2
log=/out/memcheck.log
: > "$log"
say() { echo "$*" | tee -a "$log"; }

export CARGO_BUILD_JOBS=${CARGO_BUILD_JOBS:-3} RUST_TEST_THREADS=2 KAVACH_TEST_WORKERS=${KAVACH_TEST_WORKERS:-3}
export KAVACH_GPU=off KAVACH_MEMCHECK_SAMPLE=${MEMCHECK_SAMPLE:-8}
TARGET=x86_64-unknown-linux-gnu
SYSROOT_LIB=$(rustc +nightly --print sysroot)/lib/rustlib/$TARGET/lib
say "memcheck $(date -u +%Y-%m-%dT%H:%MZ) $(rustc +nightly --version); $(valgrind --version)"
failed=""

# Runs a command, its output into the log; notes the check when it fails.
run() {
    name=$1
    shift
    say "== $name: $*"
    start=$(date +%s)
    "$@" < /dev/null >> "$log" 2>&1
    code=$?
    say "== $name: exit $code in $(( $(date +%s) - start )) s"
    [ "$code" = 0 ] || failed="$failed $name"
}

# A linker for `kavach build` (it runs `$CC`): the usual link, with the
# symbols kept (`-s` dropped, so reports name functions) and `$2` added.
# A sanitizer's module constructors keep every object of the runtime, so
# Tracy's C++ stays in and needs `-lstdc++`.
linker() {
    mkdir -p "$HOME/bin"
    cat > "$HOME/bin/cc-$1" <<EOF
#!/bin/bash
args=()
for a in "\$@"; do [ "\$a" = -s ] || args+=("\$a"); done
exec cc "\${args[@]}" $2
EOF
    chmod +x "$HOME/bin/cc-$1"
    echo "$HOME/bin/cc-$1"
}

# The runtime library built with `$2` (`RUSTFLAGS`) into /target/$1, and
# with `memcheck`: every object from the system allocator, so a checker
# sees each one. Frame pointers give whole stacks to the sanitizers' fast
# unwinder, which reports use when a report names its function.
runtime_lib() {
    dir=/target/$1
    flags="$2 -Cdebuginfo=line-tables-only -Cforce-frame-pointers=yes"
    if [ "$3" = nightly ]; then
        RUSTFLAGS="$flags" CARGO_TARGET_DIR=$dir cargo +nightly build -Zbuild-std \
            --target $TARGET -p kavach-runtime-features --features memcheck
    else
        RUSTFLAGS="$flags" CARGO_TARGET_DIR=$dir cargo build \
            --target $TARGET -p kavach-runtime-features --features memcheck
    fi
}

# The conformance programs, built against the runtime library of
# /target/$1 with the linker `$2`, each run under `$3` (or alone); with
# `$4`, only the programs whose path starts with it. `$5` is `KAVACH_GPU`:
# `off` unless given, as the container has no GPU; empty is the usual
# search for one.
programs() {
    KAVACH_RUNTIME_LIB=/target/$1/$TARGET/debug/libkavach_runtime_native.a CC=$2 \
        KAVACH_MEMCHECK_RUN=$3 KAVACH_MEMCHECK_ONLY=$4 KAVACH_GPU=${5-off} \
        CARGO_TARGET_DIR=/target/stable cargo test -p kavach-cli --test memcheck -- --ignored --nocapture
}

# The checkers' suppression files, in folder `$1`: noise that is not a
# bug in Kavach, each entry with its reason.
suppressions() {
    mkdir -p "$1"
    cat > "$1/asan.supp" <<'EOF'
EOF
    cat > "$1/lsan.supp" <<'EOF'
# A task sent to another core (tasks on all cores, decision 0049) keeps
# its body's box on its coroutine's stack until it returns, and a worker
# with nothing left to do sleeps inside the last task's `end`, so that
# box lives until the worker's next task. LeakSanitizer doesn't scan
# coroutine stacks, so at exit it reports the box; it is not lost (a
# million such tasks keep the same memory, memcheck.md).
leak:runtime/native/src/rt_workers.rs
EOF
    cat > "$1/tsan.supp" <<'EOF'
EOF
    cat > "$1/valgrind.supp" <<'EOF'
# glibc's loader compares the names in a library's run path with an
# `strncmp` that reads 8 bytes at a time, past the end of the name's
# block but not past its page (a known Valgrind false report, seen as
# the GPU runtime loads Vulkan).
{
   glibc-loader-run-path-strncmp
   Memcheck:Addr8
   fun:strncmp
   fun:is_dst
}
EOF
}

sanitizer_lib_tests() {
    RUSTFLAGS="-Zsanitizer=$1 -Cdebuginfo=line-tables-only" CARGO_TARGET_DIR=/target/$1-tests \
        cargo +nightly test -Zbuild-std --target $TARGET -p kavach-runtime-native --lib
}

supp=$HOME/supp
suppressions "$supp"
# Reports name functions and lines through binutils' addr2line (the
# image has no llvm-symbolizer).
SYMBOLIZE=external_symbolizer_path=/usr/bin/addr2line
# No ODR check: Rust can't break C++'s one-definition rule, and the
# only C inside, SDL3 (`runtime/input`), has constant arrays the linker
# merges into one, which the check reports as two definitions.
# A block too big for the checker's allocator is refused with a null
# pointer, as the system does, not stopped as an error: the runtime gives
# a refusal back (`rt_memory::tests::a_refused_block_is_given_back_when_asked`
# asks for 4 EB on purpose).
ASAN="$SYMBOLIZE:detect_leaks=1:exitcode=86:detect_odr_violation=0:detect_stack_use_after_return=0:allocator_may_return_null=1:suppressions=$supp/asan.supp"
export ASAN_OPTIONS=$ASAN LSAN_OPTIONS="exitcode=86:suppressions=$supp/lsan.supp"
export TSAN_OPTIONS="$SYMBOLIZE:exitcode=66:halt_on_error=0:report_signal_unsafe=0:allocator_may_return_null=1:suppressions=$supp/tsan.supp"
run build-kavach env CARGO_TARGET_DIR=/target/stable cargo build -p kavach-cli
for check in $checks; do
    case $check in
    asan-lib) run asan-lib sanitizer_lib_tests address ;;
    asan)
        # Heap only, no stack checks: a panic unwinding a task's coroutine
        # stack leaves its frames' marks behind (ASan can't clean a stack
        # it doesn't know, google/sanitizers#189), and the next frames
        # there were reported as overflowing them.
        run asan-runtime runtime_lib asan "-Zsanitizer=address -Cllvm-args=-asan-stack=0" nightly
        cc=$(linker asan "-Wl,--whole-archive $SYSROOT_LIB/librustc-nightly_rt.asan.a -Wl,--no-whole-archive -lstdc++ -lrt -lpthread -ldl -lm")
        # Not the program that measures its own memory: AddressSanitizer keeps
        # what is freed for a while.
        export KAVACH_MEMCHECK_SKIP=09-concurrency/a-panicking-task-frees-what-it-held.kav
        run asan programs asan "$cc" ""
        unset KAVACH_MEMCHECK_SKIP
        # The GPU programs again, finding no GPU: the GPU runtime starts
        # and falls back to the CPU.
        run asan-gpu programs asan "$cc" "" 15-gpu/ ""
        ;;
    valgrind)
        run valgrind-runtime runtime_lib vg "" stable
        # Valgrind runs a program 20 to 50 times slower, one thread at a
        # time. Not run under it: programs whose output depends on timing
        # (a sleep, a limit, a timeout), a stack overflow (hours), many
        # clients on every core (past 10 minutes), and 200 or more tasks
        # at once, whose 512 MB stacks take Valgrind past 12 GB of memory.
        export KAVACH_MEMCHECK_SKIP="08-capabilities/held-counts-calls-under-way.kav
            09-concurrency/each-spawn-chooses-how-it-runs.kav
            09-concurrency/parallel-map-keeps-order-and-limit.kav
            09-concurrency/sleeping-tasks-overlap.kav
            09-concurrency/timeouts-end-a-wait.kav
            09-concurrency/a-sleep-over-before-its-first-turn-keeps-time-order.kav
            09-concurrency/a-waiting-put-ends-when-the-receivers-go.kav
            09-concurrency/a-select-after-arm-runs-when-its-time-passes.kav
            09-concurrency/a-tasks-task-outlives-the-function-that-started-it.kav
            09-concurrency/spawn-thread-and-cores-take-what-spawn-takes.kav
            14-standard-library/http-idle-connections-are-closed.kav
            14-standard-library/http2-answers-come-as-they-are-ready.kav
            14-standard-library/http2-clients-past-the-streams-allowed-are-cut-off.kav
            09-concurrency/a-stack-overflow-stops-only-its-task.kav
            14-standard-library/http-serves-many-clients-on-every-core.kav
            09-concurrency/a-waiting-cores-task-gives-its-worker-to-others.kav
            09-concurrency/many-file-reads-at-once-each-get-their-own-file.kav
            09-concurrency/ended-tasks-are-let-go.kav"
        run valgrind programs vg "$(linker vg "")" "valgrind -q --leak-check=full --show-leak-kinds=definite --errors-for-leak-kinds=definite --error-exitcode=99 --suppressions=$supp/valgrind.supp"
        unset KAVACH_MEMCHECK_SKIP
        ;;
    tsan-lib) run tsan-lib sanitizer_lib_tests thread ;;
    tsan)
        run tsan-runtime runtime_lib tsan -Zsanitizer=thread nightly
        cc=$(linker tsan "-Wl,--whole-archive $SYSROOT_LIB/librustc-nightly_rt.tsan.a -Wl,--no-whole-archive -lstdc++ -lrt -lpthread -ldl -lm")
        # Not the program that measures its own memory: ThreadSanitizer
        # keeps about 50 KB for each task that panicked.
        export KAVACH_MEMCHECK_SKIP=09-concurrency/a-panicking-task-frees-what-it-held.kav
        run tsan programs tsan "$cc" "" 09-concurrency/
        unset KAVACH_MEMCHECK_SKIP
        ;;
    miri)
        # Only `MIRI_TESTS`: Miri can't run foreign (C or system) code.
        # Its standard library is built in the volume: in the image's own
        # file system, the build fails as "a concurrent sysroot build".
        # Leaks are not counted: the object pool's blocks and the table of
        # types live as long as the program, by design, and Miri can't see
        # the addresses the pool keeps as numbers.
        run miri env CARGO_TARGET_DIR=/target/miri XDG_CACHE_HOME=/target/miri-cache \
            MIRIFLAGS="-Zmiri-disable-isolation -Zmiri-ignore-leaks" \
            cargo +nightly miri test -p kavach-runtime-native --lib -- $MIRI_TESTS
        ;;
    *) say "unknown check: $check"; failed="$failed $check" ;;
    esac
done
say "memcheck end $(date -u +%H:%MZ); failed:${failed:- none}"
[ -z "$failed" ]
