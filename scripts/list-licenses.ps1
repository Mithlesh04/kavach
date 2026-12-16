# Copyright (c) 2026 Mithlesh and the Kavach contributors
# SPDX-License-Identifier: Apache-2.0 OR MIT
# https://kavachlang.com | https://github.com/Mithlesh04/kavach

# Writes the licences of every crate linked into what we ship for this
# machine's system (kavach, the plugins' host, the runtime library) into
# one file: each crate's name, version, licence, repository and licence
# files, a text used by several once. Fails when a crate's source folder
# isn't found, or its licence is missing or only a GPL.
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
    $list = New-Object Text.StringBuilder
    $texts = New-Object Text.StringBuilder
    $bare = @()
    $sha = [Security.Cryptography.SHA256]::Create()
    foreach ($line in $set) {
        $crate, $licence, $repo = $line.Split("|")
        $name, $version = $crate -split ' v', 2
        $dir = Get-ChildItem $registry -Directory | ForEach-Object { Join-Path $_.FullName "$name-$version" } |
            Where-Object { Test-Path -LiteralPath $_ } | Select-Object -First 1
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
        $which = $mine -join ", "
        if (-not $which) {
            $which = "none: its source has no licence file"
            $bare += "$crate | $licence"
        }
        if (-not $repo) { $repo = "no repository named" }
        [void]$list.Append("$crate | $licence | $repo | $which`n")
    }
    $head = @"
The licences of the $($set.Count) Rust crates, and the C libraries in them, that
Kavach's programs and runtime library for $system hold.

Each line has a crate, its licence, its repository and the numbers of its
texts, which follow the list. Where a licence gives a choice with "OR",
Kavach takes the one that isn't a GPL: HIDAPI (in sdl3-src) and zstd (in
zstd-sys) are used under their BSD licences. The Rust standard library is
under MIT OR Apache-2.0: https://github.com/rust-lang/rust


"@.Replace("`r", "")
    # UTF-8 with no byte order mark, as the twin writes it.
    [IO.File]::WriteAllText($path, "$head$list$texts")
    Write-Host "wrote the licences of $($set.Count) crates to $Out; $($bare.Count) have no licence file:"
    $bare | ForEach-Object { Write-Host "  $_" }
} finally {
    Pop-Location
}
