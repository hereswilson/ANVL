param()
$ErrorActionPreference = 'Stop'
$repoRoot = Split-Path -Parent (Split-Path -Parent $PSScriptRoot)

function Require([bool]$Condition, [string]$Message) {
    if (-not $Condition) { throw $Message }
}

function Hash([string]$Path) {
    'sha256:' + (Get-FileHash -LiteralPath (Join-Path $repoRoot $Path) -Algorithm SHA256).Hash.ToLowerInvariant()
}

function Hash-AtRevision([string]$Revision, [string]$Path) {
    Require ($Revision -cmatch '^[0-9a-f]{40}$') 'Historical evidence revision is invalid.'
    $lines = @(& git -C $repoRoot show "$Revision`:$Path" 2>$null)
    Require ($LASTEXITCODE -eq 0) "Historical evidence input is unavailable: $Revision`:$Path"
    $bytes = [Text.Encoding]::UTF8.GetBytes(($lines -join "`n") + "`n")
    'sha256:' + [Convert]::ToHexString([Security.Cryptography.SHA256]::HashData($bytes)).ToLowerInvariant()
}

function Check-SourceControls([string]$Windows, [string]$Linux, [string]$Worker) {
    $windowsTokens = @(
        'InitializeProcThreadAttributeList(IntPtr.Zero, 3',
        'Attribute(attributes, ATTR_HANDLE_LIST',
        'Attribute(attributes, ATTR_JOB_LIST',
        'Attribute(attributes, ATTR_SECURITY_CAPABILITIES',
        'JOB_ACTIVE_PROCESS | JOB_PROCESS_MEMORY | JOB_MEMORY | JOB_KILL_ON_CLOSE',
        'ActiveProcessLimit = 1',
        '256UL * 1024 * 1024',
        'CPU_ENABLE | CPU_HARD_CAP'
    )
    foreach ($token in $windowsTokens) { Require $Windows.Contains($token, [StringComparison]::Ordinal) "Missing Windows containment control: $token" }
    Require (-not $Windows.Contains('AssignProcessToJobObject', [StringComparison]::Ordinal)) 'Windows launcher reintroduced start-then-assign escape race.'

    $linuxTokens = @(
        'if not shutil.which(args.bwrap) or not shutil.which("systemd-run"):',
        'MemoryMax=268435456', 'MemorySwapMax=0', 'CPUQuota=100%',
        "TasksMax={2 if probe or mode in {'--preflight', '--preflight-measured'} else 3}", 'RuntimeMaxSec=5s', 'NoNewPrivileges=yes',
        '--die-with-parent', '--unshare-all', '--unshare-user', '--disable-userns',
        '--assert-userns-disabled', '--clearenv', '--ro-bind'
    )
    foreach ($token in $linuxTokens) { Require $Linux.Contains($token, [StringComparison]::Ordinal) "Missing Ubuntu containment control: $token" }
    Require $Linux.Contains('MAX_OUTPUT = 64 * 1024', [StringComparison]::Ordinal) 'Missing bounded supervisor output.'
    Require $Linux.Contains('child_stderr=', [StringComparison]::Ordinal) 'Contained-process stderr is absent from failure diagnostics.'
    Require $Linux.Contains('worker_arg=', [StringComparison]::Ordinal) 'Worker-path failures omit the supplied path.'
    Require $Linux.Contains('resolved=', [StringComparison]::Ordinal) 'Worker-path failures omit the resolved path.'
    Require $Linux.Contains('is_file=', [StringComparison]::Ordinal) 'Worker-path failures omit file identity.'
    Require $Linux.Contains('executable=', [StringComparison]::Ordinal) 'Worker-path failures omit executable status.'
    Require $Linux.Contains('mode=', [StringComparison]::Ordinal) 'Worker-path failures omit the observed mode.'
    Require $Worker.Contains('const MAX_INPUT: u64 = 2 * 1024 * 1024;', [StringComparison]::Ordinal) 'Missing bounded worker input.'
}

