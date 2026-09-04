param()
$ErrorActionPreference = 'Stop'
$repoRoot = Split-Path -Parent (Split-Path -Parent $PSScriptRoot)
$cache = Join-Path $repoRoot 'target/m2-component-host-tools'
$null = New-Item -ItemType Directory -Force -Path $cache
$downloads = @(
    @('wasmtime-py-48.0.0.tar.gz', 'https://files.pythonhosted.org/packages/42/1f/03a286dc84d83cc3274d5599543558442ba9332b676e6408ee9e1c171199/wasmtime-48.0.0.tar.gz', 'dba27d59209fac703e7d5753af78c2af2c1cd1ed735f520ec76dc31c60a05815'),
    @('wasmtime-windows-48.0.1.zip', 'https://github.com/bytecodealliance/wasmtime/releases/download/v48.0.1/wasmtime-v48.0.1-x86_64-windows-c-api.zip', '40bd84d36dfaa1e0a9658fbb16377952a116469cc2ebe61c1ca6e4ad07104989'),
    @('wasmtime-linux-48.0.1.tar.xz', 'https://github.com/bytecodealliance/wasmtime/releases/download/v48.0.1/wasmtime-v48.0.1-x86_64-linux-c-api.tar.xz', '67683d04b416a8b91f0e607e7b4c22bd32f18f947c10b5372eb8c277ae3b883a')
)
foreach ($download in $downloads) {
    $path = Join-Path $cache $download[0]
    if (-not (Test-Path -LiteralPath $path)) { Invoke-WebRequest -Uri $download[1] -OutFile $path }
    if ((Get-FileHash -Algorithm SHA256 -LiteralPath $path).Hash.ToLowerInvariant() -cne $download[2]) { throw "Incorrect archive digest: $path" }
    # Only digest-verified upstream distributions, confined to this tool cache.
    & tar -xf $path -C $cache
    if ($LASTEXITCODE -ne 0) { throw "Extraction failed: $path" }
}
$package = Join-Path $cache 'wasmtime-48.0.0/wasmtime'
foreach ($platform in @(
    @('win32-x86_64', '_wasmtime.dll', 'wasmtime-v48.0.1-x86_64-windows-c-api/lib/wasmtime.dll'),
    @('linux-x86_64', '_libwasmtime.so', 'wasmtime-v48.0.1-x86_64-linux-c-api/lib/libwasmtime.so')
)) {
    $destination = Join-Path $package $platform[0]
    $null = New-Item -ItemType Directory -Force -Path $destination
    Copy-Item -LiteralPath (Join-Path $cache $platform[2]) -Destination (Join-Path $destination $platform[1])
    Get-FileHash -Algorithm SHA256 -LiteralPath (Join-Path $destination $platform[1]) | Select-Object Path, Hash | ConvertTo-Json -Compress
}
Write-Host 'Prepared unmodified Python 48.0.0 source with separately pinned native C API 48.0.1; no global installation. Compatibility must pass the host tests.'
