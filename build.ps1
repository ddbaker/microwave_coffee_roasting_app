param([string]$Bindgen = "wasm-bindgen")
$ErrorActionPreference = "Stop"
Push-Location $PSScriptRoot
$previousFlags = $env:CARGO_ENCODED_RUSTFLAGS
try {
    # Rust embeds source locations in Wasm, including paths under the Windows profile.
    $separator = [char]31
    $flags = @()
    if ($previousFlags) {
        $flags += $previousFlags.Split($separator)
    } elseif ($env:RUSTFLAGS) {
        $flags += $env:RUSTFLAGS.Split(' ', [StringSplitOptions]::RemoveEmptyEntries)
    }
    if ($env:USERPROFILE) {
        $flags += "--remap-path-prefix=$env:USERPROFILE=/build"
    }
    $flags += "--remap-path-prefix=$PSScriptRoot=/project"
    $env:CARGO_ENCODED_RUSTFLAGS = $flags -join $separator
    & cargo build --lib --locked --release --target wasm32-unknown-unknown
    if ($LASTEXITCODE -ne 0) { throw "Rust/Wasm build failed." }
    $targetPath = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { "target" }
    $bindings = Join-Path $targetPath "browser-bindings"
    & $Bindgen --target no-modules --no-typescript --out-name roast_log --out-dir $bindings (Join-Path $targetPath "wasm32-unknown-unknown/release/roast_log.wasm")
    if ($LASTEXITCODE -ne 0) { throw "Binding generation failed. Use wasm-bindgen-cli 0.2.128." }
    $glue = [IO.File]::ReadAllText((Resolve-Path (Join-Path $bindings "roast_log.js")))
    $bytes = [IO.File]::ReadAllBytes((Resolve-Path (Join-Path $bindings "roast_log_bg.wasm")))
    if ([Text.Encoding]::UTF8.GetString($bytes) -match '(?i)[a-z]:[\\/]+Users[\\/]+') {
        throw "Wasm contains a Windows user profile path. Check Rust path remapping before publishing."
    }
    $wasm = [Convert]::ToBase64String($bytes)
    $style = [IO.File]::ReadAllText((Resolve-Path "style.css"))
    $html = @"
<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>Roast log</title><style>$style</style></head>
<body><main id="app"><p>Opening roast log...</p></main>
<script>
$glue
try {
    const bytes = Uint8Array.from(atob("$wasm"), c => c.charCodeAt(0));
    wasm_bindgen.initSync({ module: bytes });
} catch (error) {
    document.getElementById("app").textContent = "Roast log could not start: " + error;
    console.error(error);
}
</script></body></html>
"@
    $dest = Join-Path $PSScriptRoot "web"
    [IO.Directory]::CreateDirectory($dest) | Out-Null
    [IO.File]::WriteAllText((Join-Path $dest "index.html"), $html, [Text.UTF8Encoding]::new($false))
    Write-Output "Built web/index.html"
} finally {
    $env:CARGO_ENCODED_RUSTFLAGS = $previousFlags
    Pop-Location
}
