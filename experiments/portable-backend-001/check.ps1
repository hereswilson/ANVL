$ErrorActionPreference = "Stop"
$root = $PSScriptRoot
$repoRoot = Split-Path -Parent (Split-Path -Parent $root)

function Assert([bool]$Condition, [string]$Message) {
    if (-not $Condition) { throw $Message }
}

function Read-Json([string]$Name) {
    $path = Join-Path $root $Name
    Assert (Test-Path -LiteralPath $path -PathType Leaf) "Missing $Name."
    Get-Content -Raw -LiteralPath $path | ConvertFrom-Json
}

$required = @(
    "assessment.json", "audit-and-protocol.json", "candidates.json", "cases.json",
    "mutations.json", "owner-review.json", "preregistration.json", "probe.ps1",
    "proposal.md", "quickstart-component-abi.wat", "quickstart-component.wat",
    "quickstart.wat", "quickstart.wit", "research.json", "restricted-profile.json",
    "results.json", "test-probe.ps1", "test-restricted-policy.ps1", "validate-restricted.ps1"
)
foreach ($name in $required) { Assert (Test-Path -LiteralPath (Join-Path $root $name) -PathType Leaf) "Missing $name." }
Assert (@(Get-ChildItem -File -LiteralPath $root -Filter "*.wasm").Count -eq 0) "Generated binaries must remain outside the repository experiment."

$protocol = Read-Json "audit-and-protocol.json"
$candidates = Read-Json "candidates.json"
$assessment = Read-Json "assessment.json"
$cases = Read-Json "cases.json"
$mutations = Read-Json "mutations.json"
$preregistration = Read-Json "preregistration.json"
$research = Read-Json "research.json"
$profile = Read-Json "restricted-profile.json"
$results = Read-Json "results.json"
$owner = Read-Json "owner-review.json"
$task = Get-Content -Raw -LiteralPath (Join-Path $repoRoot "tasks/M2-GATE.json") | ConvertFrom-Json
$evidence = Get-Content -Raw -LiteralPath (Join-Path $repoRoot "evidence/agent/M2-GATE.json") | ConvertFrom-Json

Assert ($protocol.frozen_before_results) "Protocol was not frozen before results."
Assert ($preregistration.status -ceq "frozen_before_probe_and_results") "Preregistration is not frozen."
Assert ($protocol.base_revision -ceq $results.base_revision) "Base revision drifted."
Assert ($candidates.candidates.Count -ge $protocol.candidate_floor) "Candidate floor not met."
Assert (($candidates.candidates.id | Sort-Object -Unique).Count -eq $candidates.candidates.Count) "Duplicate candidate id."
Assert (($assessment.assessments.id | Sort-Object) -join "," -ceq (($candidates.candidates.id | Sort-Object) -join ",")) "Candidate assessment mismatch."
Assert (($assessment.hard_constraint_order -join ",") -ceq ($protocol.hard_constraints -join ",")) "Hard-constraint order drifted."
Assert (($assessment.axes -join ",") -ceq (($protocol.weights.PSObject.Properties.Name) -join ",")) "Scoring axes drifted."
Assert ((($protocol.weights.PSObject.Properties.Value | Measure-Object -Sum).Sum) -eq 100) "Weights do not total 100."

$strata = @($protocol.coverage_strata)
Assert ($strata.Count -eq 12) "Coverage stratum count changed."
Assert ($cases.cases.Count -ge $protocol.case_floor) "Case floor not met."
Assert (($cases.cases.id | Sort-Object -Unique).Count -eq $cases.cases.Count) "Duplicate case id."
Assert ((@($cases.cases.stratum | Sort-Object -Unique) -join ",") -ceq (@($strata | Sort-Object) -join ",")) "Cases do not cover every stratum."

$external = @($research.sources | Where-Object external)
$primary = @($research.sources | Where-Object primary_research)
$contrary = @($research.sources | Where-Object contrary)
Assert ($research.sources.Count -ge $protocol.source_floors.total) "Research source floor not met."
Assert ($external.Count -ge $protocol.source_floors.external) "External source floor not met."
Assert ($primary.Count -ge $protocol.source_floors.primary_research) "Primary-research floor not met."
Assert ($contrary.Count -ge $protocol.source_floors.contrary) "Contrary-source floor not met."
Assert (($research.sources.id | Sort-Object -Unique).Count -eq $research.sources.Count) "Duplicate research source id."
$researchStrata = @($research.sources.strata | ForEach-Object { $_ } | Sort-Object -Unique)
Assert (($researchStrata -join ",") -ceq (@($strata | Sort-Object) -join ",")) "Research does not cover every stratum."

