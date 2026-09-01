$ErrorActionPreference = "Stop"
$repoRoot = Split-Path -Parent (Split-Path -Parent $PSScriptRoot)
$root = $PSScriptRoot

function Read-Json([string]$name) {
    Get-Content -Raw -LiteralPath (Join-Path $root $name) | ConvertFrom-Json
}

function Assert([bool]$condition, [string]$message) {
    if (-not $condition) { throw $message }
}

$manifest = Read-Json "manifest.json"
$audit = Read-Json "audit.json"
$protocol = Read-Json "research-protocol.json"
$candidates = Read-Json "candidates.json"
$cases = Read-Json "cases.json"
$holdouts = Read-Json "holdouts.json"
$mutations = Read-Json "mutations.json"
$certificates = Read-Json "certificate-hypotheses.json"
$probes = Read-Json "probe-cases.json"
$amendment = Read-Json "preregistration-amendment-001.json"
$freeze = Read-Json "preregistration-metadata.json"
$task = Get-Content -Raw -LiteralPath (Join-Path $repoRoot "tasks/M1F-001R.json") | ConvertFrom-Json
$evidence = Get-Content -Raw -LiteralPath (Join-Path $repoRoot "evidence/agent/M1F-001R.json") | ConvertFrom-Json

Assert ($manifest.experiment_id -ceq "independent-semantics-001") "M1F manifest identity mismatch."
Assert ($manifest.human_gate -ceq "required") "M1F owner gate must be required."
Assert ($audit.base_revision -ceq "5c86790470dcaee31e1a3751d234430750b36e0f") "M1F audit base revision drifted."
Assert (@($protocol.coverage_strata).Count -ge 12) "M1F research breadth regressed."
Assert ($protocol.source_policy.minimum_sources -ge 28) "M1F source floor regressed."
Assert (@($candidates.candidates).Count -ge 12) "M1F candidate breadth regressed."
Assert (@($cases.fixed_cases).Count -ge 48) "M1F fixed corpus regressed."
Assert (@($cases.metamorphic_relations).Count -ge 8) "M1F metamorphic corpus regressed."
Assert ($cases.generation.minimum_valid_cases -ge 256) "M1F generation floor regressed."
Assert (@($holdouts.holdouts).Count -ge 8) "M1F holdouts regressed."
Assert (@($mutations.mutations).Count -ge 24) "M1F mutation set regressed."
Assert (@($certificates.hypotheses).Count -ge 4) "M1F certificate hypotheses regressed."
Assert (@($probes.cases).Count -eq 16) "M1F probe corpus regressed."
Assert (@($probes.probe_mutations).Count -eq 6) "M1F probe mutation set regressed."
Assert ($amendment.result_state -clike "No Python or PowerShell prototype source*") "M1F pre-result amendment boundary drifted."
Assert (@($freeze.frozen_files).Count -eq 9) "M1F freeze file set drifted."
Assert ($task.status -in @("in_progress", "complete")) "M1F research task status is invalid."
Assert (@($task.completion_dependencies.external).Count -eq 0) "M1F research subtask must not claim an external dependency."
Assert (@($evidence.external_validations).Count -eq 0) "M1F research must not claim external validation."

$ids = @($cases.fixed_cases.id) + @($cases.metamorphic_relations.id) + @($holdouts.holdouts.id) + @($mutations.mutations.id) + @($certificates.hypotheses.id)
Assert (@($ids | Sort-Object -Unique).Count -eq $ids.Count) "M1F frozen identifiers must be unique across case classes."

Write-Host "M1F-001 preregistration verified: $(@($candidates.candidates).Count) candidates, $(@($cases.fixed_cases).Count) fixed cases, $(@($cases.metamorphic_relations).Count) metamorphics, $(@($holdouts.holdouts).Count) holdouts, $(@($mutations.mutations).Count) mutations, $(@($certificates.hypotheses).Count) certificate hypotheses."
