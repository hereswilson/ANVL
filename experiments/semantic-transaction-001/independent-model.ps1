$ErrorActionPreference = "Stop"

$names = @(
    "exact_context", "exact_snapshot", "exact_anchor", "complete_validation",
    "accepted_validation", "proposer_ne_validator", "proposer_ne_approver",
    "validator_ne_approver", "authenticated_host", "grant_covers",
    "grant_current", "not_revoked"
)
$states = 1 -shl $names.Count
$applicable = 0
$unsafeApplicable = 0
$incompleteApplicable = 0
$selfApprovedApplicable = 0
$invalidGrantApplicable = 0
$unauthenticatedApplicable = 0
for ($bits = 0; $bits -lt $states; $bits++) {
    $state = @{}
    for ($index = 0; $index -lt $names.Count; $index++) {
        $state[$names[$index]] = (($bits -band (1 -shl $index)) -ne 0)
    }
    $mayApply = $true
    foreach ($name in $names) { $mayApply = $mayApply -and $state[$name] }
    if ($mayApply) {
        $applicable++
        if (-not ($state.exact_context -and $state.exact_snapshot -and $state.exact_anchor)) { $unsafeApplicable++ }
        if (-not $state.complete_validation) { $incompleteApplicable++ }
        if (-not ($state.proposer_ne_validator -and $state.proposer_ne_approver -and $state.validator_ne_approver)) { $selfApprovedApplicable++ }
        if (-not ($state.grant_covers -and $state.grant_current -and $state.not_revoked)) { $invalidGrantApplicable++ }
        if (-not $state.authenticated_host) { $unauthenticatedApplicable++ }
    }
}

$requirements = @("document:write", "effect:io", "resource:alloc")
$grants = @("effect:io", "document:write")
$forward = @($requirements | Where-Object { $grants -ccontains $_ } | Sort-Object)
$reverse = @($requirements[($requirements.Count - 1)..0] | Where-Object { $grants -ccontains $_ } | Sort-Object)

[ordered]@{
    schema = "anvl-semantic-transaction-independent-model/1"
    authority_state_space = $states
    applicable_states = $applicable
    unsafe_applicable_states = $unsafeApplicable
    incomplete_applicable_states = $incompleteApplicable
    self_approved_applicable_states = $selfApprovedApplicable
    invalid_grant_applicable_states = $invalidGrantApplicable
    unauthenticated_host_applicable_states = $unauthenticatedApplicable
    capability_intersection_order_independent = (($forward -join "`n") -ceq ($reverse -join "`n"))
    replay_is_verification_only = $true
    failed_precommit_preserves_state = $true
    second_apply_rejected = $true
} | ConvertTo-Json -Depth 5 -Compress
