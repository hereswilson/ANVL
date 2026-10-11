param([switch]$KeepProfile, [switch]$DiagnosticSmoke, [switch]$EscapeProbe, [switch]$DeadlineProbe, [switch]$RevokeProbe, [switch]$CancelProbe, [switch]$PublicResult, [ValidateSet('memory','output','crash','setup','duplicate','truncated','nonzero')][string]$FailureProbe, [ValidateSet('success','language_panic','capability_denied','capability_revoked','cancelled','deadline_exceeded','fuel_exhausted','guest_trap','resource_exhausted','worker_crash','protocol_violation')][string]$ExpectedClass, [string]$Request)
$ErrorActionPreference = 'Stop'
if (-not $IsWindows) { throw 'Windows restricted-host check requires Windows.' }
$providedRequest = -not [string]::IsNullOrEmpty($Request)
function Write-Report($Legacy, [string]$InvocationId, $Engine, $Execution) {
    if (-not $PublicResult) { $Legacy | ConvertTo-Json -Compress; return }
    [ordered]@{
        schema = 'anvl-restricted-host-result/0.1'; invocation_id = $InvocationId; class = $Legacy.final_class
        engine = $Engine; worker_started = [bool]$Legacy.worker_started; effect_prefix = @($Legacy.effect_prefix)
        execution = $Execution
        operational = [ordered]@{
            platform = 'windows'; contained = [bool]($Legacy.app_container -and $Legacy.creation_job)
            elapsed_ms = [long]$Legacy.elapsed_ms; peak_worker_memory_bytes = [long]$Legacy.peak_job_memory_bytes; cpu_ns = $null
        }
    } | ConvertTo-Json -Compress -Depth 8
}
if (@(@($DeadlineProbe, $RevokeProbe, $CancelProbe, -not [string]::IsNullOrEmpty($FailureProbe)) | Where-Object { $_ }).Count -gt 1) { throw 'Choose only one control or failure probe.' }
$repo = Split-Path -Parent (Split-Path -Parent $PSScriptRoot)
$worker = Join-Path $repo $(if ($DiagnosticSmoke) { 'target/windows-static/x86_64-pc-windows-msvc/release/anvl-host-empty.exe' } elseif ($EscapeProbe -or $FailureProbe) { 'target/windows-static/x86_64-pc-windows-msvc/release/anvl-host-probe.exe' } else { 'target/windows-static/x86_64-pc-windows-msvc/release/anvl-host.exe' })
if (-not (Test-Path -LiteralPath $worker)) { throw 'Build the release anvl-host worker first.' }
Add-Type -Path (Join-Path $PSScriptRoot 'WindowsSealedLauncher.cs')
$profile = 'ANVL.RestrictedHost.M2.Test'
$sid = [Anvl.RestrictedHost.WindowsSealedLauncher]::EnsureProfile($profile)
$staging = Join-Path ([Anvl.RestrictedHost.WindowsSealedLauncher]::ProfileFolder($sid)) ('anvl-sealed-' + [Guid]::NewGuid().ToString('N'))
$null = New-Item -ItemType Directory -Path $staging
$stagedWorker = Join-Path $staging 'anvl-host.exe'
Copy-Item -LiteralPath $worker -Destination $stagedWorker
try {
    if ($DiagnosticSmoke) {
        $plain = [Anvl.RestrictedHost.WindowsSealedLauncher]::DiagnosticAppContainerSmoke($profile, $stagedWorker, $false, $false)
        $job = [Anvl.RestrictedHost.WindowsSealedLauncher]::DiagnosticAppContainerSmoke($profile, $stagedWorker, $true, $false)
        $child = [Anvl.RestrictedHost.WindowsSealedLauncher]::DiagnosticAppContainerSmoke($profile, $stagedWorker, $true, $true)
        [ordered]@{ schema='anvl-windows-appcontainer-smoke/1'; diagnostic_only=$true; appcontainer_exit=$plain; appcontainer_job_exit=$job; appcontainer_job_child_policy_exit=$child } | ConvertTo-Json -Compress
        return
    }
    # Separate contained admission precedes creation of the execution worker,
    # which checks admission and authority again before either engine runs.
    $requestText = if ($EscapeProbe -or $FailureProbe) { [ordered]@{schema='anvl-sandbox-probe/1';invocation_id=('windows-' + $(if ($FailureProbe) {$FailureProbe} else {'sandbox-probe'}));deny_path=(Join-Path $repo 'Cargo.toml');environment='windows-controlled';mode=$(if ($FailureProbe) {$FailureProbe} else {'escape'})} | ConvertTo-Json -Compress } elseif ($providedRequest) { $Request } else { '{"schema":"anvl-host-request/0.1","invocation_id":"windows-containment","engine":"wasmi","module_base64":"AA==","arguments":[],"inout_offset":0,"inout_count":0,"now":0,"grant":{"schema":"anvl-capability-grant/0.1","id":"invalid","issuer":"anvl-trusted-local-supervisor/0.1","subject_sha256":"sha256:00","audience":"anvl-host-worker/0.1","resource":"anvl:test/trace@0.1.0","action":"echo","scope":"canonical-u8-identity","policy":"anvl-complete-mediation-no-retry/0.1","not_before":0,"not_after":0,"lineage":"invalid","generation":0},"revocations":[]}' }
    if ([Text.Encoding]::UTF8.GetByteCount($requestText) + 1 -gt 2097152) { throw 'Exactly one bounded request is required.' }
    $requestObject = $requestText | ConvertFrom-Json
    $invocationId = [string]$requestObject.invocation_id
    $engine = if ($requestObject.PSObject.Properties['engine']) { [string]$requestObject.engine } else { $null }
    $expected = if ($RevokeProbe) { 'capability_revoked' } elseif ($CancelProbe) { 'cancelled' } elseif ($FailureProbe -in @('memory','output')) { 'resource_exhausted' } elseif ($FailureProbe -in @('crash','nonzero')) { 'worker_crash' } elseif ($FailureProbe -ceq 'setup') { 'deadline_exceeded' } elseif ($FailureProbe -in @('duplicate','truncated')) { 'protocol_violation' } elseif ($ExpectedClass) { $ExpectedClass } elseif ($providedRequest -or $EscapeProbe) { 'success' } else { 'protocol_violation' }
    if (-not ($EscapeProbe -or $FailureProbe)) {
        $admission = [Anvl.RestrictedHost.WindowsSealedLauncher]::Preflight($profile, $stagedWorker, $requestText)
        if (-not $admission.WasAppContainer -or -not $admission.WasInCreationJob) { throw 'Admission was not contained.' }
        $preflightCode = $admission.ExitCode
        $preflightLines = @($admission.Records[0] -split "`r?`n")
        if ($preflightLines.Count -ne 1) { throw 'Preflight did not emit exactly one bounded record.' }
        $preflight = $preflightLines[0] | ConvertFrom-Json
        if ($preflight.schema -cne 'anvl-host-preflight/0.1') { throw 'Invalid preflight record.' }
        if ($preflight.class -cne 'accepted') {
            if ($preflight.class -cne $expected -or $preflightCode -eq 0) { throw "Unexpected preflight rejection: $($preflight.class)" }
            # Public worker fields still describe execution, not the separate admission process.
            $legacy = [ordered]@{schema='anvl-windows-contained-run/1';app_container=$false;creation_job=$false;worker_started=$false;exit_code=$preflightCode;peak_job_memory_bytes=0;elapsed_ms=0;final_class=$preflight.class;effect_prefix=@();sandbox_probe=$false}
            Write-Report $legacy $invocationId $engine $null
            return
        }
        if ($preflightCode -ne 0) { throw 'Accepted preflight returned failure.' }
    }
    $controlMode = if ($DeadlineProbe) { -2 } elseif ($CancelProbe) { -3 } elseif ($RevokeProbe) { 1 } else { -1 }
    $report = [Anvl.RestrictedHost.WindowsSealedLauncher]::Run($profile, $stagedWorker, $requestText, $controlMode)
    if (-not $report.WasAppContainer -or -not $report.WasInCreationJob) { throw 'Worker was not created in both required containment layers.' }
    $final = $report.Records[-1] | ConvertFrom-Json
    if ($final.kind -cne 'final' -or $final.class -cne $expected) { throw "Contained input did not produce expected $expected result." }
    if ($providedRequest -and $expected -ceq 'success' -and -not ($RevokeProbe -or $CancelProbe -or $DeadlineProbe) -and (($final.execution.encoded -ne 42) -or (($final.execution.inout -join ',') -cne '42') -or (($final.execution.trace -join ',') -cne '42'))) { throw 'Contained valid execution observation mismatch.' }
    if (($RevokeProbe -or $CancelProbe) -and $report.Records.Count -ne 3) { throw 'Control probe did not preserve exactly one effect plus one final.' }
    if ($EscapeProbe -and (($final.execution.encoded -ne 0) -or @($final.execution.inout).Count -ne 0 -or @($final.execution.trace).Count -ne 0)) { throw 'Contained escape-probe observation mismatch.' }
    $effectPrefix = @($report.Records | ForEach-Object { $_ | ConvertFrom-Json } | Where-Object kind -CEQ 'effect' | ForEach-Object value)
    $legacy = [ordered]@{ schema='anvl-windows-contained-run/1'; app_container=$report.WasAppContainer; creation_job=$report.WasInCreationJob; worker_started=$true; exit_code=$report.ExitCode; peak_job_memory_bytes=$report.PeakJobMemoryBytes; elapsed_ms=$report.ElapsedMilliseconds; final_class=$final.class; effect_prefix=$effectPrefix; sandbox_probe=[bool]($EscapeProbe -or $FailureProbe) }
    Write-Report $legacy $invocationId $engine $final.execution
}
catch {
    $failure = if ($_.Exception.InnerException) { $_.Exception.InnerException } else { $_.Exception }
    if (($DeadlineProbe -or $FailureProbe) -and $failure -is [Anvl.RestrictedHost.SupervisorFailure]) {
        $expectedFailure = if ($DeadlineProbe -or $FailureProbe -ceq 'setup') { 'deadline_exceeded' } elseif ($FailureProbe -in @('memory','output')) { 'resource_exhausted' } elseif ($FailureProbe -in @('duplicate','truncated')) { 'protocol_violation' } else { 'worker_crash' }
        $expectedPrefix = if ($DeadlineProbe) { '42' } else { '' }
        if ($failure.Class -cne $expectedFailure -or -not $failure.WasAppContainer -or -not $failure.WasInCreationJob -or (($failure.EffectPrefix -join ',') -cne $expectedPrefix)) { throw 'Invalid supervisor failure result.' }
        $legacy = [ordered]@{ schema='anvl-windows-contained-run/1'; app_container=$failure.WasAppContainer; creation_job=$failure.WasInCreationJob; worker_started=$true; exit_code=$(if ($DeadlineProbe) {124} else {-1}); peak_job_memory_bytes=$failure.PeakJobMemoryBytes; elapsed_ms=$failure.ElapsedMilliseconds; final_class=$failure.Class; effect_prefix=$failure.EffectPrefix; sandbox_probe=[bool]$FailureProbe }
        Write-Report $legacy $invocationId $engine $null
        return
    }
    if ($_.Exception.InnerException) { throw $_.Exception.InnerException.ToString() }
    throw
}
finally {
    Remove-Item -LiteralPath $staging -Recurse -Force -ErrorAction SilentlyContinue
    if (-not $KeepProfile) { [Anvl.RestrictedHost.WindowsSealedLauncher]::RemoveProfile($profile) }
}
