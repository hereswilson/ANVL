[CmdletBinding()]
param([switch]$SkipBuild)
$ErrorActionPreference = 'Stop'
$repo = Split-Path -Parent (Split-Path -Parent $PSScriptRoot)
Set-Location $repo

function Require([bool]$Condition, [string]$Message) {
    if (-not $Condition) { throw $Message }
}

function New-Request([string]$Engine, [string]$Id, [string]$Scenario = 'echo') {
    $lines = @(& cargo run --locked --offline --quiet -p anvl-host --example request -- $Engine $Id $Scenario)
    Require ($LASTEXITCODE -eq 0 -and $lines.Count -eq 1) "Could not generate $Id."
    $lines[0]
}

function Assert-Result([string]$Json, [string]$Expected, [bool]$WorkerStarted) {
    Require (-not [string]::IsNullOrWhiteSpace($Json)) 'Host emitted no public result.'
    try { $schemaValid = $Json | Test-Json -SchemaFile (Join-Path $repo 'spec/schemas/m2-host-result.schema.json') -ErrorAction Stop }
    catch { throw "Host result for $Expected was not valid JSON: $Json" }
    Require $schemaValid "Host result for $Expected violated its public schema: $Json"
    $value = $Json | ConvertFrom-Json
    Require ($value.class -ceq $Expected) "Expected $Expected, received $($value.class)."
    Require ($value.worker_started -eq $WorkerStarted) "Wrong worker-start state for $Expected."
    if ($WorkerStarted) { Require $value.operational.contained "Worker was not contained for $Expected." }
    if ($Expected -in @('success', 'language_panic')) { Require ($null -ne $value.execution) "$Expected omitted its complete observation." }
    elseif ($null -ne $value.execution) { throw "Operational failure $Expected exposed an execution observation." }
    $value
}

function Invoke-WindowsRequest([string]$Request, [string]$Expected, [string]$Control = '') {
    $arguments = @{ Request = $Request; ExpectedClass = $Expected; PublicResult = $true }
    if ($Control) { $arguments[$Control] = $true }
    $output = @(& (Join-Path $PSScriptRoot 'windows-host-check.ps1') @arguments)
    Require ($output.Count -eq 1) "Windows $Expected execution failed."
    Assert-Result $output[0] $Expected $true
}

function Invoke-WindowsPreflight([string]$Request, [string]$Expected) {
    $output = @(& (Join-Path $PSScriptRoot 'windows-host-check.ps1') -Request $Request -ExpectedClass $Expected -PublicResult)
    Require ($output.Count -eq 1) "Windows $Expected preflight failed."
    Assert-Result $output[0] $Expected $false
}

function Invoke-WindowsProbe([string]$Mode, [string]$Expected) {
    $output = @(if ($Mode -ceq 'escape') {
        & (Join-Path $PSScriptRoot 'windows-host-check.ps1') -EscapeProbe -ExpectedClass $Expected -PublicResult
    } else {
        & (Join-Path $PSScriptRoot 'windows-host-check.ps1') -FailureProbe $Mode -PublicResult
    })
    Require ($output.Count -eq 1) "Windows $Mode probe failed."
    Assert-Result $output[0] $Expected $true
}

$linuxRepo = (& wsl.exe -d Ubuntu --exec wslpath -a -u $repo).Trim()
Require ($LASTEXITCODE -eq 0 -and -not [string]::IsNullOrWhiteSpace($linuxRepo)) 'Could not map the repository into Ubuntu.'
$linuxChecker = "$linuxRepo/experiments/restricted-host-001/linux-host-check.py"
$linuxWorker = "$linuxRepo/target/linux-static/x86_64-unknown-linux-gnu/release/anvl-host"
$linuxProbe = "$linuxRepo/target/linux-static/x86_64-unknown-linux-gnu/release/anvl-host-probe"

function Invoke-Ubuntu([string]$Request, [string]$Expected, [bool]$WorkerStarted, [string[]]$Options = @(), [switch]$Probe) {
    $worker = if ($Probe) { $linuxProbe } else { $linuxWorker }
    $arguments = @('-d', 'Ubuntu', '--exec', 'python3', $linuxChecker, $worker, '--expected', $Expected, '--public-result') + $Options
    if ($Probe) { $arguments += '--probe' }
    $output = @($Request | & wsl.exe @arguments)
    Require ($LASTEXITCODE -eq 0 -and $output.Count -eq 1) "Ubuntu $Expected execution failed."
    Assert-Result $output[0] $Expected $WorkerStarted
}

function New-ProbeRequest([string]$Platform, [string]$Mode) {
    [ordered]@{
        schema = 'anvl-sandbox-probe/1'; invocation_id = "$Platform-$Mode"
        deny_path = "$linuxRepo/Cargo.toml"
        environment = "$Platform-controlled"; mode = $Mode
    } | ConvertTo-Json -Compress
}

if (-not $SkipBuild) {
    & (Join-Path $repo 'tools/build-restricted-host.ps1') -Platform windows
    Require ($LASTEXITCODE -eq 0) 'Windows static worker build failed.'
    & (Join-Path $repo 'tools/build-restricted-host.ps1') -Platform ubuntu
    Require ($LASTEXITCODE -eq 0) 'Ubuntu static worker build failed.'
}

