param([switch]$RecordedEvidenceOnly)
$ErrorActionPreference = 'Stop'

function Require([bool]$Condition, [string]$Message) {
    if (-not $Condition) { throw $Message }
}

function Reject([scriptblock]$Case, [string]$Message) {
    $rejected = $false
    try { & $Case } catch { $rejected = $true }
    Require $rejected $Message
}

$repoRoot = Split-Path -Parent (Split-Path -Parent $PSScriptRoot)
$controller = Join-Path $repoRoot 'tools/portable-hardware.ps1'
$workflow = Join-Path $repoRoot '.github/workflows/m2-portability.yml'
$armCampaign = Join-Path $repoRoot 'experiments/portable-hardware-001/run-arm-containment.ps1'
$remoteEvidence = Join-Path $repoRoot 'experiments/portable-hardware-001/remote-run-results.json'
Require (Test-Path -LiteralPath $controller -PathType Leaf) 'Missing M2-006 portability controller.'
$armCampaignText = Get-Content -Raw -LiteralPath $armCampaign
Require ($armCampaignText.Contains('$worker, $probeTool, $requestTool =', [StringComparison]::Ordinal)) 'ARM probe path can collide with the case-insensitive Probe switch.'
Require ($armCampaignText.Contains('$binary = if ($Probe) { $probeTool } else { $worker }', [StringComparison]::Ordinal)) 'ARM probe dispatch can resolve the Probe switch as the executable path.'
Require ($armCampaignText.Contains('& chmod 0555 $worker $probeTool $requestTool', [StringComparison]::Ordinal)) 'ARM tools do not receive an explicit sealed executable mode.'
Require ($armCampaignText.Contains("environment='linux-controlled'", [StringComparison]::Ordinal)) 'ARM probes do not request the approved Linux environment contract.'
Require ($armCampaignText.Contains('attempted_count = $attemptedCount', [StringComparison]::Ordinal)) 'ARM failure artifacts omit the attempted-case count.'
Require ($armCampaignText.Contains('current_case = $currentCase', [StringComparison]::Ordinal)) 'ARM failure artifacts omit the active case.'
Require ($armCampaignText.Contains('runtime_diagnostics = $runtimeDiagnostics', [StringComparison]::Ordinal)) 'ARM failure artifacts omit runtime identity and mode diagnostics.'
Require ($armCampaignText.Contains('ANVL_ARM_CASE_START', [StringComparison]::Ordinal) -and $armCampaignText.Contains('ANVL_ARM_CASE_PASS', [StringComparison]::Ordinal)) 'ARM job logs omit bounded per-case trace markers.'
. $controller

$remote = Get-Content -Raw -LiteralPath $remoteEvidence | ConvertFrom-Json
Assert-AnvlRemoteRunEvidence -Record $remote
foreach ($mutation in @('commit', 'conclusion', 'artifact', 'containment', 'permission', 'verifier', 'actions')) {
    $badRemote = $remote | ConvertTo-Json -Depth 20 | ConvertFrom-Json
    switch ($mutation) {
        commit { $badRemote.run.commit = 'b0d00e4344f3b20b43225d825edbc359e13bee2f' }
        conclusion { $badRemote.run.conclusion = 'failure' }
        artifact { $badRemote.artifacts[0].digest = 'sha256:' + ('0' * 64); $badRemote.artifacts[1].digest = 'sha256:' + ('0' * 64) }
        containment { $badRemote.campaign.arm64_containment.passed_cases = 23 }
        permission { $badRemote.workflow_controls.permissions = 'contents:write' }
        verifier { $badRemote.campaign.independent_verifier.input_artifacts_downloaded = 6 }
        actions { $badRemote.workflow_controls.actions_policy_after_evidence_capture = 'enabled' }
    }
    Reject { Assert-AnvlRemoteRunEvidence -Record $badRemote } "Remote evidence mutation escaped: $mutation"
}

$commit = '0123456789abcdef0123456789abcdef01234567'
$arm = [pscustomobject]@{
    schema = 'anvl-native-architecture/1'; host_id = 'aarch64'; repository = 'hereswilson/ANVL'
    repository_private = $true; commit = $commit; runner_arch = 'ARM64'; uname_machine = 'aarch64'
    rustc_host = 'aarch64-unknown-linux-gnu'; worker_file = 'ELF 64-bit LSB pie executable, ARM aarch64'
    qemu_aarch64_binfmt = $false; runner_image = 'ubuntu24'; runner_image_version = '20260901.1.0'
    kernel = 'Linux 6.11'; cpu_model = 'Neoverse'; virtualization = 'provider-operated-github-hosted-vm'
}
$x86 = $arm.PSObject.Copy()
$x86.host_id = 'x86_64'; $x86.runner_arch = 'X64'; $x86.uname_machine = 'x86_64'
$x86.rustc_host = 'x86_64-unknown-linux-gnu'; $x86.worker_file = 'ELF 64-bit LSB pie executable, x86-64'

