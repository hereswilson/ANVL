$ErrorActionPreference = "Stop"
$repoRoot = Split-Path -Parent (Split-Path -Parent $PSScriptRoot)
$root = $PSScriptRoot

function Read-Json([string]$name) {
    Get-Content -Raw -LiteralPath (Join-Path $root $name) | ConvertFrom-Json
}

function Assert([bool]$condition, [string]$message) {
    if (-not $condition) { throw $message }
}

function Canon([object]$value) {
    $value | ConvertTo-Json -Compress -Depth 30
}

$protocol = Read-Json "audit-and-protocol.json"
$candidates = Read-Json "candidates.json"
$obligations = Read-Json "obligations.json"
$mutations = Read-Json "mutations.json"
$preregistration = Read-Json "preregistration.json"
$amendment = Read-Json "preregistration-amendment-001.json"
$research = Read-Json "research.json"
$assessment = Read-Json "assessment.json"
$results = Read-Json "results.json"
$owner = Read-Json "owner-review.json"
$task = Get-Content -Raw -LiteralPath (Join-Path $repoRoot "tasks/M1F-004R.json") | ConvertFrom-Json
$evidence = Get-Content -Raw -LiteralPath (Join-Path $repoRoot "evidence/agent/M1F-004R.json") | ConvertFrom-Json

Assert ($protocol.experiment_id -ceq "source-lowering-001") "Source-lowering experiment identity drifted."
Assert ($protocol.base_revision -ceq "7c63aecd4061c8449c8138bb15d1c8dfec9e6d5e") "Source-lowering audit base revision drifted."
Assert (@($protocol.local_findings).Count -ge 7) "Source-lowering local audit regressed."
Assert (@($candidates.candidates).Count -ge $preregistration.budgets.candidate_floor) "Source-lowering candidate breadth regressed."
Assert (@($obligations.obligations).Count -ge $preregistration.budgets.obligation_floor) "Source-lowering obligation breadth regressed."
Assert (@($mutations.mutations).Count -ge $preregistration.budgets.negative_control_floor) "Source-lowering mutation breadth regressed."
Assert (@($preregistration.frozen_files).Count -eq 6) "Source-lowering preregistration file set drifted."
Assert ($amendment.status -ceq "recorded_before_corrected_results" -and
    $amendment.applicability_clarification.accounting -clike "Ten of ten*") "Source-lowering harness amendment is incomplete."
Assert ((Get-ChildItem -LiteralPath $root -Filter *.json | ForEach-Object {
    try { $null = Get-Content -Raw -LiteralPath $_.FullName | ConvertFrom-Json; $true } catch { $false }
}) -notcontains $false) "A source-lowering JSON artifact is invalid."

$allowedClasses = @($protocol.source_policy.accepted_classes)
$external = @($research.sources | Where-Object { $_.class -notin @("local_authority", "local_implementation") })
$primaryResearch = @($research.sources | Where-Object { $_.class -ceq "primary_research" })
$contrary = @($research.sources | Where-Object { $_.contrary })
$covered = @($research.sources.strata | ForEach-Object { $_ } | Sort-Object -Unique)
Assert (@($research.sources).Count -ge $protocol.source_policy.minimum_sources) "Source-lowering research source floor failed."
Assert ($external.Count -ge $protocol.source_policy.minimum_external_primary_or_official) "Source-lowering external-source floor failed."
Assert ($primaryResearch.Count -ge $protocol.source_policy.minimum_primary_research) "Source-lowering primary-research floor failed."
Assert ($contrary.Count -ge $protocol.source_policy.minimum_contrary_findings) "Source-lowering contrary-evidence floor failed."
Assert (($covered -join "|") -ceq (@($protocol.coverage_strata | Sort-Object) -join "|")) "Source-lowering research strata are incomplete or undeclared."
foreach ($source in $research.sources) {
    Assert ($source.class -in $allowedClasses) "Source-lowering source $($source.id) has an unaccepted class."
    Assert (-not [string]::IsNullOrWhiteSpace($source.id) -and
        @($source.strata).Count -gt 0 -and
        -not [string]::IsNullOrWhiteSpace($source.locator) -and
        -not [string]::IsNullOrWhiteSpace($source.pin) -and
        -not [string]::IsNullOrWhiteSpace($source.finding) -and
        -not [string]::IsNullOrWhiteSpace($source.anvl_application) -and
        -not [string]::IsNullOrWhiteSpace($source.caution)) "Source-lowering source detail is incomplete: $($source.id)"
}

$candidateIds = @($candidates.candidates.id)
$assessmentIds = @($assessment.candidates.id)
Assert (($candidateIds -join "|") -ceq ($assessmentIds -join "|")) "Source-lowering candidate assessment is incomplete or reordered."
$weightTotal = 0
foreach ($weight in $assessment.weights.PSObject.Properties) { $weightTotal += [int]$weight.Value }
Assert ($weightTotal -eq 100) "Source-lowering weights no longer total 100."
Assert (($assessment.hard_constraints -join "|") -ceq ($protocol.candidate_scoring.hard_constraints -join "|")) "Source-lowering hard constraints drifted."
foreach ($candidate in $assessment.candidates) {
    Assert (@($candidate.hard.PSObject.Properties).Count -eq @($assessment.hard_constraints).Count) "Source-lowering hard assessment is incomplete: $($candidate.id)"
    Assert (@($candidate.ratings.PSObject.Properties).Count -eq @($assessment.weights.PSObject.Properties).Count) "Source-lowering rating is incomplete: $($candidate.id)"
    foreach ($rating in $candidate.ratings.PSObject.Properties) {
        Assert ([int]$rating.Value -ge 0 -and [int]$rating.Value -le 5) "Source-lowering rating is out of range: $($candidate.id)/$($rating.Name)"
    }
}