$records = [Collections.Generic.List[object]]::new()
foreach ($platform in @('windows', 'ubuntu')) {
    foreach ($engine in @('wasmtime', 'wasmi')) {
        foreach ($case in @(
            @{ scenario = 'echo'; expected = 'success' },
            @{ scenario = 'panic'; expected = 'language_panic' },
            @{ scenario = 'fuel'; expected = 'fuel_exhausted' },
            @{ scenario = 'bad-conversion'; expected = 'guest_trap' },
            @{ scenario = 'max'; expected = 'success' }
        )) {
            $id = "$platform-$engine-$($case.scenario)"
            Write-Host "restricted-host case: $id"
            $request = New-Request $engine $id $case.scenario
            $result = if ($platform -ceq 'windows') {
                Invoke-WindowsRequest $request $case.expected
            } else {
                Invoke-Ubuntu $request $case.expected $true
            }
            $records.Add([ordered]@{ platform = $platform; engine = $engine; case = $case.scenario; result = $result })
        }
    }
}

$baseRequest = New-Request 'wasmtime' 'windows-control'
foreach ($case in @(
    @{ switch = 'RevokeProbe'; expected = 'capability_revoked' },
    @{ switch = 'CancelProbe'; expected = 'cancelled' },
    @{ switch = 'DeadlineProbe'; expected = 'deadline_exceeded' }
)) {
    Write-Host "restricted-host case: windows-$($case.switch)"
    $result = Invoke-WindowsRequest $baseRequest $case.expected $case.switch
    $records.Add([ordered]@{ platform = 'windows'; engine = 'wasmtime'; case = $case.switch; result = $result })
}
$baseRequest = New-Request 'wasmtime' 'ubuntu-control'
foreach ($case in @(
    @{ option = '--revoke-after-effect'; expected = 'capability_revoked' },
    @{ option = '--cancel-after-effect'; expected = 'cancelled' },
    @{ option = '--withhold-after-effect'; expected = 'deadline_exceeded' }
)) {
    Write-Host "restricted-host case: ubuntu-$($case.option)"
    $result = Invoke-Ubuntu $baseRequest $case.expected $true @($case.option)
    $records.Add([ordered]@{ platform = 'ubuntu'; engine = 'wasmtime'; case = $case.option; result = $result })
}

foreach ($platform in @('windows', 'ubuntu')) {
    $valid = New-Request 'wasmi' "$platform-preflight"
    $revoked = $valid | ConvertFrom-Json
    $revoked.revocations = @([ordered]@{ lineage = $revoked.grant.lineage; through_generation = $revoked.grant.generation })
    $denied = $valid | ConvertFrom-Json
    $denied.grant.action = 'read'
    $malformed = $valid | ConvertFrom-Json
    $malformed.module_base64 = 'AA=='
    foreach ($case in @(
        @{ name = 'revoked-before-worker'; expected = 'capability_revoked'; request = ($revoked | ConvertTo-Json -Compress -Depth 8) },
        @{ name = 'denied-before-worker'; expected = 'capability_denied'; request = ($denied | ConvertTo-Json -Compress -Depth 8) },
        @{ name = 'malformed-before-worker'; expected = 'protocol_violation'; request = ($malformed | ConvertTo-Json -Compress -Depth 8) }
    )) {
        Write-Host "restricted-host case: $platform-$($case.name)"
        $result = if ($platform -ceq 'windows') {
            Invoke-WindowsPreflight $case.request $case.expected
        } else {
            Invoke-Ubuntu $case.request $case.expected $false
        }
        $records.Add([ordered]@{ platform = $platform; engine = 'wasmi'; case = $case.name; result = $result })
    }
}

$probeCases = @(
    @{ mode = 'escape'; expected = 'success' },
    @{ mode = 'memory'; expected = 'resource_exhausted' },
    @{ mode = 'output'; expected = 'resource_exhausted' },
    @{ mode = 'crash'; expected = 'worker_crash' },
    @{ mode = 'duplicate'; expected = 'protocol_violation' },
    @{ mode = 'truncated'; expected = 'protocol_violation' },
    @{ mode = 'nonzero'; expected = 'worker_crash' },
    @{ mode = 'setup'; expected = 'deadline_exceeded' }
)
foreach ($case in $probeCases) {
    Write-Host "restricted-host case: windows-probe-$($case.mode)"
    $result = Invoke-WindowsProbe $case.mode $case.expected
    $records.Add([ordered]@{ platform = 'windows'; engine = $null; case = "probe-$($case.mode)"; result = $result })
    $request = New-ProbeRequest 'linux' $case.mode
    Write-Host "restricted-host case: ubuntu-probe-$($case.mode)"
    $result = Invoke-Ubuntu $request $case.expected $true @() -Probe
    $records.Add([ordered]@{ platform = 'ubuntu'; engine = $null; case = "probe-$($case.mode)"; result = $result })
}

$missingRequest = New-Request 'wasmi' 'ubuntu-missing-bwrap'
$missingOutput = @($missingRequest | & wsl.exe -d Ubuntu --exec python3 $linuxChecker $linuxWorker --bwrap anvl-definitely-missing-bwrap --expected success --public-result 2>&1)
Require ($LASTEXITCODE -ne 0 -and ($missingOutput -join "`n") -match 'required containment primitive is absent') 'Ubuntu missing-containment control did not fail closed.'

$summary = [ordered]@{
    schema = 'anvl-restricted-host-live-results/1'
    records = @($records)
    record_count = $records.Count
    public_schema_validated = $true
    missing_containment_failed_closed = $true
}
$summary | ConvertTo-Json -Depth 12
