param([switch]$LinuxRuntime, [switch]$RecordedEvidenceOnly)
$ErrorActionPreference = 'Stop'
$repoRoot = Split-Path -Parent (Split-Path -Parent $PSScriptRoot)
Set-Location $repoRoot
. (Join-Path $repoRoot 'tools/portable-contract.ps1')

if ($RecordedEvidenceOnly) {
    $results = Get-Content -Raw (Join-Path $PSScriptRoot 'results.json') | ConvertFrom-Json
    if ($results.status -cne 'validated' -or $results.observations.source_cases_per_platform -ne 102 -or $results.observations.exhaustive_u8_comparisons -ne 327680) { throw 'Missing or incomplete emitter evidence.' }
    if ([string]$results.evidence_revision -cnotmatch '^[0-9a-f]{40}$') { throw 'M2 emitter evidence revision is invalid.' }
    foreach ($property in $results.input_hashes.PSObject.Properties) {
        $lines = @(& git -C $repoRoot show "$($results.evidence_revision)`:$($property.Name)" 2>$null)
        if ($LASTEXITCODE -ne 0) { throw "M2 emitter evidence input is unavailable: $($property.Name)." }
        $bytes = [Text.Encoding]::UTF8.GetBytes(($lines -join "`n") + "`n")
        $actual = 'sha256:' + [Convert]::ToHexString([Security.Cryptography.SHA256]::HashData($bytes)).ToLowerInvariant()
        if ($actual -cne $property.Value) { throw "M2 emitter evidence is stale: $($property.Name)." }
    }
    & (Join-Path $PSScriptRoot 'test-producer-budget.ps1')
    Write-Host 'Recorded M2-002 emitter evidence and live budget controls verified; external engines are not rerun in this mode.'
    exit 0
}

$runtimeRelative = if ($LinuxRuntime) { 'target/m2-gate/tools/wasmtime-linux/wasmtime-v48.0.1-x86_64-linux/wasmtime' } else { 'target/m2-gate/tools/wasmtime/wasmtime-v48.0.1-x86_64-windows/wasmtime.exe' }
$expectedRuntime = if ($LinuxRuntime) { '5a61e28214e31c2a52154103407bae5265a36732b3af502609e5ffe19f249463' } else { '330d446f804341e3c3614c871b928ddb2813a37c37f78039ad10de87c16138c4' }
$runtime = Join-Path $repoRoot $runtimeRelative
if (-not (Test-Path -LiteralPath $runtime -PathType Leaf) -or (Get-FileHash -Algorithm SHA256 -LiteralPath $runtime).Hash.ToLowerInvariant() -cne $expectedRuntime) { throw 'Install the exact M2-GATE runtime first; missing or altered runtime is not a skip.' }
$oldRuntime = $env:ANVL_WASM_RUNTIME
$oldWsl = $env:ANVL_WASM_WSL
$oldProbes = $env:ANVL_WASM_PROBES
$env:ANVL_WASM_RUNTIME = $runtime
if ($LinuxRuntime) { $env:ANVL_WASM_WSL = 'Ubuntu' } else { $env:ANVL_WASM_WSL = $null }
$runRoot = Join-Path $repoRoot ('target/m2-emitter-' + [Guid]::NewGuid().ToString('N'))
$null = New-Item -ItemType Directory -Path $runRoot
try {
    & cargo test --locked --offline -p anvl-elaborate --test target
    if ($LASTEXITCODE -ne 0) { throw 'Target-width regression failed.' }
    & cargo test --locked --offline -p anvl-wasm --test emitter --test rejections
    if ($LASTEXITCODE -ne 0) { throw 'Emitter regression failed.' }
    & cargo test --locked --offline -p anvl-wasm --test engine -- --ignored --nocapture
    if ($LASTEXITCODE -ne 0) { throw 'Engine differential comparison failed.' }
    $env:ANVL_WASM_PROBES = $runRoot
    & cargo test --locked --offline -p anvl-wasm --lib probes::write_arithmetic_probe_modules -- --ignored
    if ($LASTEXITCODE -ne 0) { throw 'Arithmetic probe generation failed.' }
    & node (Join-Path $PSScriptRoot 'exhaustive.cjs') $runRoot
    if ($LASTEXITCODE -ne 0) { throw 'Exhaustive second-engine comparison failed.' }
    & (Join-Path $PSScriptRoot 'test-producer-budget.ps1')
    & cargo build --locked --offline -p anvl-wasm --release
    if ($LASTEXITCODE -ne 0) { throw 'Producer build failed.' }
    $producer = Join-Path $repoRoot 'target/release/anvl-wasm.exe'
    $first = Join-Path $runRoot 'first'
    $second = Join-Path $runRoot 'second'
    foreach ($output in @($first, $second)) {
        & $producer build examples/m2-arithmetic.anvl $output --admission-budget '100000,10000,128'
        if ($LASTEXITCODE -ne 0) { throw 'Actual artifact build failed.' }
        $inputs = [ordered]@{}
        foreach ($role in @('source','semantic_graph','core_ssa','target','profile','interface','dependency_lock','compiler_configuration','environment','debug','provenance','producer','payload')) { $inputs[$role] = [IO.File]::ReadAllBytes((Join-Path $output $role)) }
        $graphHash = 'sha256:' + (Get-FileHash -Algorithm SHA256 -LiteralPath (Join-Path $repoRoot 'spec/spec-graph.json')).Hash.ToLowerInvariant()
        $configHash = (Get-Content -Raw spec/spec-graph.json | ConvertFrom-Json).semantic_configuration_hash
        $result = Test-AnvlPortableContract -Envelope ([IO.File]::ReadAllBytes((Join-Path $output 'manifest.json'))) -Inputs $inputs -ExpectedGraphHash $graphHash -ExpectedConfigurationHash $configHash
        if ($result.execution_authorized -or $result.status -cne 'metadata-bindings-valid') { throw 'Artifact verification confused metadata with authorization.' }
    }
    foreach ($file in Get-ChildItem -File -LiteralPath $first) {
        if ((Get-FileHash -LiteralPath $file.FullName).Hash -cne (Get-FileHash -LiteralPath (Join-Path $second $file.Name)).Hash) { throw "Nondeterministic artifact role: $($file.Name)" }
    }
    $before = (Get-FileHash -LiteralPath (Join-Path $first 'manifest.json')).Hash
    & $producer build examples/m2-arithmetic.anvl $first --admission-budget '100000,10000,128' 2>&1 | Out-String | Write-Host
    if ($LASTEXITCODE -eq 0 -or (Get-FileHash -LiteralPath (Join-Path $first 'manifest.json')).Hash -cne $before) { throw 'Existing artifact was overwritten.' }
    & $producer observe examples/m2-arithmetic.anvl 42 --admission-budget '100000,10000,128'
    if ($LASTEXITCODE -ne 0) { throw 'Complete observation comparison failed.' }
    & $producer observe examples/m2-arithmetic.anvl 41 --admission-budget '100000,10000,128' 2>&1 | Out-String | Write-Host
    if ($LASTEXITCODE -eq 0) { throw 'Forged observation was accepted.' }
    Write-Host "M2-002 passed: target/emitter tests, 102 source engine cases, 327680 V8 arithmetic comparisons, deterministic actual bindings, overwrite/forgery controls. Linux runtime: $LinuxRuntime"
    Write-Host "Retained local artifacts: $runRoot"
} finally {
    $env:ANVL_WASM_RUNTIME = $oldRuntime
    $env:ANVL_WASM_WSL = $oldWsl
    $env:ANVL_WASM_PROBES = $oldProbes
}
exit 0