$baselineText = & python (Join-Path $root "probe.py")
Assert ($LASTEXITCODE -eq 0) "Source-lowering baseline probe failed."
$baseline = $baselineText | ConvertFrom-Json
Assert ($baseline.winner -ceq "C04") "Source-lowering winner drifted."
Assert (($baseline.excluded -join "|") -ceq ($results.comparison.excluded -join "|")) "Source-lowering exclusions drifted."
Assert (($baseline.ranking.id -join "|") -ceq ($results.comparison.ranking.id -join "|")) "Source-lowering ranking drifted."
foreach ($expected in $results.comparison.ranking) {
    $actual = @($baseline.ranking | Where-Object { $_.id -ceq $expected.id })[0]
    Assert ([int]$actual.total -eq [int]$expected.weighted_total) "Source-lowering score drifted: $($expected.id)"
}
foreach ($axis in $assessment.weights.PSObject.Properties.Name) {
    Assert ($baseline.leave_one_out.$axis.winner -ceq "C04") "Source-lowering sensitivity winner changed after removing $axis."
}
$baselineCanon = Canon $baseline
foreach ($mutation in $mutations.mutations) {
    $mutatedText = & python (Join-Path $root "probe.py") --mutant $mutation.id
    Assert ($LASTEXITCODE -eq 0) "Source-lowering mutation probe failed unexpectedly: $($mutation.id)"
    $mutated = $mutatedText | ConvertFrom-Json
    if ($mutation.id -ceq "M10-hide-winner-change") {
        Assert ((Canon $mutated) -ceq $baselineCanon -and @($results.comparison.leave_one_axis_out | Where-Object { $_.winner -cne "C04" }).Count -eq 0) "M10 applicability accounting drifted."
    } else {
        Assert ((Canon $mutated) -cne $baselineCanon) "Source-lowering mutation survived: $($mutation.id)"
    }
}
& python -m unittest discover -s $root -p test_probe.py
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
Assert ($results.probe.negative_controls_detected -eq 10 -and $results.probe.production_matrix_applicable -eq 9 -and $results.probe.synthetic_counterfactual_applicable -eq 1) "Source-lowering mutation accounting drifted."

Assert (Test-Path -LiteralPath (Join-Path $root "proposal.md") -PathType Leaf) "Source-lowering proposal is missing."
Assert ($owner.proposal_hash -ceq "sha256:$((Get-FileHash -Algorithm SHA256 -LiteralPath (Join-Path $root 'proposal.md')).Hash.ToLowerInvariant())") "Source-lowering owner packet hash drifted."
$m1f = Get-Content -Raw -LiteralPath (Join-Path $repoRoot "tasks/M1F-001.json") | ConvertFrom-Json
$externalReview = Get-Content -Raw -LiteralPath (Join-Path $repoRoot "experiments/independent-semantics-001/external-review.json") | ConvertFrom-Json
$ledger = Get-Content -Raw -LiteralPath (Join-Path $repoRoot "experiments/design-coverage-001/ledger.json") | ConvertFrom-Json
$m2 = @($ledger.frontiers | Where-Object { $_.id -ceq "F-M2-PORTABLE" })[0]
Assert ($m1f.status -ceq "complete" -and $externalReview.status -ceq "deferred_to_public_release") "M1F-001 independent review was not preserved at the public-release boundary."
$m2TaskPath = Join-Path $repoRoot "tasks/M2-GATE.json"
if (Test-Path -LiteralPath $m2TaskPath -PathType Leaf) {
    $m2Task = Get-Content -Raw -LiteralPath $m2TaskPath | ConvertFrom-Json
    $expectedM2State = if ($m2Task.status -ceq "complete") { "satisfied" } else { "owner_decision_required" }
    Assert ($m2.review_state -ceq $expectedM2State -and ($m2.activation_tasks -join "|") -ceq "M2-GATE") "M2 frontier does not match its active task."
} else {
    Assert ($m2.review_state -ceq "researched_deferred" -and ($m2.activation_tasks -join "|") -ceq "M2-GATE") "Deferred M2 gate was changed before activation."
}

if ($owner.status -ceq "pending") {
    Assert ($task.status -ceq "in_progress" -and $null -eq $owner.reviewer -and $null -eq $owner.decision) "Pending source-lowering owner gate is inconsistent."
    Assert (@($evidence.external_validations).Count -eq 0) "Pending source-lowering work claims external validation."
} elseif ($owner.status -ceq "approved") {
    Assert ($task.status -ceq "complete" -and $owner.decision -ceq "approve" -and $owner.reviewer -ceq "hereswilson") "Approved source-lowering owner gate is incomplete."
    Assert (@($evidence.external_validations | Where-Object { $_.class -ceq "owner_decision" -and $_.status -ceq "satisfied" }).Count -eq 1) "Approved source-lowering evidence lacks owner validation."
} else {
    throw "Source-lowering owner review has an invalid status."
}

Write-Host "M1F-004R source-lowering research verified: $(@($research.sources).Count) sources, $(@($candidates.candidates).Count) candidates, $(@($obligations.obligations).Count) obligations, $(@($mutations.mutations).Count) killed controls; owner gate $($owner.status)."
