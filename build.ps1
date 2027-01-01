# Builds build\planet.exe with rustc on Windows. Needs only Rust (https://rustup.rs) and its GNU toolchain, which brings its own linker:
#   rustup toolchain install nightly-2026-08-15-x86_64-pc-windows-gnu --profile minimal
#   powershell -ExecutionPolicy Bypass -File build.ps1              (or build.cmd)
#   -Console      a console program, so that one sees what it prints
param([switch]$Console)
$ErrorActionPreference = 'Stop'
Set-Location $PSScriptRoot
if (-not (Get-Command rustup -ErrorAction SilentlyContinue)) { Write-Host 'rustup not found: install Rust from https://rustup.rs'; exit 1 }
$chain = 'nightly-2026-08-15-x86_64-pc-windows-gnu'
$env:RUSTUP_TOOLCHAIN = $chain # (before rust-toolchain.toml, which would mean Visual Studio's)
if (-not (rustup toolchain list | Select-String -SimpleMatch $chain)) { Write-Host "missing: rustup toolchain install $chain --profile minimal"; exit 1 }
$o = 'build/windows'
New-Item -ItemType Directory -Force $o | Out-Null

function Invoke-Rustc([string[]]$with) {
    & rustup run $chain rustc --edition 2021 -O -C target-feature=+crt-static -L "dependency=$o" @with
    if ($LASTEXITCODE -ne 0) { exit 1 }
}
function New-Lib([string]$name, [string]$dir, [string[]]$needs) {
    Write-Host "  $name"
    $e = @(); foreach ($d in $needs) { $e += '--extern'; $e += "$d=$o/lib$d.rlib" }
    Invoke-Rustc (@('-A', 'dead_code', '--crate-type', 'rlib', '--crate-name', $name) + $e + @('-o', "$o/lib$name.rlib", "$dir/src/lib.rs"))
}
# A stand-in for vulkan-1.dll with the functions that the bindings use, which do nothing. It is there to link against (an import library would need dlltool, which
# Rust does not bring); when the planet starts, Windows loads the real one, which the graphics driver has installed.
$names = Select-String -Path engine/fangvk/src/sys.rs, engine/fangvk/src/win32.rs -Pattern 'pub fn (vk[A-Za-z0-9]+)' -AllMatches | ForEach-Object { $_.Matches } | ForEach-Object { $_.Groups[1].Value } | Sort-Object -Unique
$stub = @('#![allow(non_snake_case)]') + ($names | ForEach-Object { "#[no_mangle] pub extern `"system`" fn $_() {}" })
[IO.File]::WriteAllLines("$PSScriptRoot/$o/vulkan_stub.rs", $stub)

Write-Host 'building (some minutes)'
Invoke-Rustc @('-A', 'warnings', '--crate-type', 'cdylib', '--crate-name', 'vulkan_stub', '-o', "$o/vulkan-1.dll", "$o/vulkan_stub.rs")
New-Lib fang engine/fang @()
New-Lib worldgen engine/worldgen @()
New-Lib gamerules_rs engine/gamerules_rs @()
New-Lib fangvk engine/fangvk @('fang')
New-Lib rattlib engine/rattlib @('fang')
New-Lib flightlib engine/flightlib @('fang')
New-Lib survival engine/survival @('fang', 'gamerules_rs')
New-Lib vela vela @('fang')
New-Lib worldlib engine/worldlib @('fang', 'worldgen', 'flightlib', 'survival')
New-Lib starship starship @('fang', 'fangvk', 'worldlib')
Write-Host '  planet'
$with = @()
foreach ($d in 'fang', 'fangvk', 'rattlib', 'worldgen', 'worldlib', 'starship', 'vela') { $with += '--extern'; $with += "$d=$o/lib$d.rlib" }
$with += @('-C', "link-arg=$o/vulkan-1.dll")
if (-not $Console) { $with += @('-C', 'link-arg=-mwindows') }
Invoke-Rustc ($with + @('-o', 'build/planet.exe', 'planet/src/main.rs'))
$commit = 'unknown'
if (Get-Command git -ErrorAction SilentlyContinue) { $c = git rev-parse --short=12 HEAD; if ($LASTEXITCODE -eq 0) { $commit = $c } }
[IO.File]::WriteAllText("$PSScriptRoot/build/planet.build", "commit=$commit changed=unknown`n") # what a report says it was made with
Write-Host 'build\planet.exe is ready'
