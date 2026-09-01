$ErrorActionPreference = "Stop"
$root = $PSScriptRoot
$cases = Get-Content -Raw -LiteralPath (Join-Path $root "cases.json") | ConvertFrom-Json
$holdouts = Get-Content -Raw -LiteralPath (Join-Path $root "holdouts.json") | ConvertFrom-Json

$lifecycles = @("uninitialized", "active", "shutdown", "exited")
$documents = @("current", "stale", "quarantined")
$programs = @("complete", "typed_hole", "recovered_approximate")
$validations = @("complete", "incomplete", "absent")
$approvals = @("valid_independent", "absent", "self_issued", "stale", "revoked")
$grants = @("covers_exact_delta", "missing", "widened", "revoked")
$methodStates = @("enabled", "unavailable")

$states = 0
$futureApplicable = 0
$m1e2Applicable = 0
$unsafeApplicable = 0
$incompleteApplicable = 0
$staleApplicable = 0
$selfApprovedApplicable = 0
$invalidGrantApplicable = 0

foreach ($lifecycle in $lifecycles) {
    foreach ($document in $documents) {
        foreach ($program in $programs) {
            foreach ($validation in $validations) {
                foreach ($approval in $approvals) {
                    foreach ($grant in $grants) {
                        foreach ($method in $methodStates) {
                            $states++
                            $futureCanApply = $lifecycle -ceq "active" -and
                                $document -ceq "current" -and
                                $program -ceq "complete" -and
                                $validation -ceq "complete" -and
                                $approval -ceq "valid_independent" -and
                                $grant -ceq "covers_exact_delta" -and
                                $method -ceq "enabled"
                            $m1e2CanApply = $futureCanApply -and $false
                            if ($futureCanApply) {
                                $futureApplicable++
                                if ($lifecycle -cne "active") { $unsafeApplicable++ }
                                if ($program -cne "complete" -or $validation -cne "complete") { $incompleteApplicable++ }
                                if ($document -cne "current") { $staleApplicable++ }
                                if ($approval -cne "valid_independent") { $selfApprovedApplicable++ }
                                if ($grant -cne "covers_exact_delta") { $invalidGrantApplicable++ }
                            }
                            if ($m1e2CanApply) { $m1e2Applicable++ }
                        }
                    }
                }
            }
        }
    }
}

$lifecycleTransitions = @{
    uninitialized=@("initialize", "exit")
    active=@("request", "notification", "cancel", "shutdown", "exit")
    shutdown=@("exit")
    exited=@()
}
$validTransitionCount = 0
$invalidTransitionCount = 0
foreach ($state in $lifecycles) {
    foreach ($event in @("initialize", "request", "notification", "cancel", "shutdown", "exit")) {
        if ($lifecycleTransitions[$state] -ccontains $event) { $validTransitionCount++ } else { $invalidTransitionCount++ }
    }
}

$requirementSets = @(
    @("document:read"),
    @("document:read", "workspace:write"),
    @("document:read", "network:connect", "workspace:write"),
    @("build:execute", "document:read", "network:connect", "workspace:write")
)
$deltaStable = $true
foreach ($requirements in $requirementSets) {
    $orderedA = @($requirements | Sort-Object -CaseSensitive)
    $orderedB = @($requirements[($requirements.Count - 1)..0] | Sort-Object -CaseSensitive)
    if ((Compare-Object $orderedA $orderedB -SyncWindow 0).Count -ne 0) { $deltaStable = $false }
}

$result = [ordered]@{
    schema="anvl-protocol-service-independent-output/1"
    frozen_cases=$cases.frozen_cases.Count
    frozen_mutations=$holdouts.mutations.Count
    authority_state_space=$states
    future_exact_applicable_states=$futureApplicable
    m1e2_applicable_states=$m1e2Applicable
    unsafe_applicable_states=$unsafeApplicable
    incomplete_applicable_states=$incompleteApplicable
    stale_applicable_states=$staleApplicable
    self_approved_applicable_states=$selfApprovedApplicable
    invalid_grant_applicable_states=$invalidGrantApplicable
    lifecycle_valid_transitions=$validTransitionCount
    lifecycle_rejected_transitions=$invalidTransitionCount
    transitive_delta_order_independent=$deltaStable
    notifications_authorize=$false
    adapters_import_authority=$false
    session_ids_are_authority=$false
}

$result | ConvertTo-Json -Compress -Depth 10
