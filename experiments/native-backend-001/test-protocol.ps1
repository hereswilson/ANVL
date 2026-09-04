$ErrorActionPreference = 'Stop'
$path = Join-Path $PSScriptRoot 'preregistration.json'
if (-not (Test-Path -LiteralPath $path -PathType Leaf)) { throw 'Missing pre-measurement M3 experiment protocol.' }
$protocol = Get-Content -Raw -LiteralPath $path | ConvertFrom-Json

function Get-ProtocolError($Value) {
    if ($Value.schema -cne 'anvl-native-backend-protocol/1' -or $Value.task_id -cne 'M3-GATE') { return 'identity' }
    if ($Value.state -cne 'frozen_before_candidate_measurements' -or $Value.owner_approved -ne $false) { return 'promotion' }
    if ($Value.source_semantics_changed -ne $false -or $Value.production_backend_authorized -ne $false) { return 'scope' }
    if ($Value.baseline -cne 'MLIR-to-LLVM' -or $Value.model_required -ne $false) { return 'baseline' }
    $hard = @('verified-ssa', 'complete-observations', 'no-source-ub-leakage', 'explicit-target-sdk', 'conservative-attributes', 'bounded-authority-resources', 'pinned-replay', 'backend-neutral-interfaces', 'no-inferred-tier', 'owner-promotion')
    if ((@($Value.hard_constraints | Sort-Object) -join ',') -cne (($hard | Sort-Object) -join ',')) { return 'hard constraints' }
    $ids = @($Value.candidates.id)
    if ($ids.Count -ne 8 -or @($ids | Sort-Object -Unique).Count -ne 8) { return 'candidates' }
    if (@($Value.candidates | Where-Object kind -CEQ 'first-principles').Count -ne 1) { return 'innovation' }
    $axes = @($Value.weights.PSObject.Properties)
    if ($axes.Count -ne 8 -or ($axes.Value | Measure-Object -Sum).Sum -ne 100) { return 'weights' }
    foreach ($axis in $axes) {
        if ($axis.Value -isnot [long] -and $axis.Value -isnot [int]) { return 'weight type' }
        if ($axis.Value -le 0 -or $axis.Value -gt 100) { return 'weight bounds' }
    }
    if ($Value.selection.hard_failure_can_be_offset -ne $false -or $Value.selection.unknown_is_pass -ne $false -or $Value.selection.simpler_wins_ties -ne $true) { return 'selection' }
    if ($Value.measurement.repetitions -lt 5 -or $Value.measurement.fixed_seed -ne 31004 -or $Value.measurement.object_emission_is_execution -ne $false) { return 'measurements' }
    if ($Value.tool_policy.ambient_installation -ne $false -or $Value.tool_policy.exact_hashes_required -ne $true -or $Value.tool_policy.paid_services -ne $false) { return 'tools' }
    return $null
}

$errorText = Get-ProtocolError $protocol
if ($null -ne $errorText) { throw "Invalid native experiment protocol: $errorText" }
$mutations = @(
    { param($p) $p.owner_approved = $true },
    { param($p) $p.source_semantics_changed = $true },
    { param($p) $p.model_required = $true },
    { param($p) $p.hard_constraints = @($p.hard_constraints | Select-Object -Skip 1) },
    { param($p) $p.candidates[7].kind = 'established' },
    { param($p) $p.weights.semantic_assurance = 99 },
    { param($p) $p.selection.hard_failure_can_be_offset = $true },
    { param($p) $p.selection.unknown_is_pass = $true },
    { param($p) $p.measurement.object_emission_is_execution = $true },
    { param($p) $p.tool_policy.ambient_installation = $true },
    { param($p) $p.tool_policy.exact_hashes_required = $false },
    { param($p) $p.tool_policy.paid_services = $true }
)
foreach ($mutate in $mutations) {
    $copy = $protocol | ConvertTo-Json -Depth 30 | ConvertFrom-Json
    & $mutate $copy
    if ($null -eq (Get-ProtocolError $copy)) { throw 'Unsafe native protocol mutation survived.' }
}
Write-Output "M3 preparation protocol verified: baseline plus $($mutations.Count) negative controls; no candidate or architecture is promoted."
exit 0
