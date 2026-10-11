$ErrorActionPreference = "Stop"
$repoRoot = Split-Path -Parent $PSScriptRoot
$legacyTaskIds = [Collections.Generic.HashSet[string]]::new(
    [string[]]@("CONF-001", "DIAG-001", "M0-000", "M0-001", "M0-002", "M0-003", "M0-004", "M0-005", "M0-006", "M1A-001", "NAME-001", "SRC-COORD-001"),
    [StringComparer]::Ordinal
)
$completionBoundaryGrandfatherIds = [Collections.Generic.HashSet[string]]::new(
    [string[]]@(
        "CONF-001", "DIAG-001", "M0-000", "M0-001", "M0-002", "M0-003", "M0-004", "M0-005", "M0-006",
        "M1A-001", "M1A-002", "M1A-003", "M1A-003R", "M1A-004", "M1A-005",
        "M1B-001", "M1B-001A", "M1B-002", "M1B-002A", "M1B-003", "M1B-004", "M1B-005", "M1B-005A", "M1B-006", "M1B-007", "M1B-008",
        "M1C-001", "M1C-002", "M1C-003", "M1D-001", "NAME-001",
        "PROCESS-001", "PROCESS-002", "PROCESS-003", "PROCESS-004", "PROCESS-005", "PROCESS-006", "PROCESS-007", "PROCESS-008", "SRC-COORD-001"
    ),
    [StringComparer]::Ordinal
)
$externalAttestorKinds = @{
    owner_decision = "repository_owner"
    independent_review = "independent_person_or_organization"
    real_user_evidence = "real_user_or_design_partner"
    physical_hardware = "physical_hardware_operator"
    legal_or_certification = "qualified_legal_or_certification_authority"
    external_account_or_credential = "external_account_or_credential_owner"
}

