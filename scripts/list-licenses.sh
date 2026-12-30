#!/bin/sh
# Copyright (c) 2026 Mithlesh and the Kavach contributors
# SPDX-License-Identifier: Apache-2.0 OR MIT
# https://kavachlang.com | https://github.com/Mithlesh04/kavach

# Writes the licences of every crate linked into what we ship for this
# machine's system (kavach, the plugins' host, the runtime library) into
# one file: each crate's name, version, licence, repository and licence
# files, a text used by several once. Fails when a crate's source folder
# isn't found, its licence is missing or only a GPL, or it has no text.
#
#   sh scripts/list-licenses.sh <file>     (twin: list-licenses.ps1)
set -e
[ -n "$1" ] || { echo "usage: list-licenses.sh <file>" >&2; exit 2; }
case "$1" in /*) out="$1" ;; *) out="$PWD/$1" ;; esac
cd "$(dirname "$0")/.."
export LC_ALL=C
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
fail() { echo "error: $1" >&2; exit 1; }

system=$(rustc -vV | sed -n 's/^host: //p')
# The crates linked, one a line. A crate `…-src` is a build dependency,
# but holds the C source its library is built from.
crates() {
    cargo tree --locked -e "$1,no-proc-macro" --target "$system" --prefix none \
        -p kavach-cli -p kavach-runtime-features -p kavach-plugin-host \
        -f '{p}|{l}|{r}' > "$tmp/tree" || fail "cargo tree failed"
    sed 's/ (\*)$//' "$tmp/tree"
}
crates normal > "$tmp/all"
crates normal,build > "$tmp/build"
grep -e '-src v' "$tmp/build" >> "$tmp/all" || true
grep -v -e '^kavach' -e '^$' "$tmp/all" | sort -u > "$tmp/crates"

registry="${CARGO_HOME:-$HOME/.cargo}/registry/src"
: > "$tmp/known"
: > "$tmp/bare"
while IFS='|' read -r crate licence home; do
    name="${crate%% v*}"
    version="${crate#* v}"
    case "$version" in
        # A crate we keep a changed copy of, with its folder in brackets:
        # listed by its place in the repository, not on this machine.
        *" ("*"/vendor/"*")")
            dir="${version#* (}"
            dir="${dir%)}"
            version="${version%% (*}"
            crate="$name v$version (changed by Kavach: ${dir#"$PWD/"})"
            ;;
        *) dir=$(ls -d "$registry"/*/"$name-$version" 2> /dev/null | head -1) ;;
    esac
    [ -n "$dir" ] || fail "no source folder for $crate in $registry"
    case "$licence" in
        "") fail "$crate names no licence" ;;
        *GPL*) fail "$crate is under $licence: check that we may ship it" ;;
    esac
    # Not the GPL where the crate gives a choice (HIDAPI in SDL, zstd),
    # nor the licences of what is only for its tests.
    (cd "$dir" && find . -type f \( -iname 'LICEN[CS]E*' -o -iname 'UNLICENSE*' \
        -o -iname 'COPYING*' -o -iname 'NOTICE*' -o -iname 'COPYRIGHT*' \) |
        grep -viE -e 'gpl' -e '/zstd/COPYING$' -e '/(tests?|scripts|assets|examples)/' \
            -e '\.(rs|c|h|py|html)$' | sort) > "$tmp/files" || true
    texts=""
    while read -r f; do
        tr -d '\r' < "$dir/$f" | sed 's/[[:space:]]*$//' > "$tmp/text"
        sum=$(sha256sum "$tmp/text" | cut -d' ' -f1)
        n=$(sed -n "s/^$sum //p" "$tmp/known")
        if [ -z "$n" ]; then
            n=$(($(wc -l < "$tmp/known") + 1))
            echo "$sum $n" >> "$tmp/known"
            { printf '\n======== Text %s: %s of %s\n\n' "$n" "${f#./}" "$crate"; cat "$tmp/text"; } >> "$tmp/texts"
        fi
        case ", $texts, " in *", $n, "*) ;; *) texts="${texts:+$texts, }$n" ;; esac
    done < "$tmp/files"
    authors=""
    if [ -z "$texts" ]; then
        echo "$crate | $licence" >> "$tmp/bare"
        authors=$(awk '/^authors = \[/ { on = 1 } on { print } on && /\]/ { exit }' "$dir/Cargo.toml" | grep -o '"[^"]*"' |
            tr -d '"' | paste -sd, - | sed 's/,/, /g')
    fi
    echo "$crate|$licence|$home|$texts|${authors:-not named in its Cargo.toml}" >> "$tmp/raw"
done < "$tmp/crates"

# A crate with no licence file takes the texts of one from the same
# repository under the same licence, else those of one under its licence:
# Apache-2.0 where it may choose, as that asks for no copyright line.
awk -F'|' '
    NR == FNR {
        if ($4 == "") next
        if ($3 != "" && !(($3, $2) in near)) { near[$3, $2] = $4; who[$3, $2] = $1 }
        if (!($2 in alike)) { alike[$2] = $4; whose[$2] = $1 }
        next
    }
    {
        texts = $4
        if (texts == "" && ($3, $2) in near)
            texts = near[$3, $2] " (no file of its own; from " who[$3, $2] ", of the same repository)"
        if (texts == "") {
            want = ($2 ~ /Apache-2\.0/ && $2 !~ /WITH/) ? "Apache-2.0" : $2
            if (!(want in alike)) { print "error: no licence text for " $1 ", under " $2 > "/dev/stderr"; exit 1 }
            texts = alike[want] " (no file of its own; " want ", the text as in " whose[want] "; authors: " $5 ")"
        }
        print $1 " | " $2 " | " ($3 == "" ? "no repository named" : $3) " | " texts
    }' "$tmp/raw" "$tmp/raw" > "$tmp/list"

count=$(wc -l < "$tmp/crates" | tr -d ' ')
{
    cat <<EOF
The licences of the $count Rust crates, and the C libraries in them, that
Kavach's programs and runtime library for $system hold.

Each line has a crate, its licence, its repository and the numbers of its
texts, which follow the list. Where a licence gives a choice with "OR",
Kavach takes the one that isn't a GPL: HIDAPI (in sdl3-src) and zstd (in
zstd-sys) are used under their BSD licences. The Rust standard library is
under MIT OR Apache-2.0: https://github.com/rust-lang/rust

Some crates have no licence file in their source. They point to the text of
a crate from the same repository, or to the same licence's text in another
crate, with their own authors named here.

EOF
    cat "$tmp/list" "$tmp/texts"
} > "$out"
echo "wrote the licences of $count crates to $1; $(wc -l < "$tmp/bare" | tr -d ' ') have no licence file:"
sed 's/^/  /' "$tmp/bare"
