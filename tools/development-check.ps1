$ErrorActionPreference = "Stop"
$repoRoot = Split-Path -Parent $PSScriptRoot
$legacyTaskIds = [Collections.Generic.HashSet[string]]::new(
    [string[]]@("CONF-001", "DIAG-001", "M0-000", "M0-001", "M0-002", "M0-003", "M0-004", "M0-005", "M0-006", "M1A-001", "NAME-001", "SRC-COORD-001"),
    [StringComparer]::Ordinal
)

function Get-DevelopmentError([object]$Task, [object]$Evidence) {
    if ($null -eq $Task.development -or $null -eq $Evidence.development) {
        return "missing development classification or evidence"
    }
    $taskMethod = $Task.development
    $cycle = $Evidence.development
    if ($taskMethod.strategy -cne $cycle.strategy) {
        return "task and evidence strategies differ"
    }
    if ($taskMethod.behavior_change -and $taskMethod.strategy -cne "tdd") {
        return "behavior changes require tdd"
    }
    if (-not $taskMethod.behavior_change -and $taskMethod.strategy -cne "validation_first") {
        return "non-behavioral work requires validation_first"
    }
    if ($null -eq $cycle.green -or $cycle.green.exit_code -ne 0) {
        return "green validation must pass"
    }
    if ($taskMethod.strategy -ceq "validation_first") {
        if ($null -ne $cycle.red) { return "validation_first must not manufacture a red run" }
        return $null
    }
    if ($null -eq $cycle.red -or $cycle.red.exit_code -eq 0) {
        return "tdd requires a failing red run"
    }
    if ([string]::IsNullOrWhiteSpace([string]$cycle.red.expected_failure)) {
        return "tdd red evidence must name the intended failure"
    }
    $redArguments = $cycle.red.argv | ConvertTo-Json -Compress
    $greenArguments = $cycle.green.argv | ConvertTo-Json -Compress
    if ($redArguments -cne $greenArguments) {
        return "red and green must run the same governing check"
    }
    if ($cycle.red.output_hash -ceq $cycle.green.output_hash) {
        return "red and green output hashes must differ"
    }
    return $null
}

$hashA = "sha256:$('a' * 64)"
$hashB = "sha256:$('b' * 64)"
$sameCheck = @("cargo", "test", "focused_case")
$passing = [pscustomobject]@{ argv = $sameCheck; exit_code = 0; output_hash = $hashB }
$failing = [pscustomobject]@{ argv = $sameCheck; exit_code = 1; output_hash = $hashA; expected_failure = "focused assertion fails" }
$behaviorTask = [pscustomobject]@{ development = [pscustomobject]@{ behavior_change = $true; strategy = "tdd"; rationale = "test" } }
$validationTask = [pscustomobject]@{ development = [pscustomobject]@{ behavior_change = $false; strategy = "validation_first"; rationale = "test" } }
$policyChecks = @(
    @{ valid = $true; task = $behaviorTask; evidence = [pscustomobject]@{ development = [pscustomobject]@{ strategy = "tdd"; red = $failing; green = $passing } } },
    @{ valid = $false; task = [pscustomobject]@{}; evidence = [pscustomobject]@{} },
    @{ valid = $false; task = $behaviorTask; evidence = [pscustomobject]@{ development = [pscustomobject]@{ strategy = "tdd"; red = $null; green = $passing } } },
    @{ valid = $false; task = $behaviorTask; evidence = [pscustomobject]@{ development = [pscustomobject]@{ strategy = "tdd"; red = $failing; green = [pscustomobject]@{ argv = @("cargo", "test", "other_case"); exit_code = 0; output_hash = $hashB } } } },
    @{ valid = $false; task = $validationTask; evidence = [pscustomobject]@{ development = [pscustomobject]@{ strategy = "validation_first"; red = $failing; green = $passing } } }
)
foreach ($check in $policyChecks) {
    $valid = $null -eq (Get-DevelopmentError $check.task $check.evidence)
    if ($valid -ne $check.valid) { throw "Development-method self-check failed." }
}

$enforcedCount = 0
foreach ($taskFile in Get-ChildItem -File -LiteralPath (Join-Path $repoRoot "tasks") -Filter "*.json") {
    if ($legacyTaskIds.Contains($taskFile.BaseName)) { continue }
    $task = Get-Content -Raw -LiteralPath $taskFile.FullName | ConvertFrom-Json
    $evidencePath = Join-Path $repoRoot "evidence/agent/$($taskFile.BaseName).json"
    $evidence = Get-Content -Raw -LiteralPath $evidencePath | ConvertFrom-Json
    $errorMessage = Get-DevelopmentError $task $evidence
    if ($null -ne $errorMessage) {
        throw "Development method invalid for $($task.id): $errorMessage."
    }
    $enforcedCount += 1
}

Write-Output "Development methods verified: $enforcedCount enforced tasks, $($policyChecks.Count) policy checks."