function Get-DevelopmentError([object]$Task, [object]$Evidence) {
    if ($null -eq $Task.development) {
        return "missing development classification or evidence"
    }
    $taskMethod = $Task.development
    if ($taskMethod.behavior_change -and $taskMethod.strategy -cne "tdd") {
        return "behavior changes require tdd"
    }
    if (-not $taskMethod.behavior_change -and $taskMethod.strategy -cne "validation_first") {
        return "non-behavioral work requires validation_first"
    }
    # A classified backlog task has made no execution or completion claim.
    # If evidence is supplied, it must still satisfy the ordinary checks.
    if ($Task.status -ceq 'planned' -and $null -eq $Evidence) { return $null }
    if ($null -eq $Evidence.development) { return "missing development classification or evidence" }
    $cycle = $Evidence.development
    if ($taskMethod.strategy -cne $cycle.strategy) {
        return "task and evidence strategies differ"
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

function Get-CompletionDependencyError([object]$Task, [object]$Evidence) {
    $dependencies = $Task.completion_dependencies
    if ($null -eq $dependencies) {
        if ($Task.status -ceq "complete" -and $completionBoundaryGrandfatherIds.Contains([string]$Task.id)) { return $null }
        return "task lacks completion-dependency classification"
    }
    $required = @($dependencies.external)
    if (-not $dependencies.agent_executable -and $required.Count -eq 0) {
        return "task has neither agent-executable work nor an external completion dependency"
    }
    if ($Task.status -cne "complete") { return $null }

    $validations = @($Evidence.external_validations)
    foreach ($class in $required) {
        $expectedAttestor = $externalAttestorKinds[$class]
        $matches = @($validations | Where-Object {
            $_.class -ceq $class -and
            $_.status -ceq "satisfied" -and
            $_.attestor_kind -ceq $expectedAttestor -and
            -not [string]::IsNullOrWhiteSpace([string]$_.attested_by) -and
            -not [string]::IsNullOrWhiteSpace([string]$_.artifact)
        })
        if ($matches.Count -ne 1) { return "external dependency '$class' lacks exactly one matching attestation" }
    }
    foreach ($validation in $validations) {
        if ($required -cnotcontains $validation.class) { return "evidence attests undeclared external dependency '$($validation.class)'" }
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
    @{ valid = $true; task = [pscustomobject]@{ status = 'planned'; development = $behaviorTask.development }; evidence = $null }
    @{ valid = $true; task = [pscustomobject]@{ status = 'planned'; development = $validationTask.development }; evidence = $null }
    @{ valid = $false; task = [pscustomobject]@{ status = 'planned'; development = [pscustomobject]@{ behavior_change = $true; strategy = 'validation_first'; rationale = 'invalid' } }; evidence = $null }
    @{ valid = $false; task = [pscustomobject]@{ status = 'planned' }; evidence = $null }
    @{ valid = $false; task = [pscustomobject]@{ status = 'in_progress'; development = $behaviorTask.development }; evidence = $null }
    @{ valid = $false; task = [pscustomobject]@{ status = 'complete'; development = $behaviorTask.development }; evidence = $null }
    @{ valid = $false; task = [pscustomobject]@{ status = 'Planned'; development = $behaviorTask.development }; evidence = $null }
    @{ valid = $false; task = [pscustomobject]@{ status = 'planned'; development = $behaviorTask.development }; evidence = [pscustomobject]@{ development = [pscustomobject]@{ strategy = 'tdd'; red = $null; green = $passing } } }
)
foreach ($check in $policyChecks) {
    $valid = $null -eq (Get-DevelopmentError $check.task $check.evidence)
    if ($valid -ne $check.valid) { throw "Development-method self-check failed." }
}

$ownerValidation = [pscustomobject]@{
    class = "owner_decision"; status = "satisfied"; attestor_kind = "repository_owner"
    attested_by = "owner"; artifact = "decision record"
}
$classifiedActiveTask = [pscustomobject]@{ status = "in_progress"; completion_dependencies = [pscustomobject]@{ agent_executable = $true; external = @() } }
$classifiedNoExternalTask = [pscustomobject]@{ status = "complete"; completion_dependencies = [pscustomobject]@{ agent_executable = $true; external = @() } }
$classifiedCompleteTask = [pscustomobject]@{ status = "complete"; completion_dependencies = [pscustomobject]@{ agent_executable = $true; external = @("owner_decision") } }
$dependencyPolicyChecks = @(
    @{ valid = $true; task = [pscustomobject]@{ id = "M1D-001"; status = "complete" }; evidence = [pscustomobject]@{} },
    @{ valid = $false; task = [pscustomobject]@{ id = "FUTURE-001"; status = "complete" }; evidence = [pscustomobject]@{} },
    @{ valid = $false; task = [pscustomobject]@{ id = "FUTURE-001"; status = "in_progress" }; evidence = [pscustomobject]@{} },
    @{ valid = $true; task = $classifiedActiveTask; evidence = [pscustomobject]@{} },
    @{ valid = $true; task = $classifiedCompleteTask; evidence = [pscustomobject]@{ external_validations = @($ownerValidation) } },
    @{ valid = $false; task = $classifiedCompleteTask; evidence = [pscustomobject]@{} },
    @{ valid = $false; task = $classifiedCompleteTask; evidence = [pscustomobject]@{ external_validations = @([pscustomobject]@{ class = "owner_decision"; status = "satisfied"; attestor_kind = "independent_person_or_organization"; attested_by = "reviewer"; artifact = "review" }) } },
    @{ valid = $false; task = $classifiedNoExternalTask; evidence = [pscustomobject]@{ external_validations = @($ownerValidation) } }
)
foreach ($check in $dependencyPolicyChecks) {
    $valid = $null -eq (Get-CompletionDependencyError $check.task $check.evidence)
    if ($valid -ne $check.valid) { throw "Completion-dependency self-check failed." }
}

$enforcedCount = 0
$classifiedDependencyCount = 0
foreach ($taskFile in Get-ChildItem -File -LiteralPath (Join-Path $repoRoot "tasks") -Filter "*.json") {
    $task = Get-Content -Raw -LiteralPath $taskFile.FullName | ConvertFrom-Json
    $evidencePath = Join-Path $repoRoot "evidence/agent/$($taskFile.BaseName).json"
    $evidence = if (Test-Path -LiteralPath $evidencePath -PathType Leaf) {
        Get-Content -Raw -LiteralPath $evidencePath | ConvertFrom-Json
    } else { $null }
    $dependencyError = Get-CompletionDependencyError $task $evidence
    if ($null -ne $dependencyError) {
        throw "Completion dependencies invalid for $($task.id): $dependencyError."
    }
    if ($null -ne $task.completion_dependencies) { $classifiedDependencyCount += 1 }
    if ($legacyTaskIds.Contains($taskFile.BaseName)) { continue }
    $errorMessage = Get-DevelopmentError $task $evidence
    if ($null -ne $errorMessage) {
        throw "Development method invalid for $($task.id): $errorMessage."
    }
    $enforcedCount += 1
}

Write-Output "Development methods verified: $enforcedCount enforced tasks; method checks: $($policyChecks.Count); completion-classified tasks: $classifiedDependencyCount; completion-dependency checks: $($dependencyPolicyChecks.Count)."
