$ErrorActionPreference = "Stop"
$cargoBin = Join-Path $env:USERPROFILE ".cargo\bin"
$mingwClang = Get-ChildItem "$env:LOCALAPPDATA\Microsoft\WinGet\Packages" -Recurse -Filter "x86_64-w64-mingw32-clang.exe" -ErrorAction SilentlyContinue |
    Select-Object -First 1
if ($mingwClang) {
    $env:Path = "$($mingwClang.DirectoryName);$cargoBin;" + $env:Path
} else {
    $env:Path = "$cargoBin;" + $env:Path
}
Set-Location (Split-Path $PSScriptRoot -Parent)
cargo run
