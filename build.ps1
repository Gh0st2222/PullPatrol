# Builds the interface, the app with its installer, and the terminal tool.
$ErrorActionPreference = 'Stop'
Push-Location $PSScriptRoot
try {
    foreach ($tool in 'cargo', 'npm', 'git') {
        if (-not (Get-Command $tool -ErrorAction SilentlyContinue)) { throw "$tool is missing. docs/BUILDING.md says what you need." }
    }
    npm ci --prefix app/ui --no-fund --no-audit
    if ($LASTEXITCODE) { throw 'The interface could not be installed.' }
    Push-Location app/src-tauri
    try { npx --prefix ../ui tauri build } finally { Pop-Location }
    if ($LASTEXITCODE) { throw 'The app could not be built.' }
    cargo build --release -p patrol-cli
    if ($LASTEXITCODE) { throw 'The terminal tool could not be built.' }
    Get-ChildItem target/release/bundle/nsis/*.exe, target/release/PullPatrol.exe, target/release/patrol.exe | Select-Object FullName, @{ n = 'MB'; e = { [math]::Round($_.Length / 1MB, 1) } }
} finally { Pop-Location }
