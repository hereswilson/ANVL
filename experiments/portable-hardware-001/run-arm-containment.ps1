param([Parameter(Mandatory)][string]$Output)
$ErrorActionPreference = 'Stop'
$repoRoot = Split-Path -Parent (Split-Path -Parent $PSScriptRoot)
Set-Location $repoRoot
$records = [Collections.Generic.List[object]]::new()
$attemptedCount = 0
$currentCase = 'initialization'
$runtimeDiagnostics = $null

function Require([bool]$Condition, [string]$Message) {
    if (-not $Condition) { throw $Message }
}

function Write-Result([string]$Status, [string]$Detail) {
    [ordered]@{
        schema = 'anvl-arm-containment-results/1'; status = $Status; machine = (& uname -m).Trim()
        mechanism = 'bubblewrap+systemd/cgroup-v2'; record_count = $records.Count; records = @($records)
        attempted_count = $attemptedCount; current_case = $currentCase; runtime_diagnostics = $runtimeDiagnostics
        missing_containment_failed_closed = $true; detail = $Detail
    } | ConvertTo-Json -Depth 20 | Set-Content -LiteralPath $Output -Encoding utf8NoBOM
}

try {
    Require ($IsLinux -and (& uname -m).Trim() -ceq 'aarch64') 'Containment evidence requires a native aarch64 Linux host.'
    $target = Join-Path $repoRoot 'target/m2-arm-containment'
    $priorTarget, $priorFlags = $env:CARGO_TARGET_DIR, $env:CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_RUSTFLAGS
    $env:CARGO_TARGET_DIR = $target
    $env:CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_RUSTFLAGS = '-C target-feature=+crt-static'
    & cargo build --release --locked --target aarch64-unknown-linux-gnu -p anvl-host --bins --examples
    Require ($LASTEXITCODE -eq 0) 'Native ARM64 restricted-host build failed.'
    $release = Join-Path $target 'aarch64-unknown-linux-gnu/release'
    $worker, $probeTool, $requestTool = (Join-Path $release 'anvl-host'), (Join-Path $release 'anvl-host-probe'), (Join-Path $release 'examples/request')
    & chmod 0555 $worker $probeTool $requestTool
    Require ($LASTEXITCODE -eq 0) 'Could not seal the ARM64 tools as read/execute-only.'
    $identity = (& file $worker).Trim()
    Require ($identity -cmatch 'ARM aarch64' -and $identity -cmatch 'statically linked') 'Restricted worker is not a static native aarch64 binary.'
    $workerMode, $probeMode, $requestToolMode = (& stat -c '%a' $worker).Trim(), (& stat -c '%a' $probeTool).Trim(), (& stat -c '%a' $requestTool).Trim()
    Require ($LASTEXITCODE -eq 0 -and $workerMode -ceq '555' -and $probeMode -ceq '555' -and $requestToolMode -ceq '555') 'ARM tool modes do not match the sealed executable contract.'
    $runtimeDiagnostics = [ordered]@{
        working_directory = (Get-Location).Path; worker_path = $worker; worker_mode = $workerMode
        probe_path = $probeTool; probe_mode = $probeMode; request_tool_path = $requestTool
        request_tool_mode = $requestToolMode; worker_identity = $identity
    }
    $checker = Join-Path $repoRoot 'experiments/restricted-host-001/linux-host-check.py'

    if (-not (Get-Command bwrap -ErrorAction SilentlyContinue) -or -not (Get-Command systemd-run -ErrorAction SilentlyContinue)) {
        $failure = @('{}' | & python3 $checker $worker --bwrap anvl-definitely-missing-bwrap --expected success --public-result 2>&1)
        Require ($LASTEXITCODE -ne 0 -and ($failure -join "`n") -cmatch 'required containment primitive is absent') 'Missing containment did not fail closed.'
        Write-Result 'containment-unavailable-failed-closed' 'The hosted runner lacks bubblewrap or systemd-run; no ARM containment claim is made.'
        exit 0
    }

    function New-Request([string]$Engine, [string]$Id, [string]$Scenario = 'echo') {
        $lines = @(& $requestTool $Engine $Id $Scenario)
        Require ($LASTEXITCODE -eq 0 -and $lines.Count -eq 1) "Could not generate $Id."
        $lines[0]
    }
    function Start-Case([string]$Id) {
        $script:currentCase = $Id
        $script:attemptedCount += 1
        Write-Host "ANVL_ARM_CASE_START index=$script:attemptedCount id=$Id"
    }
    function Complete-Case([string]$Id) {
        Write-Host "ANVL_ARM_CASE_PASS index=$script:attemptedCount id=$Id"
    }
    function Assert-PublicResult([string]$Json, [string]$Expected, [bool]$WorkerStarted) {
        Require (-not [string]::IsNullOrWhiteSpace($Json)) 'Containment host emitted no public result.'
        $value = $Json | ConvertFrom-Json
        Require ($value.schema -ceq 'anvl-restricted-host-result/0.1' -and $value.class -ceq $Expected) "Wrong containment result: $Expected"
        Require ($value.worker_started -eq $WorkerStarted) "Wrong worker-start state: $Expected"
        if ($WorkerStarted) { Require $value.operational.contained "Uncontained worker result: $Expected" }
        $value
    }
    function Invoke-Contained([string]$Request, [string]$Expected, [bool]$WorkerStarted, [string[]]$Options = @(), [switch]$Probe) {
        $binary = if ($Probe) { $probeTool } else { $worker }
        $arguments = @($checker, $binary, '--expected', $Expected, '--public-result') + $Options
        if ($Probe) { $arguments += '--probe' }
        $output = @($Request | & python3 @arguments)
        Require ($LASTEXITCODE -eq 0 -and $output.Count -eq 1) "Contained $Expected execution failed."
        Assert-PublicResult $output[0] $Expected $WorkerStarted
    }

    foreach ($engine in @('wasmtime','wasmi')) {
        foreach ($case in @(
            @{ scenario='echo'; expected='success' }, @{ scenario='panic'; expected='language_panic' },
            @{ scenario='fuel'; expected='fuel_exhausted' }, @{ scenario='bad-conversion'; expected='guest_trap' },
            @{ scenario='max'; expected='success' }
        )) {
            $id = "arm-$engine-$($case.scenario)"
            Start-Case $id
            $result = Invoke-Contained (New-Request $engine $id $case.scenario) $case.expected $true
            Complete-Case $id
            $records.Add([ordered]@{ engine=$engine; case=$case.scenario; result=$result })
        }
    }
    $control = New-Request 'wasmtime' 'arm-control'
    foreach ($case in @(
        @{ option='--revoke-after-effect'; expected='capability_revoked' },
        @{ option='--cancel-after-effect'; expected='cancelled' },
        @{ option='--withhold-after-effect'; expected='deadline_exceeded' }
    )) {
        $id = "arm-control-$($case.option.TrimStart('-'))"
        Start-Case $id
        $result = Invoke-Contained $control $case.expected $true @($case.option)
        Complete-Case $id
        $records.Add([ordered]@{ engine='wasmtime'; case=$case.option; result=$result })
    }
    $valid = New-Request 'wasmi' 'arm-preflight'
    $revoked = $valid | ConvertFrom-Json
    $revoked.revocations = @([ordered]@{ lineage=$revoked.grant.lineage; through_generation=$revoked.grant.generation })
    $denied = $valid | ConvertFrom-Json; $denied.grant.action = 'read'
    $malformed = $valid | ConvertFrom-Json; $malformed.module_base64 = 'AA=='
    foreach ($case in @(
        @{ name='revoked-before-worker'; expected='capability_revoked'; request=($revoked | ConvertTo-Json -Compress -Depth 8) },
        @{ name='denied-before-worker'; expected='capability_denied'; request=($denied | ConvertTo-Json -Compress -Depth 8) },
        @{ name='malformed-before-worker'; expected='protocol_violation'; request=($malformed | ConvertTo-Json -Compress -Depth 8) }
    )) {
        Start-Case $case.name
        $result = Invoke-Contained $case.request $case.expected $false
        Complete-Case $case.name
        $records.Add([ordered]@{ engine='wasmi'; case=$case.name; result=$result })
    }
    foreach ($case in @(
        @{ mode='escape'; expected='success' }, @{ mode='memory'; expected='resource_exhausted' },
        @{ mode='output'; expected='resource_exhausted' }, @{ mode='crash'; expected='worker_crash' },
        @{ mode='duplicate'; expected='protocol_violation' }, @{ mode='truncated'; expected='protocol_violation' },
        @{ mode='nonzero'; expected='worker_crash' }, @{ mode='setup'; expected='deadline_exceeded' }
    )) {
        $id = "arm-probe-$($case.mode)"
        $request = [ordered]@{ schema='anvl-sandbox-probe/1'; invocation_id=$id; deny_path=(Join-Path $repoRoot 'Cargo.toml'); environment='linux-controlled'; mode=$case.mode } | ConvertTo-Json -Compress
        Start-Case $id
        $result = Invoke-Contained $request $case.expected $true @() -Probe
        Complete-Case $id
        $records.Add([ordered]@{ engine=$null; case="probe-$($case.mode)"; result=$result })
    }
    $currentCase = 'missing-containment-negative-control'
    $missing = @(New-Request 'wasmi' 'arm-missing-bwrap' | & python3 $checker $worker --bwrap anvl-definitely-missing-bwrap --expected success --public-result 2>&1)
    Require ($LASTEXITCODE -ne 0 -and ($missing -join "`n") -cmatch 'required containment primitive is absent') 'Missing containment did not fail closed.'
    Require ($records.Count -eq 24) 'Incomplete ARM containment campaign.'
    $currentCase = 'complete'
    Write-Result 'passed' 'All 24 native ARM64 restricted-host cases passed under the exact approved containment profile.'
} catch {
    Write-Result 'failed-closed' $_.Exception.Message
    throw
} finally {
    $env:CARGO_TARGET_DIR, $env:CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_RUSTFLAGS = $priorTarget, $priorFlags
}
