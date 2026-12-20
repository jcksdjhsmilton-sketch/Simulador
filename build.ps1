# Simulador - build sem GitHub Actions (Windows/PowerShell)
# Uso:  .\build.ps1
# Requisitos: rustup/cargo e Godot 4.4 no PATH.

$ErrorActionPreference = "Stop"
Set-Location $PSScriptRoot

$godot = if ($env:GODOT) { $env:GODOT } else { "godot" }

Write-Host "[1/4] Compilando o Rust (release)..."
Push-Location rust
cargo build --release
Pop-Location

Write-Host "[2/4] Montando a pasta dist..."
if (Test-Path dist) { Remove-Item -Recurse -Force dist }
New-Item -ItemType Directory dist | Out-Null

Get-ChildItem rust\target\release -Filter *.dll | Copy-Item -Destination dist
Copy-Item godot\* dist -Recurse -Force
Remove-Item dist\*.cfg -Force -ErrorAction SilentlyContinue

Write-Host "[3/4] Exportando o jogo com o Godot..."
& $godot --headless --path godot --export-release "Windows Desktop" "../dist/Simulador.exe"
if ($LASTEXITCODE -ne 0) { throw "A exportacao do Godot falhou (codigo $LASTEXITCODE)" }

Write-Host "[4/4] Empacotando..."
if (Test-Path Simulador-win64.zip) { Remove-Item Simulador-win64.zip }
Compress-Archive -Path dist\* -DestinationPath Simulador-win64.zip -Force

Write-Host "PRONTO: Simulador-win64.zip"
