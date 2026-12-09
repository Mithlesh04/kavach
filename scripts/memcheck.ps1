# Copyright (c) 2026 Mithlesh and the Kavach contributors
# SPDX-License-Identifier: Apache-2.0 OR MIT
# https://kavachlang.com | https://github.com/Mithlesh04/kavach

# Runs the native runtime under memory, leak and thread checkers in a
# Linux container (docs/architecture/memcheck.md), from Windows.
# Usage: powershell -File scripts/memcheck.ps1 [check...]     Twin: scripts/memcheck.sh
#   checks: asan-lib asan valgrind tsan-lib tsan miri (default: all)
#   $env:MEMCHECK_OUT    folder for the log (default .kavach\memcheck)
#   $env:MEMCHECK_SAMPLE one in this many of the other programs (default 8)
# The image's Dockerfile and the checks themselves are in memcheck.sh,
# which runs inside the container.
$repo = Split-Path -Parent $PSScriptRoot
$out = $env:MEMCHECK_OUT
if (-not $out) { $out = Join-Path $repo '.kavach\memcheck' }
New-Item -ItemType Directory -Force $out | Out-Null
$script = Get-Content -Raw (Join-Path $PSScriptRoot 'memcheck.sh')
$found = [regex]::Match($script, "(?s)<<'DOCKERFILE'\r?\n(.*?)\r?\nDOCKERFILE")
if (-not $found.Success) { Write-Error 'memcheck: no Dockerfile in memcheck.sh'; exit 2 }
$found.Groups[1].Value | docker build -q -t kavach-memcheck -
if ($LASTEXITCODE -ne 0) { exit 2 }
# ThreadSanitizer turns address randomization off, a `personality` call
# Docker's default seccomp profile refuses (as in memcheck.sh).
$seccomp = @()
if ((-not $args) -or ($args -match 'tsan')) { $seccomp = @('--security-opt', 'seccomp=unconfined') }
docker run --rm --name kavach-memcheck --cpus 4 --memory=8g --memory-swap=8g @seccomp `
    -e MEMCHECK_SAMPLE -v "${repo}:/src:ro" -v kavach-memcheck-target:/target -v "${out}:/out" `
    kavach-memcheck sh /src/scripts/memcheck.sh --inside @args
exit $LASTEXITCODE