Assert ($mutations.mutations.Count -eq $preregistration.floors.mutations) "Mutation count drifted."
Assert (($mutations.mutations.id | Sort-Object -Unique).Count -eq $mutations.mutations.Count) "Duplicate mutation id."
& (Join-Path $root "test-probe.ps1")
Assert ($LASTEXITCODE -eq 0) "Comparator tests failed."
$probe = & (Join-Path $root "probe.ps1") | ConvertFrom-Json
Assert ($probe.winner -ceq $results.comparison.proposed_candidate) "Recorded winner drifted."
Assert (($probe.eligible_order -join ",") -ceq ($results.comparison.eligible_order -join ",")) "Recorded ranking drifted."
Assert ((@($probe.leave_one_axis_out.PSObject.Properties.Value | Sort-Object -Unique) -join ",") -ceq "C09") "Winner is not sensitivity-stable."

Assert ($profile.imports.Count -eq 0 -and $profile.capabilities.Count -eq 0) "No-capability restricted profile has authority."
Assert ($profile.limits.linear_memory_initial_pages -eq 0 -and $profile.limits.linear_memory_max_pages -eq 0) "No-memory limit drifted."
Assert ($profile.limits.fuel -gt 0 -and $profile.limits.wall_deadline_ms -gt 0) "Work/deadline limits are absent."
Assert ($results.restricted_profile.negative_controls.ambient_import -ceq "rejected") "Ambient-import result missing."
Assert ($results.restricted_profile.negative_controls.unbounded_memory -ceq "rejected") "Memory negative result missing."
Assert ($results.restricted_profile.negative_controls.simd_feature -ceq "rejected") "Feature negative result missing."
Assert ($results.restricted_profile.negative_controls.infinite_loop -ceq "fuel_trap") "Work-bound result missing."
Assert ($results.portability_claim.not_established -ccontains "second ISA") "Second-ISA gap was hidden."
Assert ($results.portability_claim.not_established -ccontains "flight qualification") "Flight claim boundary was hidden."

$proposalPath = Join-Path $root "proposal.md"
$proposalHash = (Get-FileHash -Algorithm SHA256 -LiteralPath $proposalPath).Hash.ToLowerInvariant()
Assert ($owner.proposal_sha256 -ceq $proposalHash) "Owner review does not bind the current proposal."
if ($owner.decision -ceq "pending") {
    Assert ($task.status -ceq "in_progress") "Pending owner review requires an in-progress gate."
    Assert ($results.status -ceq "pending_owner_decision") "Pending result status drifted."
    Assert ($evidence.review.status -ceq "pending_owner_decision") "Evidence hides pending owner review."
} elseif ($owner.decision -ceq "approved") {
    Assert ($task.status -ceq "complete") "Approved owner review requires a complete gate."
    Assert ($results.status -ceq "complete") "Approved result status drifted."
    Assert (Test-Path -LiteralPath (Join-Path $repoRoot "spec/decisions/0040-portable-backend-architecture.md") -PathType Leaf) "Approved Decision 0040 is missing."
} else {
    throw "Unknown owner decision state."
}

$wasmTools = Get-ChildItem -Recurse -File -LiteralPath (Join-Path $repoRoot "target/m2-gate/tools/wasm-tools") -Filter "wasm-tools.exe" -ErrorAction SilentlyContinue | Select-Object -First 1 -Expand FullName
if ($wasmTools) {
    Assert ((& $wasmTools --version) -match '^wasm-tools 1\.258\.0 \(5c6d31c78 ') "Unexpected wasm-tools binary."
    & (Join-Path $root "test-restricted-policy.ps1") -WasmTools $wasmTools
    Assert ($LASTEXITCODE -eq 0) "Restricted policy tests failed."
    $artifactRoot = Join-Path $repoRoot "target/m2-gate/check-artifacts"
    New-Item -ItemType Directory -Force -Path $artifactRoot | Out-Null
    $core = Join-Path $artifactRoot "quickstart.core.wasm"
    $component = Join-Path $artifactRoot "quickstart.component.wasm"
    & $wasmTools parse (Join-Path $root "quickstart.wat") -o $core
    Assert ($LASTEXITCODE -eq 0) "Core proof generation failed."
    & $wasmTools validate --features wasm1 $core
    Assert ($LASTEXITCODE -eq 0) "Core 1.0 validation failed."
    & $wasmTools parse (Join-Path $root "quickstart-component.wat") -o $component
    Assert ($LASTEXITCODE -eq 0) "Component proof generation failed."
    & $wasmTools validate $component
    Assert ($LASTEXITCODE -eq 0) "Component validation failed."
    Assert ((Get-FileHash -Algorithm SHA256 -LiteralPath $core).Hash.ToLowerInvariant() -ceq "4153d91d8ae48509dfe48b52b72bbccebb0f297473009606a40f447d7379963a") "Core proof bytes are not reproducible."
    Assert ((Get-FileHash -Algorithm SHA256 -LiteralPath $component).Hash.ToLowerInvariant() -ceq "8b9b79fa38b60d1c03280f271389ce05b5f7fe4d04ff0c616073c8d22f7394c2") "Component proof bytes are not reproducible."
}

Write-Host "M2-GATE portable-backend evidence verified; owner decision: $($owner.decision)."
exit 0
