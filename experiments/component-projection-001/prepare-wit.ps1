param()
$ErrorActionPreference = 'Stop'
$repoRoot = Split-Path -Parent (Split-Path -Parent $PSScriptRoot)
$cache = Join-Path $repoRoot 'target/m2-component-host-tools'
$null = New-Item -ItemType Directory -Force -Path $cache
$archive = Join-Path $cache 'wasm-tools-1.258.0-x86_64-linux.tar.gz'
if (-not (Test-Path -LiteralPath $archive)) {
    Invoke-WebRequest -Uri 'https://github.com/bytecodealliance/wasm-tools/releases/download/v1.258.0/wasm-tools-1.258.0-x86_64-linux.tar.gz' -OutFile $archive
}
# Digest published on the official v1.258.0 release asset, checked before extraction.
if ((Get-FileHash -Algorithm SHA256 -LiteralPath $archive).Hash.ToLowerInvariant() -cne 'b52d14eb74a4852cc249369bd4480c2b2fdd876145f41db51ff52269ded240ce') { throw 'Incorrect wasm-tools Linux archive.' }
& tar -xf $archive -C $cache
if ($LASTEXITCODE -ne 0) { throw 'wasm-tools extraction failed.' }
Get-FileHash -Algorithm SHA256 -LiteralPath (Join-Path $cache 'wasm-tools-1.258.0-x86_64-linux/wasm-tools') | Select-Object Path, Hash | ConvertTo-Json -Compress
