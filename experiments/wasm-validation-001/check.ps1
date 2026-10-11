param([switch]$LinuxRuntime, [switch]$RecordedEvidenceOnly)
$ErrorActionPreference = 'Stop'
$repoRoot = Split-Path -Parent (Split-Path -Parent $PSScriptRoot)
Set-Location $repoRoot
if ($RecordedEvidenceOnly) {
    $results = Get-Content -Raw (Join-Path $PSScriptRoot 'results.json') | ConvertFrom-Json
    function Get-HistoricalSha256($record, [string]$Path) {
        if ([string]$record.evidence_revision -cnotmatch '^[0-9a-f]{40}$') { throw 'Historical evidence revision is invalid.' }
        $lines = @(& git -C $repoRoot show "$($record.evidence_revision)`:$Path" 2>$null)
        if ($LASTEXITCODE -ne 0) { throw "Historical evidence input is unavailable: $Path" }
        $bytes = [Text.Encoding]::UTF8.GetBytes(($lines -join "`n") + "`n")
        return 'sha256:' + [Convert]::ToHexString([Security.Cryptography.SHA256]::HashData($bytes)).ToLowerInvariant()
    }
    function Assert-RecordedEvidence($record) {
        if ($record.status -cne 'focused-validated' -or $record.observations.source_cases -ne 296 -or $record.observations.hostile_bytes -ne 5819 -or $record.observations.wrong_code_controls -ne 32 -or $record.observations.independent_validator_accepts -ne 60) { throw 'Incomplete M2-003 evidence.' }
        foreach ($mode in @('windows','linux')) {
            if ($record.runs.$mode.exit_code -ne 0 -or $record.runs.$mode.corpus_sha256 -cne 'e575141145c91cf2fc2b97f11bd46f4d1ef0021e6da324a47e06657225adbffc') { throw 'Incomplete or changed semantic campaign.' }
        }
        $required = @('crates/anvl-wasm/Cargo.toml', 'semantics/independent/m1f_model.py')
        # Historical closure must enumerate the same revision whose bytes it checks.
        # A later test belongs to its own evidence, not a retroactive M2-003 claim.
        if ([string]$record.evidence_revision -cnotmatch '^[0-9a-f]{40}$') { throw 'Historical evidence revision is invalid.' }
        $historicalSources = @(& git -C $repoRoot ls-tree -r --name-only $record.evidence_revision -- crates/anvl-wasm/src crates/anvl-wasm/tests)
        if ($LASTEXITCODE -ne 0 -or $historicalSources.Count -eq 0) { throw 'Historical source inventory is unavailable.' }
        $required += @($historicalSources | Where-Object { $_ -cmatch '\.rs$' })
        $required += @('check.ps1','compare.py','execute.cjs','measure.ps1') | ForEach-Object { 'experiments/wasm-validation-001/' + $_ }
        foreach ($path in $required) { if ($null -eq $record.input_hashes.PSObject.Properties[$path]) { throw "Missing M2-003 evidence input: $path" } }
        $upstream = Get-Content -Raw (Join-Path $repoRoot 'experiments/wasm-emitter-001/results.json') | ConvertFrom-Json
        if ($upstream.status -cne 'validated') { throw 'Missing prerequisite emitter evidence.' }
        foreach ($evidence in @($upstream, $record)) {
            foreach ($binding in $evidence.input_hashes.PSObject.Properties) {
                if ((Get-HistoricalSha256 $evidence $binding.Name) -cne $binding.Value) { throw "Stale M2-003 prerequisite/input: $($binding.Name)" }
            }
        }
    }
    Assert-RecordedEvidence $results
    foreach ($mutation in @('stale', 'missing', 'incomplete', 'invalid_revision', 'missing_revision')) {
        $bad = $results | ConvertTo-Json -Depth 50 | ConvertFrom-Json
        switch ($mutation) {
            'stale' { $bad.input_hashes.'crates/anvl-wasm/src/lib.rs' = 'sha256:' + ('0' * 64) }
            'missing' { $bad.input_hashes.PSObject.Properties.Remove('crates/anvl-wasm/tests/campaign.rs') }
            'incomplete' { $bad.observations.wrong_code_controls = 0 }
            'invalid_revision' { $bad.evidence_revision = 'HEAD' }
            'missing_revision' { $bad.evidence_revision = '0' * 40 }
        }
        $rejected = $false
        try { Assert-RecordedEvidence $bad } catch { $rejected = $true }
        if (-not $rejected) { throw "Recorded-evidence negative control escaped: $mutation" }
    }
    Write-Host 'M2-003 historical input closure and recorded engine evidence verified; five negative controls detected. Later source files are covered by their own live tests/evidence. External engines are not rerun in this mode.'
    exit 0
}
$runtimeRelative = if ($LinuxRuntime) { 'target/m2-gate/tools/wasmtime-linux/wasmtime-v48.0.1-x86_64-linux/wasmtime' } else { 'target/m2-gate/tools/wasmtime/wasmtime-v48.0.1-x86_64-windows/wasmtime.exe' }
$expectedRuntime = if ($LinuxRuntime) { '5a61e28214e31c2a52154103407bae5265a36732b3af502609e5ffe19f249463' } else { '330d446f804341e3c3614c871b928ddb2813a37c37f78039ad10de87c16138c4' }
$runtime = Join-Path $repoRoot $runtimeRelative
if (-not (Test-Path -LiteralPath $runtime -PathType Leaf) -or (Get-FileHash -Algorithm SHA256 -LiteralPath $runtime).Hash.ToLowerInvariant() -cne $expectedRuntime) { throw 'Missing or altered pinned Wasmtime; this is not a skip.' }
$runRoot = Join-Path $repoRoot ('target/m2-validation-' + [Guid]::NewGuid().ToString('N'))
$null = New-Item -ItemType Directory -Path $runRoot
$oldCorpus = $env:ANVL_WASM_VALIDATION_CORPUS
$env:ANVL_WASM_VALIDATION_CORPUS = $runRoot
try {
    & cargo test --locked --offline -p anvl-wasm --test validation --test campaign -- --nocapture
    if ($LASTEXITCODE -ne 0) { throw 'Wasm validation/campaign generation failed.' }
    $mode = if ($LinuxRuntime) { 'linux' } else { 'windows' }
    & python (Join-Path $PSScriptRoot 'compare.py') $runRoot $runtime $mode
    if ($LASTEXITCODE -ne 0) { throw 'Independent model / engine comparison failed.' }
    Write-Host "Retained validation artifacts: $runRoot"
} finally { $env:ANVL_WASM_VALIDATION_CORPUS = $oldCorpus }
exit 0