function Check-Record($Record) {
    Require ([string]$Record.evidence_revision -cmatch '^[0-9a-f]{40}$') 'M2-005 evidence is not bound to an immutable revision.'
    Require ($Record.schema -ceq 'anvl-restricted-host-implementation-results/1') 'Wrong restricted-host implementation schema.'
    Require ($Record.task_id -ceq 'M2-005' -and $Record.status -ceq 'validated-bounded-M2-005') 'M2-005 is not recorded complete at its bounded scope.'
    Require ($Record.authority.decision -ceq '0042' -and $Record.authority.owner_approved) 'Decision 0042 approval is absent.'
    Require ($Record.authority.decision_sha256 -ceq (Hash-AtRevision $Record.evidence_revision 'spec/decisions/0042-capability-sealed-restricted-host.md')) 'Decision 0042 binding is stale.'
    Require ($Record.authority.proposal_sha256 -ceq (Hash 'experiments/restricted-host-001/proposal.md')) 'Approved proposal binding is stale.'

    $required = @(
        'Cargo.lock', 'Cargo.toml', 'supply-chain/sbom.spdx.json',
        'crates/anvl-host/Cargo.toml', 'crates/anvl-host/src/lib.rs', 'crates/anvl-host/src/main.rs', 'crates/anvl-host/src/engines.rs',
        'crates/anvl-host/tests/contract.rs', 'crates/anvl-host/tests/worker_protocol.rs',
        'crates/anvl-wasm/src/lib.rs', 'crates/anvl-wasm/src/restricted_admission.rs',
        'experiments/restricted-host-001/WindowsSealedLauncher.cs', 'experiments/restricted-host-001/windows-host-check.ps1',
        'experiments/restricted-host-001/linux-host-check.py', 'experiments/restricted-host-001/run-implementation.ps1',
        'tools/build-restricted-host.ps1', 'spec/decisions/0042-capability-sealed-restricted-host.md',
        'spec/schemas/m2-restricted-capability-grant.schema.json', 'spec/schemas/m2-restricted-host-profile.schema.json',
        'spec/schemas/m2-host-request.schema.json', 'spec/schemas/m2-host-control.schema.json',
        'spec/schemas/m2-host-worker.schema.json', 'spec/schemas/m2-host-preflight.schema.json', 'spec/schemas/m2-host-result.schema.json'
    )
    Require ((@($Record.input_hashes.PSObject.Properties.Name | Sort-Object) -join ',') -ceq (@($required | Sort-Object) -join ',')) 'Incomplete M2-005 implementation input closure.'
    foreach ($path in $required) { Require ($Record.input_hashes.$path -ceq (Hash-AtRevision $Record.evidence_revision $path)) "M2-005 historical input mismatch: $path" }

    $live = $Record.live_campaign
    Require ($live.schema -ceq 'anvl-restricted-host-live-results/1' -and $live.record_count -eq 48) 'Incomplete live restricted-host campaign.'
    Require ($live.public_schema_validated -and $live.missing_containment_failed_closed) 'Public result or fail-closed containment control failed.'
    $expectedClasses = [ordered]@{ cancelled=2; capability_denied=2; capability_revoked=4; deadline_exceeded=4; fuel_exhausted=4; guest_trap=4; language_panic=4; protocol_violation=6; resource_exhausted=4; success=10; worker_crash=4 }
    Require ((@($live.class_counts.PSObject.Properties.Name | Sort-Object) -join ',') -ceq (@($expectedClasses.Keys | Sort-Object) -join ',')) 'Failure taxonomy coverage is incomplete.'
    foreach ($name in $expectedClasses.Keys) { Require ($live.class_counts.$name -eq $expectedClasses[$name]) "Wrong live count for $name." }
    Require ((@($live.platforms) -join ',') -ceq 'windows,ubuntu') 'Wrong live platform pair.'
    Require ((@($live.engines) -join ',') -ceq 'wasmtime-48.0.1,wasmi-1.1.0') 'Wrong independent engine pair.'
    Require (@($live.maximum_profile).Count -eq 4) 'Maximum profile was not exercised on every platform/engine pair.'
    foreach ($run in $live.maximum_profile) {
        Require ($run.class -ceq 'success' -and $run.elapsed_ms -lt 1000) 'Maximum profile missed its one-second stopping rule.'
        Require ($run.peak_worker_memory_bytes -gt 0 -and $run.peak_worker_memory_bytes -lt 134217728) 'Maximum profile lacks at least 2x memory headroom.'
        if ($run.platform -ceq 'ubuntu') { Require ($run.cpu_ns -gt 0) 'Ubuntu cgroup CPU accounting is absent.' }
    }

    Require ($Record.tests.contract_cases -eq 9 -and $Record.tests.worker_protocol_cases -eq 7) 'Focused Rust host test evidence is incomplete.'
    Require ($Record.tests.compiler_corpus_cases -eq 1028 -and $Record.tests.completed_engine_observations -eq 1026 -and $Record.tests.exhaustion_outcomes -eq 2) 'Compiler-derived corpus evidence is incomplete.'
    Require ($Record.tests.tdd_regressions.Count -ge 6) 'TDD regression history is incomplete.'

    Require ($Record.supply_chain.cargo_audit_version -ceq '0.22.2' -and $Record.supply_chain.advisory_count -eq 1239) 'Pinned RustSec audit evidence is incomplete.'
    Require (-not $Record.supply_chain.vulnerabilities_found -and $Record.supply_chain.vulnerability_count -eq 0 -and $Record.supply_chain.warning_count -eq 0) 'RustSec audit is not clean.'
    Require ($Record.supply_chain.locked_dependencies -eq 144 -and $Record.supply_chain.sbom_external_packages -eq 130) 'Dependency/SBOM counts are stale.'
    Require ($Record.supply_chain.host_closure_unique_nodes -eq 116) 'Host dependency closure count is stale.'
    Require ($Record.static_builds.windows.linkage -ceq 'static-crt-no-vcruntime' -and $Record.static_builds.ubuntu.linkage -ceq 'static-pie') 'Static distribution evidence is incomplete.'
    Require ($Record.security_controls.mutation_controls_detected -ge 25) 'Security/evidence mutation score is incomplete.'
}

