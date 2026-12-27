# Builds the interface, the app with its installer, and the terminal tool.
$ErrorActionPreference = 'Stop'
Push-Location $PSScriptRoot
# Rust writes the paths of source files into a program. Without this, the user name of whoever builds it would be in there.
$cargo = if ($env:CARGO_HOME) { $env:CARGO_HOME } else { Join-Path $HOME '.cargo' }
$flags = $env:CARGO_ENCODED_RUSTFLAGS
$plain = @("--remap-path-prefix=$cargo=cargo", "--remap-path-prefix=$PSScriptRoot=pullpatrol")
# Libraries in C do the same in their assertions, which a release has no use for.
$c, $cpp = $env:CFLAGS, $env:CXXFLAGS
$env:CFLAGS = "$c -DNDEBUG".Trim()
$env:CXXFLAGS = "$cpp -DNDEBUG".Trim()
$target = $env:CARGO_TARGET_DIR
$out = if ($target) { $target } else { Join-Path $PSScriptRoot 'target' }
try {
    foreach ($tool in 'cargo', 'npm', 'git') {
        if (-not (Get-Command $tool -ErrorAction SilentlyContinue)) { throw "$tool is missing. docs/BUILDING.md says what you need." }
    }
    npm ci --prefix app/ui --no-fund --no-audit
    if ($LASTEXITCODE) { throw 'The interface could not be installed.' }
    Push-Location app/src-tauri
    try {
        # The app twice: for processors with AVX2, and for all. The installer chooses. The installer itself needs no AVX2.
        $env:CARGO_TARGET_DIR = Join-Path $out 'avx2'
        $env:CARGO_ENCODED_RUSTFLAGS = ($plain + '-Ctarget-feature=+avx2') -join [char]0x1f
        npx --prefix ../ui tauri build --no-bundle
        if ($LASTEXITCODE) { throw 'The app for AVX2 could not be built.' }
        New-Item -ItemType Directory -Force avx2 | Out-Null
        Copy-Item (Join-Path $out 'avx2/release/PullPatrol.exe') avx2/PullPatrol-avx2.exe
        $env:CARGO_TARGET_DIR = $out
        $env:CARGO_ENCODED_RUSTFLAGS = $plain -join [char]0x1f
        npx --prefix ../ui tauri build --config both.json
        if ($LASTEXITCODE) { throw 'The app could not be built.' }
    } finally { Pop-Location }
    cargo build --release -p patrol-cli
    if ($LASTEXITCODE) { throw 'The terminal tool could not be built.' }
    foreach ($exe in "$out/release/PullPatrol.exe", "$out/avx2/release/PullPatrol.exe", "$out/release/patrol.exe") {
        $bytes = [IO.File]::ReadAllBytes($exe)
        # A text in UTF-16 can begin at an even or an odd place.
        $texts = [Text.Encoding]::GetEncoding(28591).GetString($bytes), [Text.Encoding]::Unicode.GetString($bytes), [Text.Encoding]::Unicode.GetString($bytes, 1, $bytes.Length - 1)
        foreach ($text in $texts) { if ($text.IndexOf($HOME, [StringComparison]::OrdinalIgnoreCase) -ge 0) { throw "$exe holds the path of your home folder." } }
    }
    Get-ChildItem $out/release/bundle/nsis/*.exe, $out/release/PullPatrol.exe, $out/avx2/release/PullPatrol.exe, $out/release/patrol.exe | Select-Object FullName, @{ n = 'MB'; e = { [math]::Round($_.Length / 1MB, 1) } }
} finally { $env:CFLAGS, $env:CXXFLAGS = $c, $cpp; $env:CARGO_ENCODED_RUSTFLAGS = $flags; $env:CARGO_TARGET_DIR = $target; Pop-Location }
