$ErrorActionPreference = "Stop"
$root = $PSScriptRoot
$probe = Join-Path $root "probe.ps1"

function Assert-True([bool]$Condition, [string]$Message) {
    if (-not $Condition) { throw $Message }
}

function Invoke-Probe([string]$Mutant = "") {
    $arguments = @("-NoProfile", "-File", $probe)
    if ($Mutant) { $arguments += @("-Mutant", $Mutant) }
    $output = & pwsh @arguments 2>&1 | Out-String
    [pscustomobject]@{ ExitCode = $LASTEXITCODE; Output = $output.Trim() }
}

$baselineRun = Invoke-Probe
Assert-True ($baselineRun.ExitCode -eq 0) "Baseline probe failed: $($baselineRun.Output)"
$baseline = $baselineRun.Output | ConvertFrom-Json
Assert-True (($baseline.eligible_order -join ",") -ceq "C09,C08,C03") "Unexpected eligible order."
Assert-True ($baseline.excluded.Count -eq 7) "Unexpected excluded count."
Assert-True ((@($baseline.leave_one_axis_out.PSObject.Properties.Value | Sort-Object -Unique) -join ",") -ceq "C09") "Selection is not leave-one-axis-out stable."
Assert-True ($baseline.policy.component_version -ceq "1.258.0") "Component tool is not pinned."
Assert-True ($baseline.policy.restricted_imports.Count -eq 0) "Restricted profile has ambient imports."
Assert-True ($baseline.policy.restricted_memory_max_pages -eq 0) "Probe workload must declare zero memory pages."
Assert-True ($baseline.policy.differential_required) "Differential comparison is disabled."
Assert-True ($baseline.policy.portability_claim -ceq "observed-hosts-only") "Portability claim is too broad."

foreach ($mutant in @("M03", "M04", "M05", "M06")) {
    $run = Invoke-Probe $mutant
    Assert-True ($run.ExitCode -ne 0) "$mutant did not fail closed."
}

$baselineJson = $baselineRun.Output
foreach ($mutant in @("M01", "M02", "M07", "M08", "M09", "M10", "M11", "M12")) {
    $run = Invoke-Probe $mutant
    Assert-True ($run.ExitCode -eq 0) "$mutant unexpectedly failed: $($run.Output)"
    Assert-True ($run.Output -cne $baselineJson) "$mutant was not observable."
}

Write-Host "Portable backend comparator tests passed (baseline + 12 mutations)."
exit 0