$recordText = Get-Content -Raw -LiteralPath (Join-Path $PSScriptRoot 'implementation-results.json')
$record = $recordText | ConvertFrom-Json
& (Join-Path $repoRoot 'tools/immutable-revision-check.ps1') -Revision $record.evidence_revision
Check-Record $record

$windows = Get-Content -Raw -LiteralPath (Join-Path $PSScriptRoot 'WindowsSealedLauncher.cs')
$linux = Get-Content -Raw -LiteralPath (Join-Path $PSScriptRoot 'linux-host-check.py')
$worker = Get-Content -Raw -LiteralPath (Join-Path $repoRoot 'crates/anvl-host/src/main.rs')
Check-SourceControls $windows $linux $worker

foreach ($mutation in @('stale-input','short-campaign','missing-fail-closed','missing-failure-class','lost-headroom','advisory','short-corpus')) {
    $copy = $recordText | ConvertFrom-Json
    switch ($mutation) {
        'stale-input' { $copy.input_hashes.'Cargo.lock' = 'sha256:' + ('0' * 64) }
        'short-campaign' { $copy.live_campaign.record_count = 47 }
        'missing-fail-closed' { $copy.live_campaign.missing_containment_failed_closed = $false }
        'missing-failure-class' { $copy.live_campaign.class_counts.worker_crash = 0 }
        'lost-headroom' { $copy.live_campaign.maximum_profile[0].peak_worker_memory_bytes = 134217728 }
        'advisory' { $copy.supply_chain.vulnerabilities_found = $true }
        'short-corpus' { $copy.tests.compiler_corpus_cases = 1027 }
    }
    $rejected = $false
    try { Check-Record $copy } catch { $rejected = $true }
    Require $rejected "M2-005 evidence mutation escaped: $mutation"
}

$controlMutations = 0
foreach ($target in @(
    @{ part='windows'; token='Attribute(attributes, ATTR_HANDLE_LIST' },
    @{ part='windows'; token='Attribute(attributes, ATTR_JOB_LIST' },
    @{ part='windows'; token='Attribute(attributes, ATTR_SECURITY_CAPABILITIES' },
    @{ part='windows'; token='CPU_ENABLE | CPU_HARD_CAP' },
    @{ part='windows'; token='256UL * 1024 * 1024' },
    @{ part='linux'; token='MemoryMax=268435456' },
    @{ part='linux'; token='MemorySwapMax=0' },
    @{ part='linux'; token='CPUQuota=100%' },
    @{ part='linux'; token="TasksMax={2 if probe or mode in {'--preflight', '--preflight-measured'} else 3}" },
    @{ part='linux'; token='--unshare-all' },
    @{ part='linux'; token='--disable-userns' },
    @{ part='linux'; token='--ro-bind' },
    @{ part='linux'; token='MAX_OUTPUT = 64 * 1024' },
    @{ part='worker'; token='const MAX_INPUT: u64 = 2 * 1024 * 1024;' }
)) {
    $badWindows, $badLinux, $badWorker = $windows, $linux, $worker
    switch ($target.part) {
        'windows' { $badWindows = $windows.Replace($target.token, '') }
        'linux' { $badLinux = $linux.Replace($target.token, '') }
        'worker' { $badWorker = $worker.Replace($target.token, '') }
    }
    $rejected = $false
    try { Check-SourceControls $badWindows $badLinux $badWorker } catch { $rejected = $true }
    Require $rejected "Containment mutation escaped: $($target.token)"
    $controlMutations++
}

# The campaign counts describe its hash-checked inventory. The aggregate checks
# the live inventory separately with tools/supply-chain-check.ps1.
$sbom = (& git -C $repoRoot show "$($record.evidence_revision):supply-chain/sbom.spdx.json") | ConvertFrom-Json
Require ($LASTEXITCODE -eq 0) 'Campaign SPDX inventory is unavailable.'
Require ($sbom.packages.Count -eq 131 -and $sbom.relationships.Count -eq 131) 'SPDX SBOM closure is incomplete.'
Write-Output "M2-005 historical evidence verified at its immutable revision; current containment controls and $($controlMutations + 7 + 6) mutation controls also pass."
