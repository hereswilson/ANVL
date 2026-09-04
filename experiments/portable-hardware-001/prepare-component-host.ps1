param()
$ErrorActionPreference = 'Stop'
$repoRoot = Split-Path -Parent (Split-Path -Parent $PSScriptRoot)
$cache = Join-Path $repoRoot 'target/m2-component-host-tools'
$null = New-Item -ItemType Directory -Force -Path $cache
$machine = (& uname -m).Trim()
$runtime = switch ($machine) {
    'x86_64' { @('x86_64', '67683d04b416a8b91f0e607e7b4c22bd32f18f947c10b5372eb8c277ae3b883a', '145b20e05f9fd4f2f9f05e1769a8df0857e3bac18b34f2ad58f8da4a248115c9') }
    'aarch64' { @('aarch64', '1c521a9be661644541158b360df8f7c7ec5bc2d88d23ff4dbbc12f639247c266', '6a113cb547f181577eddd0ecc81588ad3306c747b8ba3880d5593f37d8697a74') }
    default { throw "Unsupported component-host machine: $machine" }
}
$pythonArchive = Join-Path $cache 'wasmtime-py-48.0.0.tar.gz'
if (-not (Test-Path -LiteralPath $pythonArchive)) {
    Invoke-WebRequest -Uri 'https://files.pythonhosted.org/packages/42/1f/03a286dc84d83cc3274d5599543558442ba9332b676e6408ee9e1c171199/wasmtime-48.0.0.tar.gz' -OutFile $pythonArchive
}
if ((Get-FileHash -Algorithm SHA256 -LiteralPath $pythonArchive).Hash.ToLowerInvariant() -cne 'dba27d59209fac703e7d5753af78c2af2c1cd1ed735f520ec76dc31c60a05815') { throw 'Incorrect Wasmtime Python source archive.' }
$runtimeName = "wasmtime-v48.0.1-$($runtime[0])-linux-c-api"
$runtimeArchive = Join-Path $cache "$runtimeName.tar.xz"
if (-not (Test-Path -LiteralPath $runtimeArchive)) {
    Invoke-WebRequest -Uri "https://github.com/bytecodealliance/wasmtime/releases/download/v48.0.1/$runtimeName.tar.xz" -OutFile $runtimeArchive
}
if ((Get-FileHash -Algorithm SHA256 -LiteralPath $runtimeArchive).Hash.ToLowerInvariant() -cne $runtime[1]) { throw 'Incorrect native Wasmtime archive.' }
foreach ($archive in @($pythonArchive, $runtimeArchive)) {
    & tar -xf $archive -C $cache
    if ($LASTEXITCODE -ne 0) { throw "Extraction failed: $archive" }
}
$package = Join-Path $cache 'wasmtime-48.0.0/wasmtime'
$platform = Join-Path $package "linux-$($runtime[0])"
$null = New-Item -ItemType Directory -Force -Path $platform
Copy-Item -Force -LiteralPath (Join-Path $cache "$runtimeName/lib/libwasmtime.so") -Destination (Join-Path $platform '_libwasmtime.so')
if ((Get-FileHash -Algorithm SHA256 -LiteralPath (Join-Path $platform '_libwasmtime.so')).Hash.ToLowerInvariant() -cne $runtime[2]) { throw 'Incorrect extracted Wasmtime library.' }
Write-Output "Prepared hash-verified Wasmtime 48.0.1 component host for $machine without global installation."
