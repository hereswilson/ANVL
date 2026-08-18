$ErrorActionPreference = "Stop"
$root = $PSScriptRoot
$cases = Get-Content -Raw -LiteralPath (Join-Path $root "cases.json") | ConvertFrom-Json
$holdouts = Get-Content -Raw -LiteralPath (Join-Path $root "holdouts.json") | ConvertFrom-Json

$completenessStates = @("complete", "approximate", "budget_limited")
$snapshotStates = @("current", "stale")
$validationStates = @("complete", "incomplete")
$classes = @("machine_safe", "requires_choice", "unsafe")
$operationStates = @("valid_nonoverlapping", "invalid_or_overlapping")
$authorityStates = @("current", "stale")

$states = 0
$applicable = 0
$unsafeApplicable = 0
$incompleteApplicable = 0
$staleApplicable = 0
foreach ($completeness in $completenessStates) {
    foreach ($snapshot in $snapshotStates) {
        foreach ($validation in $validationStates) {
            foreach ($class in $classes) {
                foreach ($operations in $operationStates) {
                    foreach ($authority in $authorityStates) {
                        $states++
                        $canApply = $completeness -ceq "complete" -and
                            $snapshot -ceq "current" -and
                            $validation -ceq "complete" -and
                            $class -ceq "machine_safe" -and
                            $operations -ceq "valid_nonoverlapping" -and
                            $authority -ceq "current"
                        if ($canApply) {
                            $applicable++
                            if ($class -cne "machine_safe") { $unsafeApplicable++ }
                            if ($completeness -cne "complete" -or $validation -cne "complete") { $incompleteApplicable++ }
                            if ($snapshot -cne "current" -or $authority -cne "current") { $staleApplicable++ }
                        }
                    }
                }
            }
        }
    }
}

$diagnostics = @(
    [pscustomobject]@{ id="dependent"; cause_rank=1; byte_start=4; code="T3040" },
    [pscustomobject]@{ id="origin-b"; cause_rank=0; byte_start=9; code="N2001" },
    [pscustomobject]@{ id="origin-a"; cause_rank=0; byte_start=4; code="T3001" },
    [pscustomobject]@{ id="tie-b"; cause_rank=0; byte_start=4; code="T3001" },
    [pscustomobject]@{ id="tie-a"; cause_rank=0; byte_start=4; code="T3001" }
)
$ordered = @($diagnostics | Sort-Object cause_rank, byte_start, code, id | ForEach-Object id)
$expectedOrder = @("origin-a", "tie-a", "tie-b", "origin-b", "dependent")
$orderingAgrees = (Compare-Object $ordered $expectedOrder -SyncWindow 0).Count -eq 0

$adapterLoss = [ordered]@{
    lsp = @("authoritative_utf8_byte_span", "authority_context", "causal_completeness", "minimality", "repair_validation", "redaction_receipt")
    sarif = @("document_version", "anvl_authority_context", "current_repair_applicability", "complete_compiler_validation", "application_authority")
}

$result = [ordered]@{
    schema = "anvl-diagnostic-envelope-independent-output/1"
    frozen_cases = $cases.frozen_cases.Count
    frozen_mutations = $holdouts.mutations.Count
    applicability_states = $states
    applicable_states = $applicable
    unsafe_applicable = $unsafeApplicable
    incomplete_applicable = $incompleteApplicable
    stale_applicable = $staleApplicable
    deterministic_ordering_agrees = $orderingAgrees
    adapter_loss = $adapterLoss
    authority_import_allowed = $false
    redacted_view_replay_complete = $false
}

$result | ConvertTo-Json -Compress -Depth 10
