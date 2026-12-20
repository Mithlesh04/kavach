# Copyright (c) 2026 Mithlesh and the Kavach contributors
# SPDX-License-Identifier: Apache-2.0 OR MIT
# https://kavachlang.com | https://github.com/Mithlesh04/kavach

# Packages an installable Kavach (decision 0080) for Windows: a zip with
# bin\ (kavach.exe, kv.exe, the plugins' host), lib\ (the runtime
# library), llvm\ (opt and llc from the Rust toolchain) and the licences,
# plus a .sha256 beside it, in .kavach\dist\. Needs cargo and rustup's
# llvm-tools component.
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..")

$target = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { "target" }
Write-Host "building the compiler (release)"
cargo build -q --release -p kavach-cli -p kavach-runtime-features
if ($LASTEXITCODE -ne 0) { exit 1 }
# The program plugins run in (spec 8.10), built on its own: with the
# compiler it would get the system's parts, which it must not hold.
cargo build -q --release -p kavach-plugin-host
if ($LASTEXITCODE -ne 0) { exit 1 }

$sysroot = (& rustc --print sysroot).Trim()
$opt = Get-ChildItem -Path $sysroot -Recurse -Filter opt.exe | Select-Object -First 1
if (-not $opt) {
    Write-Error "opt.exe not found; run: rustup component add llvm-tools"
}
$tools = $opt.DirectoryName
if (-not (Test-Path (Join-Path $tools "llc.exe"))) {
    Write-Error "llc.exe not found next to opt.exe"
}

$commit = (& git rev-parse --short HEAD).Trim()
# The version is the workspace's, in Cargo.toml; the commit tells builds apart.
$base = (Select-String -Path Cargo.toml -Pattern '^version = "(.*)"' | Select-Object -First 1).Matches[0].Groups[1].Value
$version = "$base-$commit"
$name = "kavach-$version-windows-x86_64"
$dist = ".kavach\dist\$name"
if (Test-Path $dist) { Remove-Item -Recurse -Force $dist }
foreach ($d in "bin", "lib", "llvm") {
    New-Item -ItemType Directory -Force (Join-Path $dist $d) | Out-Null
}

Copy-Item "$target\release\kavach.exe" "$dist\bin\kavach.exe"
Copy-Item "$target\release\kavach.exe" "$dist\bin\kv.exe"
Copy-Item "$target\release\kavach-plugin-host.exe" "$dist\bin\"
# The runtime library sits in deps\ with a hash; the newest is current.
$lib = Join-Path "$target\release" "kavach_runtime_native.lib"
if (-not (Test-Path $lib)) {
    $lib = (Get-ChildItem "$target\release\deps\kavach_runtime_native-*.lib" |
        Sort-Object LastWriteTime -Descending | Select-Object -First 1).FullName
}
Copy-Item $lib "$dist\lib\kavach_runtime_native.lib"
Copy-Item (Join-Path $tools "opt.exe") "$dist\llvm\"
Copy-Item (Join-Path $tools "llc.exe") "$dist\llvm\"
Copy-Item LICENSE-APACHE, LICENSE-MIT $dist
@"
opt and llc come from the Rust toolchain's llvm-tools component and are
licensed under Apache-2.0 WITH LLVM-exception: https://llvm.org/LICENSE.txt
"@ | Out-File -Encoding utf8 "$dist\llvm\NOTICE.txt"
# Single quotes: the text holds backticks, PowerShell's escape character.
@'
kavach and lib\ hold the Symphonia 0.6.1 crates (symphonia and its
symphonia-* parts), unchanged, licensed under MPL-2.0; their source is at
https://crates.io/crates/symphonia and https://github.com/pdeljanov/Symphonia

kavach and lib\ hold libopus 1.6.1 (through the opusic-sys 0.7.9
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
'@ | Out-File -Encoding utf8 "$dist\NOTICE.txt"
& scripts\list-licenses.ps1 "$dist\THIRD-PARTY-LICENSES.txt"
@"
Kavach $version

Add bin\ to your PATH, or run scripts\install-kavach.ps1 from the
repository. Building programs also needs the Visual Studio Build Tools
(C++ workload) for linking; kavach says so if they are missing.
Docs: https://kavachlang.com/
"@ | Out-File -Encoding utf8 "$dist\README.txt"

# Each file is added under a name with `/` between folders, which every
# unzip reads; Windows PowerShell 5.1's Compress-Archive writes `\`.
Add-Type -AssemblyName System.IO.Compression.FileSystem
function Write-Zip($from, $to) {
    $root = (Resolve-Path $from).Path
    $top = Split-Path $root -Leaf
    if (Test-Path $to) { Remove-Item -Force $to }
    $zip = [IO.Compression.ZipFile]::Open($to, "Create")
    foreach ($f in Get-ChildItem -Recurse -File $root) {
        $inside = $f.FullName.Substring($root.Length + 1).Replace("\", "/")
        [void][IO.Compression.ZipFileExtensions]::CreateEntryFromFile($zip, $f.FullName, "$top/$inside", "Optimal")
    }
    $zip.Dispose()
}
# Messages of panics and of C code hold the path of their source, also in
# the programs users build: no folder of this machine's user goes out.
foreach ($f in Get-ChildItem -Recurse -File "$dist\bin", "$dist\lib") {
    $text = [Text.Encoding]::GetEncoding(28591).GetString([IO.File]::ReadAllBytes($f.FullName))
    if ($text.Contains($HOME) -or $text.Contains($HOME.Replace("\", "/"))) {
        Write-Error "$($f.Name) holds paths in ${HOME}: set CARGO_HOME to a folder outside it"
    }
}
# What users build with this package stays small (decision 0024).
Write-Host "checking the size of hello world"
$env:KAVACH_PACKAGED = Join-Path (Get-Location) "$dist\bin\kavach.exe"
cargo test -q --release -p kavach-cli --test size -- --ignored --nocapture
$failed = $LASTEXITCODE -ne 0
Remove-Item Env:KAVACH_PACKAGED
if ($failed) { exit 1 }

$zip = Join-Path (Get-Location) ".kavach\dist\$name.zip"
Write-Zip $dist $zip
$hash = (Get-FileHash $zip -Algorithm SHA256).Hash.ToLower()
# No byte order mark and a plain newline, so `sha256sum -c` reads it.
[IO.File]::WriteAllText("$zip.sha256", "$hash  $name.zip`n")
Remove-Item -Recurse -Force $dist
Write-Host "wrote .kavach\dist\$name.zip"