Assert-AnvlNativeArchitecture -Manifest $arm -ExpectedHost aarch64 -Commit $commit
Assert-AnvlNativeArchitecture -Manifest $x86 -ExpectedHost x86_64 -Commit $commit
foreach ($mutation in @('runner', 'uname', 'rustc', 'worker', 'qemu', 'private', 'commit')) {
    $bad = $arm | ConvertTo-Json -Depth 10 | ConvertFrom-Json
    switch ($mutation) {
        runner { $bad.runner_arch = 'X64' }
        uname { $bad.uname_machine = 'x86_64' }
        rustc { $bad.rustc_host = 'x86_64-unknown-linux-gnu' }
        worker { $bad.worker_file = 'ELF 64-bit LSB, x86-64' }
        qemu { $bad.qemu_aarch64_binfmt = $true }
        private { $bad.repository_private = $false }
        commit { $bad.commit = '1123456789abcdef0123456789abcdef01234567' }
    }
    Reject { Assert-AnvlNativeArchitecture -Manifest $bad -ExpectedHost aarch64 -Commit $commit } "Architecture mutation escaped: $mutation"
}

$runRoot = Join-Path $repoRoot ('target/m2-portability-test-' + [Guid]::NewGuid().ToString('N'))
$null = New-Item -ItemType Directory -Path $runRoot
try {
    function New-SyntheticArtifact([string]$Path, [string]$Projection, [string]$Builder) {
        $null = New-Item -ItemType Directory -Path $Path
        $roles = @('source','semantic_graph','core_ssa','target','profile','interface','dependency_lock','compiler_configuration','environment','debug','payload')
        if ($Projection -ceq 'component') { $roles += @('semantic_core','wit','adapter','adapter_configuration') }
        $roles += @('producer','provenance')
        $bindings = [ordered]@{}
        foreach ($role in $roles) {
            $content = if ($role -in @('producer','provenance')) { "$role-$Builder" } else { "$Projection-$role" }
            [IO.File]::WriteAllText((Join-Path $Path $role), $content, [Text.UTF8Encoding]::new($false))
            $bindings[$role] = [ordered]@{ sha256 = Get-AnvlSha256 (Join-Path $Path $role); bytes = ([IO.FileInfo](Join-Path $Path $role)).Length }
        }
        $schema = if ($Projection -ceq 'component') { 'anvl-m2-component-artifact/0.1' } else { 'anvl-m2-artifact/0.1' }
        [ordered]@{ schema = $schema; projection = $Projection; specification_graph_hash = 'sha256:' + ('1' * 64); semantic_configuration_hash = 'sha256:' + ('2' * 64); bindings = $bindings } |
            ConvertTo-Json -Depth 10 -Compress | Set-Content -LiteralPath (Join-Path $Path 'manifest.json') -Encoding utf8NoBOM
    }

    $records = @()
    foreach ($builder in @('x86_64','aarch64')) {
        $root = Join-Path $runRoot $builder
        $core = Join-Path $root 'core'; $component = Join-Path $root 'component'
        New-SyntheticArtifact $core 'restricted-core' $builder
        New-SyntheticArtifact $component 'component' $builder
        $records += New-AnvlBuildRecord -BuilderHost $builder -Commit $commit -Architecture ($(if ($builder -ceq 'aarch64') { $arm } else { $x86 })) -CoreDirectory $core -ComponentDirectory $component
    }
    $pair = Test-AnvlBuildPair -Records $records
    Require ($pair.status -ceq 'semantic-builds-identical') 'Synthetic builders did not agree.'

    $cells = @()
    foreach ($builder in @('x86_64','aarch64')) {
        foreach ($runtimeHost in @('x86_64','aarch64')) {
            $cells += [pscustomobject]@{
                schema = 'anvl-portable-cross-result/1'; commit = $commit; builder_host = $builder; runtime_host = $runtimeHost
                core_payload_sha256 = $pair.core_payload_sha256; component_payload_sha256 = $pair.component_payload_sha256
                oracles = [ordered]@{ source = 'sha256:' + ('a' * 64); independent = 'sha256:' + ('a' * 64); ssa = 'sha256:' + ('a' * 64); wasmtime = 'sha256:' + ('a' * 64); wasmi = 'sha256:' + ('a' * 64) }
                component_wasmtime = 'sha256:' + ('a' * 64); status = 'passed'
            }
        }
    }
    $matrix = Test-AnvlCrossingMatrix -Commit $commit -BuildPair $pair -Results $cells
    Require ($matrix.status -ceq 'complete-four-cell-agreement' -and $matrix.cells -eq 4) 'Complete crossing matrix failed.'

    Reject { Test-AnvlCrossingMatrix -Commit $commit -BuildPair $pair -Results $cells[0..2] } 'Missing matrix cell escaped.'
    $bad = @($cells | ForEach-Object { $_ | ConvertTo-Json -Depth 10 | ConvertFrom-Json })
    $bad[0].core_payload_sha256 = 'sha256:' + ('0' * 64)
    Reject { Test-AnvlCrossingMatrix -Commit $commit -BuildPair $pair -Results $bad } 'Artifact substitution escaped.'
    $bad = @($cells | ForEach-Object { $_ | ConvertTo-Json -Depth 10 | ConvertFrom-Json })
    $bad[0].oracles.wasmi = 'sha256:' + ('b' * 64)
    Reject { Test-AnvlCrossingMatrix -Commit $commit -BuildPair $pair -Results $bad } 'Reduced oracle agreement escaped.'

    $workflowText = Get-Content -Raw -LiteralPath $workflow
    $tail = [regex]::Match($workflowText, '(?ms)^          (\$containment = Get-ChildItem.*?)(?=^          \./experiments/portable-hardware-001/implementation-check.ps1)')
    Require $tail.Success 'Missing workflow normalization stage.'
    $normalize = [scriptblock]::Create($tail.Groups[1].Value.Replace('          ', ''))
    foreach ($case in @(
        @{ name='failed'; status='failed'; count=24; reject=$true },
        @{ name='short'; status='passed'; count=23; reject=$true },
        @{ name='passed'; status='passed'; count=24; reject=$false }
    )) {
        $caseRoot = Join-Path $runRoot "normalize-$($case.name)"
        $bundle = Join-Path $caseRoot 'target/m2-verify'
        $null = New-Item -ItemType Directory -Force -Path $bundle
        [ordered]@{ schema='anvl-arm-containment-results/1'; status=$case.status; record_count=$case.count } |
            ConvertTo-Json | Set-Content -LiteralPath (Join-Path $bundle 'arm-containment.json') -Encoding utf8NoBOM
        $rejected = $false
        Push-Location $caseRoot
        try {
            try { & $normalize }
            catch {
                Require ($_.Exception.Message -ceq 'ARM containment subclaim failed closed.') 'Unexpected normalization failure.'
                $rejected = $true
            }
        } finally { Pop-Location }
        Require ($rejected -eq $case.reject) "Wrong normalization outcome: $($case.name)"
        $normalized = Join-Path $bundle 'remote-result.json'
        if ($case.reject) {
            Require (-not (Test-Path -LiteralPath $normalized)) 'Failed containment published an agreement record.'
        } else {
            $value = Get-Content -Raw -LiteralPath $normalized | ConvertFrom-Json
            Require ($value.status -ceq 'four-cell-semantic-component-and-containment-agreement' -and
                $value.containment_status -ceq 'passed') 'Valid containment did not publish the expected agreement record.'
        }
    }

    Test-AnvlPortabilityWorkflow -Path $workflow
    Write-Output 'M2-006 local controller tests passed: synthetic native-identity/artifact/matrix/oracle controls and real workflow normalization for failed, short and passed containment receipts; no native ARM execution.'
} finally {
    $resolvedRunRoot = [IO.Path]::GetFullPath($runRoot)
    $expectedPrefix = [IO.Path]::GetFullPath((Join-Path $repoRoot 'target/m2-portability-test-'))
    Require ($resolvedRunRoot.StartsWith($expectedPrefix, [StringComparison]::Ordinal) -and
        $resolvedRunRoot -cmatch '[0-9a-f]{32}$') 'Unsafe portability-test cleanup path.'
    Remove-Item -Recurse -Force -LiteralPath $resolvedRunRoot
}

if ($RecordedEvidenceOnly) {
    $record = Get-Content -Raw -LiteralPath (Join-Path $PSScriptRoot 'implementation-results.json') | ConvertFrom-Json
    Assert-AnvlImplementationRecord -Record $record -RepositoryRoot $repoRoot
    Write-Output 'Historical M2-006 implementation/revision, ARM64/four-cell/containment result and eight artifact digests verified; current local workflow controls passed, not a fresh native campaign.'
    exit 0
}
