# Builds the JoF Launcher in release mode and packs it into dist/.
#   ./build.ps1          build and pack
#   ./build.ps1 -Test    run the tests first
# Safe to run again: it only replaces its own dist/jof-launcher-windows-* files.
param([switch]$Test)
$ErrorActionPreference = 'Stop'
Set-Location $PSScriptRoot

if ($Test) {
    cargo test --locked
    if ($LASTEXITCODE) { exit $LASTEXITCODE }
}

$arch = if ($env:PROCESSOR_ARCHITECTURE -eq 'ARM64') { 'arm64' } else { 'x64' }
$program = 'jof-launcher'

cargo build --locked --release
if ($LASTEXITCODE) { exit $LASTEXITCODE }
$name = "$program-windows-$arch"
$stage = "dist/$name"
if (Get-Process $program -ErrorAction SilentlyContinue | Where-Object Path -like "$PSScriptRoot\dist\*") {
    Write-Error "Close the $program running from dist\ first; Windows locks its exe."
}
Remove-Item -Recurse -Force $stage, "dist/$name.zip" -ErrorAction SilentlyContinue
New-Item -ItemType Directory -Force $stage | Out-Null
# The fonts are built into the exe; their licence asks to travel with them.
Copy-Item "target/release/$program.exe" "$stage/$program.exe"
Copy-Item assets/fonts/*-OFL.txt $stage
Compress-Archive "$stage/*" "dist/$name.zip"
Write-Host "Built dist/$name.zip"
