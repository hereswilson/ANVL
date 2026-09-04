param([switch]$SourceOnly, [switch]$NativeOnly, [switch]$RecordedEvidenceOnly)
$ErrorActionPreference = 'Stop'
$repoRoot = Split-Path -Parent (Split-Path -Parent $PSScriptRoot)
Set-Location $repoRoot
if ($SourceOnly -and $NativeOnly) { throw 'Choose SourceOnly or NativeOnly, not both.' }
if ($RecordedEvidenceOnly) {
    $record = Get-Content -Raw (Join-Path $PSScriptRoot 'results.json') | ConvertFrom-Json
    if ($record.status -cne 'validated' -or $record.task_id -cne 'M2-004') { throw 'M2-004 completion evidence is not current.' }
    function Get-HistoricalSha256([string]$Path) {
        if ([string]$record.evidence_revision -cnotmatch '^[0-9a-f]{40}$') { throw 'M2-004 evidence revision is invalid.' }
        $lines = @(& git -C $repoRoot show "$($record.evidence_revision)`:$Path" 2>$null)
        if ($LASTEXITCODE -ne 0) { throw "Historical M2-004 input is unavailable: $Path" }
        $bytes = [Text.Encoding]::UTF8.GetBytes(($lines -join "`n") + "`n")
        return 'sha256:' + [Convert]::ToHexString([Security.Cryptography.SHA256]::HashData($bytes)).ToLowerInvariant()
    }
    function Assert-SourceCoreEvidence($slice) {
        if ($slice.status -cne 'validated-partial' -or $slice.independent_cases -ne 1036 -or $slice.wasm32_cases -ne 518) { throw 'Missing source/Core slice evidence.' }
        $required = @('crates/anvl-type/src/lib.rs', 'crates/anvl-elaborate/src/lib.rs', 'crates/anvl-elaborate/src/pipeline.rs', 'crates/anvl-elaborate/tests/inout.rs', 'crates/anvl-elaborate/tests/source_elaboration.rs', 'crates/anvl-wasm/src/lib.rs', 'crates/anvl-wasm/src/component_core.rs', 'crates/anvl-wasm/tests/component_source.rs', 'crates/anvl-wasm/tests/component_core.rs', 'crates/anvl-wasm/tests/common/mod.rs', 'semantics/independent/m1f_model.py', 'experiments/component-projection-001/check.ps1', 'experiments/component-projection-001/check-source.py', 'experiments/component-projection-001/execute-core.cjs')
        foreach ($path in $required) {
            if ($null -eq $slice.input_hashes.PSObject.Properties[$path]) { throw "Missing source/Core input: $path" }
        }
        foreach ($binding in $slice.input_hashes.PSObject.Properties) {
            if ((Get-HistoricalSha256 $binding.Name) -cne $binding.Value) { throw "Stale Component source/Core evidence: $($binding.Name)" }
        }
    }
    Assert-SourceCoreEvidence $record.source_core_validation
    foreach ($fault in @('missing','stale','incomplete')) {
        $bad = $record.source_core_validation | ConvertTo-Json -Depth 50 | ConvertFrom-Json
        switch ($fault) {
            'missing' { $bad.input_hashes.PSObject.Properties.Remove('crates/anvl-wasm/src/component_core.rs') }
            'stale' { $bad.input_hashes.'crates/anvl-type/src/lib.rs' = 'sha256:' + ('0' * 64) }
            'incomplete' { $bad.wasm32_cases = 0 }
        }
        $rejected = $false
        try { Assert-SourceCoreEvidence $bad } catch { $rejected = $true }
        if (-not $rejected) { throw "Source/Core evidence control escaped: $fault" }
    }
    function Assert-HostEvidence($slice) {
        if ($slice.status -cne 'validated-Core-prerequisite' -or $slice.independent_cases -ne 1028 -or $slice.native_cases -ne 1032) { throw 'Missing host prerequisite evidence.' }
        $required = @('crates/anvl-wasm/tests/component_host.rs', 'crates/anvl-wasm/src/lib.rs', 'crates/anvl-wasm/src/component_core.rs', 'crates/anvl-wasm/tests/common/mod.rs', 'semantics/independent/m1f_model.py')
        $required += @('check.ps1','check-host.py','trace_host.py','test-host.py','native_runtime.py','test-native.py','execute-native.py','prepare-host.ps1','host-research.md','host-tools.json') | ForEach-Object { 'experiments/component-projection-001/' + $_ }
        foreach ($path in $required) { if ($null -eq $slice.input_hashes.PSObject.Properties[$path]) { throw "Missing host input: $path" } }
        foreach ($binding in $slice.input_hashes.PSObject.Properties) {
            if ((Get-HistoricalSha256 $binding.Name) -cne $binding.Value) { throw "Stale host evidence: $($binding.Name)" }
        }
        foreach ($mode in @('windows','ubuntu')) {
            if ($slice.runs.$mode.exit_code -ne 0 -or $slice.runs.$mode.completed_full_observations -ne 2062 -or $slice.runs.$mode.host_omission_mutations_detected -ne 4) { throw 'Missing native host execution evidence.' }
        }
    }
    Assert-HostEvidence $record.host_validation
    foreach ($fault in @('missing','stale','incomplete')) {
        $bad = $record.host_validation | ConvertTo-Json -Depth 50 | ConvertFrom-Json
        switch ($fault) {
            'missing' { $bad.input_hashes.PSObject.Properties.Remove('experiments/component-projection-001/native_runtime.py') }
            'stale' { $bad.input_hashes.'crates/anvl-wasm/tests/component_host.rs' = 'sha256:' + ('0' * 64) }
            'incomplete' { $bad.runs.ubuntu.host_omission_mutations_detected = 0 }
        }
        $rejected = $false
        try { Assert-HostEvidence $bad } catch { $rejected = $true }
        if (-not $rejected) { throw "Host evidence control escaped: $fault" }
    }
    function Assert-TypedEvidence($slice) {
        if ($slice.status -cne 'validated-component-admission-and-artifact' -or $slice.independent_boundary_cases -ne 12 -or
            $slice.admission.compiler_generated_components_per_platform -ne 1038 -or $slice.admission.structural_mutations_detected -ne 16 -or
            $slice.artifacts.valid_builds_per_platform -ne 2 -or $slice.artifacts.mutations_detected_per_platform -ne 4) { throw 'Missing typed/admission/artifact evidence.' }
        $required = @('Cargo.lock', 'Cargo.toml', 'crates/anvl-wasm/Cargo.toml', 'crates/anvl-wasm/src/component.rs', 'crates/anvl-wasm/src/component_admission.rs', 'crates/anvl-wasm/src/main.rs', 'crates/anvl-wasm/tests/component.rs', 'crates/anvl-wasm/tests/support/component_mutants.rs')
        $required += @('check.ps1','check-wit.py','check-artifact.py','test-artifact.ps1','test-component.py','component_runtime.py','execute-component.py','prepare-wit.ps1','host-tools.json') | ForEach-Object { 'experiments/component-projection-001/' + $_ }
        foreach ($path in $required) { if ($null -eq $slice.input_hashes.PSObject.Properties[$path]) { throw "Missing typed input: $path" } }
        foreach ($binding in $slice.input_hashes.PSObject.Properties) {
            if ((Get-HistoricalSha256 $binding.Name) -cne $binding.Value) { throw "Stale typed evidence: $($binding.Name)" }
        }
        foreach ($mode in @('windows','ubuntu')) {
            $run = $slice.runs.$mode
            if ($run.exit_code -ne 0 -or $run.completed_full_observations -ne 2062 -or $run.distinct_component_wit_pairs -ne 17 -or $run.valid_wit_mismatches_detected -ne 68 -or $run.typed_mutations_detected.runtime_invalid_abi -ne 6 -or $run.typed_mutations_detected.observation_invalid_abi -ne 4 -or $run.typed_mutations_detected.complete_but_wrong -ne 10 -or $run.actual_artifact_builds -ne 2 -or $run.artifact_mutations_detected -ne 4) { throw 'Incomplete typed execution/admission evidence.' }
        }
    }
    Assert-TypedEvidence $record.typed_validation
    foreach ($fault in @('missing','stale','incomplete')) {
        $bad = $record.typed_validation | ConvertTo-Json -Depth 50 | ConvertFrom-Json
        switch ($fault) {
            'missing' { $bad.input_hashes.PSObject.Properties.Remove('crates/anvl-wasm/src/component.rs') }
            'stale' { $bad.input_hashes.'experiments/component-projection-001/check-wit.py' = 'sha256:' + ('0' * 64) }
            'incomplete' { $bad.runs.ubuntu.typed_mutations_detected.runtime_invalid_abi = 0 }
        }
        $rejected = $false
        try { Assert-TypedEvidence $bad } catch { $rejected = $true }
        if (-not $rejected) { throw "Typed evidence control escaped: $fault" }
    }
    Write-Host 'M2-004 source/Core/host/typed/admission/artifact input bindings verified; 9 freshness controls detected.'
    exit 0
}
$runRoot = Join-Path $repoRoot ('target/m2-component-source-' + [Guid]::NewGuid().ToString('N'))
$null = New-Item -ItemType Directory -Path $runRoot
$oldCorpus = $env:ANVL_COMPONENT_SOURCE_CORPUS
$oldTarget = $env:CARGO_TARGET_DIR
$env:ANVL_COMPONENT_SOURCE_CORPUS = $runRoot
if (-not $IsWindows) { $env:CARGO_TARGET_DIR = Join-Path $repoRoot 'target/m2-component-linux' }
try {
    & cargo test --locked --offline -p anvl-elaborate
    if ($LASTEXITCODE -ne 0) { throw 'Checked source regression failed.' }
    & cargo test --locked --offline -p anvl-wasm --test component_source --test component_core --test component_host --test component -- --nocapture
    if ($LASTEXITCODE -ne 0) { throw 'Component Core regression failed.' }
    $corpus = Join-Path $runRoot 'checked-source.json'
    $pythonCommand = if ($IsWindows) { 'python' } else { 'python3' }
    $boundaryCorpus = Join-Path $runRoot 'component-boundary.json'
    & $pythonCommand (Join-Path $PSScriptRoot 'check-source.py') $corpus $boundaryCorpus
    if ($LASTEXITCODE -ne 0) { throw 'Independent source comparison failed.' }
    $hostCorpus = Join-Path $runRoot 'host-ssa.json'
    & $pythonCommand (Join-Path $PSScriptRoot 'check-host.py') $hostCorpus
    if ($LASTEXITCODE -ne 0) { throw 'Independent host comparison failed.' }
    & $pythonCommand (Join-Path $PSScriptRoot 'test-host.py')
    if ($LASTEXITCODE -ne 0) { throw 'Host policy regression failed.' }
    if (-not $SourceOnly) {
        $witTool = if ($IsWindows) { 'target/m2-gate/tools/wasm-tools/wasm-tools-1.258.0-x86_64-windows/wasm-tools.exe' } else { 'target/m2-component-host-tools/wasm-tools-1.258.0-x86_64-linux/wasm-tools' }
        $witHash = if ($IsWindows) { 'c04da4981b66aa92f56d71a5f033f86265273b42f27724fb5a3c3638306fe991' } else { '282e0014d38daf233cb10fb92815813b339e2b7f8b4734f6698f0176c7d99424' }
        & cargo build --locked --offline -p anvl-wasm --release
        if ($LASTEXITCODE -ne 0) { throw 'Actual Component artifact producer build failed.' }
        $targetRoot = if ([string]::IsNullOrEmpty($env:CARGO_TARGET_DIR)) { Join-Path $repoRoot 'target' } else { $env:CARGO_TARGET_DIR }
        $producer = Join-Path $targetRoot ('release/anvl-wasm' + $(if ($IsWindows) { '.exe' } else { '' }))
        & (Join-Path $PSScriptRoot 'test-artifact.ps1') -Producer $producer -WitTool (Join-Path $repoRoot $witTool) -WitHash $witHash -RunRoot $runRoot
        & $pythonCommand (Join-Path $PSScriptRoot 'check-wit.py') $witTool $witHash $corpus $hostCorpus $boundaryCorpus
        if ($LASTEXITCODE -ne 0) { throw 'Independent Component/WIT closure comparison failed.' }
        & $pythonCommand (Join-Path $PSScriptRoot 'test-component.py') $corpus $boundaryCorpus
        if ($LASTEXITCODE -ne 0) { throw 'Typed boundary regression failed.' }
        & $pythonCommand (Join-Path $PSScriptRoot 'execute-component.py') $corpus $hostCorpus
        if ($LASTEXITCODE -ne 0) { throw 'Typed full-observation comparison failed.' }
        & $pythonCommand (Join-Path $PSScriptRoot 'test-native.py')
        if ($LASTEXITCODE -ne 0) { throw 'Native engine boundary regression failed.' }
        & $pythonCommand (Join-Path $PSScriptRoot 'execute-native.py') $corpus $hostCorpus
        if ($LASTEXITCODE -ne 0) { throw 'Native full-observation comparison failed.' }
        if (-not $NativeOnly) {
            & node (Join-Path $PSScriptRoot 'execute-core.cjs') $corpus
            if ($LASTEXITCODE -ne 0) { throw 'V8 semantic Core comparison failed.' }
        }
    }
    Write-Host "M2-004 source/Core/host, typed projection, nested admission and actual artifact checks passed. Native platform: $([Environment]::OSVersion.Platform). SourceOnly (no engine execution/artifact test): $SourceOnly. NativeOnly (no V8): $NativeOnly"
    Write-Host "Retained corpus: $corpus"
} finally {
    $env:ANVL_COMPONENT_SOURCE_CORPUS = $oldCorpus
    $env:CARGO_TARGET_DIR = $oldTarget
}
exit 0
