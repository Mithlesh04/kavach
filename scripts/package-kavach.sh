#!/bin/sh
# Copyright (c) 2026 Mithlesh and the Kavach contributors
# SPDX-License-Identifier: Apache-2.0 OR MIT
# https://kavachlang.com | https://github.com/Mithlesh04/kavach

# Packages an installable Kavach (decision 0080) for this machine's
# system: a tar.gz with bin/ (kavach, kv, the plugins' host), lib/ (the
# runtime library), llvm/ (opt and llc from the Rust toolchain) and the
# licences, plus a .sha256 beside it, in .kavach/dist/. Needs cargo and
# rustup's llvm-tools component.
set -e
cd "$(dirname "$0")/.."

case "$(uname -s)" in
    Darwin) os=macos ;;
    *) os=linux ;;
esac
case "$(uname -m)" in
    arm64 | aarch64) arch=arm64 ;;
    *) arch=x86_64 ;;
esac

target="${CARGO_TARGET_DIR:-target}"
echo "building the compiler (release)"
cargo build -q --release -p kavach-cli -p kavach-runtime-features
# The program plugins run in (spec 8.10), built on its own: with the
# compiler it would get the system's parts, which it must not hold.
cargo build -q --release -p kavach-plugin-host

sysroot="$(rustc --print sysroot)"
tools="$(dirname "$(find "$sysroot" -name opt -type f | head -1)")"
if [ ! -f "$tools/opt" ] || [ ! -f "$tools/llc" ]; then
    echo "error: opt and llc not found; run: rustup component add llvm-tools" >&2
    exit 1
fi

# The version is the workspace's, in Cargo.toml; the commit tells builds apart.
version="$(grep -m1 '^version = ' Cargo.toml | cut -d'"' -f2)-$(git rev-parse --short HEAD)"
name="kavach-$version-$os-$arch"
dist=".kavach/dist/$name"
rm -rf "$dist"
mkdir -p "$dist/bin" "$dist/lib" "$dist/llvm"

cp "$target/release/kavach" "$dist/bin/kavach"
cp "$target/release/kavach" "$dist/bin/kv"
cp "$target/release/kavach-plugin-host" "$dist/bin/"
# The runtime library may sit in deps/ with a hash; the newest is current.
lib="$target/release/libkavach_runtime_native.a"
if [ ! -f "$lib" ]; then
    lib=$(ls -t "$target"/release/deps/libkavach_runtime_native-*.a | head -1)
fi
cp "$lib" "$dist/lib/libkavach_runtime_native.a"
# Messages of panics and of C code hold the path of their source, also in
# the programs users build: no folder of this machine's user goes out.
if grep -rlF "$HOME/" "$dist/bin" "$dist/lib"; then
    echo "error: these hold paths in $HOME: set CARGO_HOME to a folder outside it" >&2
    exit 1
fi
cp "$tools/opt" "$tools/llc" "$dist/llvm/"
# On Linux and macOS the tools link LLVM as a shared library, and their
# run path is `$ORIGIN/../lib`: the install's `lib/` folder.
cp "$tools/../lib/"libLLVM* "$dist/lib/" 2> /dev/null ||
    cp "$tools/../../lib/"libLLVM* "$dist/lib/" 2> /dev/null || true
cp LICENSE-APACHE LICENSE-MIT "$dist/"
cat > "$dist/llvm/NOTICE.txt" <<'EOF'
opt and llc come from the Rust toolchain's llvm-tools component and are
licensed under Apache-2.0 WITH LLVM-exception: https://llvm.org/LICENSE.txt
EOF
cat > "$dist/NOTICE.txt" <<'EOF'
kavach and lib/ hold the Symphonia 0.6.1 crates (symphonia and its
symphonia-* parts), unchanged, licensed under MPL-2.0; their source is at
https://crates.io/crates/symphonia and https://github.com/pdeljanov/Symphonia

kavach and lib/ hold libopus 1.6.1 (through the opusic-sys 0.7.9
crate), built from its C source, under this BSD-3-Clause licence:

Copyright 2001-2023 Xiph.Org, Skype Limited, Octasic,
                    Jean-Marc Valin, Timothy B. Terriberry,
                    CSIRO, Gregory Maxwell, Mark Borgerding,
                    Erik de Castro Lopo, Mozilla, Amazon

Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions
are met:

- Redistributions of source code must retain the above copyright
notice, this list of conditions and the following disclaimer.

- Redistributions in binary form must reproduce the above copyright
notice, this list of conditions and the following disclaimer in the
documentation and/or other materials provided with the distribution.

- Neither the name of Internet Society, IETF or IETF Trust, nor the
names of specific contributors, may be used to endorse or promote
products derived from this software without specific prior written
permission.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
``AS IS'' AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT OWNER
OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL,
EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT LIMITED TO,
PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE, DATA, OR
PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY THEORY OF
LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT (INCLUDING
NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE OF THIS
SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.

Opus is subject to the royalty-free patent licenses which are
specified at:

Xiph.Org Foundation:
https://datatracker.ietf.org/ipr/1524/

Microsoft Corporation:
https://datatracker.ietf.org/ipr/1914/

Broadcom Corporation:
https://datatracker.ietf.org/ipr/1526/

Every Rust crate that kavach, kavach-plugin-host and the runtime library
hold is listed with its licence in THIRD-PARTY-LICENSES.txt, beside this
file. Some are under Apache-2.0 only (LICENSE-APACHE here).
EOF
sh scripts/list-licenses.sh "$dist/THIRD-PARTY-LICENSES.txt"
cat > "$dist/README.txt" <<EOF
Kavach $version

Add bin/ to your PATH, or run scripts/install-kavach.sh from the
repository. Building programs also needs a C compiler (cc) for linking;
kavach says so if it is missing. Docs: https://kavachlang.com/
EOF

# What users build with this package stays small (decision 0024).
echo "checking the size of hello world"
KAVACH_PACKAGED="$PWD/$dist/bin/kavach" cargo test -q --release -p kavach-cli --test size \
    -- --ignored --nocapture

tar -czf ".kavach/dist/$name.tar.gz" -C .kavach/dist "$name"
(cd .kavach/dist && sha256sum "$name.tar.gz" > "$name.tar.gz.sha256")
rm -rf "$dist"
echo "wrote .kavach/dist/$name.tar.gz"
