# Copyright (c) 2026 Mithlesh and the Kavach contributors
# SPDX-License-Identifier: Apache-2.0 OR MIT
# https://kavachlang.com | https://github.com/Mithlesh04/kavach

# Writes the licences of every crate linked into what we ship for this
# machine's system (kavach, the plugins' host, the runtime library) into
# one file: each crate's name, version, licence, repository and licence
# files, a text used by several once. Fails when a crate's source folder
# isn't found, its licence is missing or only a GPL, or it has no text.
#
#   powershell -File scripts/list-licenses.ps1 <file>     (twin: list-licenses.sh)
param([Parameter(Mandatory = $true)][string]$Out)
$ErrorActionPreference = "Stop"
$path = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($Out)
Push-Location (Join-Path $PSScriptRoot "..")
try {
    $system = (& rustc -vV | Select-String '^host: (.*)').Matches[0].Groups[1].Value
    # The crates linked, one a line. A crate `...-src` is a build dependency,
    # but holds the C source its library is built from.
    function Get-Crates($edges) {
        $lines = & cargo tree --locked -e "$edges,no-proc-macro" --target $system --prefix none `
            -p kavach-cli -p kavach-runtime-features -p kavach-plugin-host -f '{p}|{l}|{r}'
        if ($LASTEXITCODE -ne 0) { throw "cargo tree failed" }
        $lines | ForEach-Object { $_ -replace ' \(\*\)$', '' } | Where-Object { $_ -and $_ -notmatch '^kavach' }
    }
    $all = @(Get-Crates "normal") + @(Get-Crates "normal,build" | Where-Object { $_ -match '-src v' })
    $set = New-Object 'System.Collections.Generic.SortedSet[string]' ([StringComparer]::Ordinal)
    foreach ($c in $all) { [void]$set.Add($c) }

    $cargo = if ($env:CARGO_HOME) { $env:CARGO_HOME } else { Join-Path $env:USERPROFILE ".cargo" }
    $registry = Join-Path $cargo "registry\src"
    $known = @{}
    $raw = @()
    $texts = New-Object Text.StringBuilder
    $bare = @()
    $sha = [Security.Cryptography.SHA256]::Create()
    foreach ($line in $set) {
        $crate, $licence, $repo = $line.Split("|")
        $name, $version = $crate -split ' v', 2
        if ($version -match '^(\S+) \((.*[\\/]vendor[\\/].*)\)$') {
            # A crate we keep a changed copy of, with its folder in brackets:
            # listed by its place in the repository, not on this machine.
            $version, $dir = $Matches[1], $Matches[2]
            $place = $dir.Substring((Get-Location).Path.Length + 1).Replace("\", "/")
            $crate = "$name v$version (changed by Kavach: $place)"
        } else {
            $dir = Get-ChildItem $registry -Directory | ForEach-Object { Join-Path $_.FullName "$name-$version" } |
                Where-Object { Test-Path -LiteralPath $_ } | Select-Object -First 1
        }
        if (-not $dir) { throw "no source folder for $crate in $registry" }
        if (-not $licence) { throw "$crate names no licence" }
        if ($licence -match 'GPL') { throw "$crate is under ${licence}: check that we may ship it" }
        # Not the GPL where the crate gives a choice (HIDAPI in SDL, zstd),
        # nor the licences of what is only for its tests.
        $files = [string[]]@(Get-ChildItem -LiteralPath $dir -Recurse -File |
            Where-Object { $_.Name -match '^(LICEN[CS]E|UNLICENSE|COPYING|NOTICE|COPYRIGHT)' } |
            ForEach-Object { $_.FullName.Substring($dir.Length + 1).Replace("\", "/") } |
            Where-Object { "/$_" -notmatch 'gpl|/zstd/COPYING$|/(tests?|scripts|assets|examples)/|\.(rs|c|h|py|html)$' })
        [Array]::Sort($files, [StringComparer]::Ordinal)
        $mine = @()
        foreach ($f in $files) {
            $text = [IO.File]::ReadAllText("$dir/$f").Replace("`r", "") -replace '(?m)[ \t\f\v]+$', ''
            if (-not $text.EndsWith("`n")) { $text += "`n" }
            $sum = [BitConverter]::ToString($sha.ComputeHash([Text.Encoding]::UTF8.GetBytes($text)))
            if (-not $known.ContainsKey($sum)) {
                $known[$sum] = $known.Count + 1
                [void]$texts.Append("`n======== Text $($known[$sum]): $f of $crate`n`n$text")
            }
            if ($mine -notcontains $known[$sum]) { $mine += $known[$sum] }
        }
        $authors = "not named in its Cargo.toml"
        if (-not $mine) {
            $bare += "$crate | $licence"
            $toml = [IO.File]::ReadAllText("$dir\Cargo.toml")
            if ($toml -match '(?ms)^authors = \[(.*?)\]') {
                $authors = ([regex]::Matches($Matches[1], '"([^"]*)"') | ForEach-Object { $_.Groups[1].Value }) -join ", "
            }
        }
        $raw += [pscustomobject]@{ Crate = $crate; Licence = $licence; Repo = $repo; Texts = $mine -join ", "; Authors = $authors }
    }

    # A crate with no licence file takes the texts of one from the same
    # repository under the same licence, else those of one under its licence:
    # Apache-2.0 where it may choose, as that asks for no copyright line.
    $list = New-Object Text.StringBuilder
    foreach ($c in $raw) {
        $which = $c.Texts
        if (-not $which) {
            $near = $raw | Where-Object { $_.Texts -and $c.Repo -and $_.Repo -ceq $c.Repo -and $_.Licence -ceq $c.Licence } | Select-Object -First 1
            if ($near) {
                $which = "$($near.Texts) (no file of its own; from $($near.Crate), of the same repository)"
            } else {
                $want = if ($c.Licence -match 'Apache-2\.0' -and $c.Licence -notmatch 'WITH') { "Apache-2.0" } else { $c.Licence }
                $alike = $raw | Where-Object { $_.Texts -and $_.Licence -ceq $want } | Select-Object -First 1
                if (-not $alike) { throw "no licence text for $($c.Crate), under $($c.Licence)" }
                $which = "$($alike.Texts) (no file of its own; $want, the text as in $($alike.Crate); authors: $($c.Authors))"
            }
        }
        $home_page = if ($c.Repo) { $c.Repo } else { "no repository named" }
        [void]$list.Append("$($c.Crate) | $($c.Licence) | $home_page | $which`n")
    }
    $head = @"
The licences of the $($set.Count) Rust crates, and the C libraries in them, that
Kavach's programs and runtime library for $system hold.

Each line has a crate, its licence, its repository and the numbers of its
texts, which follow the list. Where a licence gives a choice with "OR",
Kavach takes the one that isn't a GPL: HIDAPI (in sdl3-src) and zstd (in
zstd-sys) are used under their BSD licences. The Rust standard library is
under MIT OR Apache-2.0: https://github.com/rust-lang/rust

Some crates have no licence file in their source. They point to the text of
a crate from the same repository, or to the same licence's text in another
crate, with their own authors named here.


"@.Replace("`r", "")
    # UTF-8 with no byte order mark, as the twin writes it.
    [IO.File]::WriteAllText($path, "$head$list$texts")
    Write-Host "wrote the licences of $($set.Count) crates to $Out; $($bare.Count) have no licence file:"
    $bare | ForEach-Object { Write-Host "  $_" }
} finally {
    Pop-Location
}
