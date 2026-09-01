$ErrorActionPreference = "Stop"
$root = $PSScriptRoot
$repo = Resolve-Path (Join-Path $root "../..")

function Assert([bool]$Condition, [string]$Message) {
    if (-not $Condition) { throw $Message }
}

function Read-Json([string]$Name) {
    $path = Join-Path $root $Name
    if (-not (Test-Path -LiteralPath $path -PathType Leaf)) { throw "Missing protocol-service artifact: $Name" }
    Get-Content -Raw -LiteralPath $path | ConvertFrom-Json
}

function File-Hash([string]$Name) {
    "sha256:$((Get-FileHash -Algorithm SHA256 -LiteralPath (Join-Path $root $Name)).Hash.ToLowerInvariant())"
}

function Text-Hash([string]$Text) {
    "sha256:$([Convert]::ToHexString([Security.Cryptography.SHA256]::HashData([Text.Encoding]::UTF8.GetBytes($Text))).ToLowerInvariant())"
}

function Normalized-Output([string]$Script) {
    ((& (Join-Path $root $Script) | Out-String).Replace("`r`n", "`n"))
}

$manifest = Read-Json "manifest.json"
$audit = Read-Json "audit.json"
$candidates = Read-Json "candidates.json"
$protocol = Read-Json "research-protocol.json"
$cases = Read-Json "cases.json"
$holdouts = Read-Json "holdouts.json"
$metadata = Read-Json "preregistration-metadata.json"
$research = Read-Json "research.json"
$results = Read-Json "results.json"
$owner = Read-Json "owner-review.json"
$competitive = Read-Json "competitive-addendum.json"

Assert ($manifest.schema -ceq "anvl-experiment/0.4.1" -and $manifest.experiment_id -ceq "protocol-service-001" -and $manifest.human_gate -ceq "required") "Experiment identity or owner gate changed."
Assert ($metadata.task_id -ceq "M1E-002" -and $metadata.base_commit -ceq "be46317b2af53b189480d4f407cdc3a18d3ac881") "Experiment task or base commit changed."
Assert ($metadata.status -ceq "protocol_frozen_after_authority_audit_and_exploratory_research_before_candidate_scoring_models_wire_experiment_results_owner_decision_or_production") "Preregistration timing disclosure changed."
Assert ($metadata.exploratory_research_disclosure.Length -gt 300 -and $metadata.approval_required) "Preregistration disclosure or owner gate is incomplete."
Assert (@($manifest.hard_constraints).Count -eq 22) "Hard-constraint inventory changed."
Assert (@($audit.conflicts).Count -eq 8 -and @($audit.gaps).Count -eq 20 -and @($audit.implementation_inventory).Count -eq 7) "Authority, conflict, gap, or implementation audit is incomplete."
Assert (@($candidates.candidates).Count -eq 5) "Serious design candidate disappeared."
Assert (@($cases.frozen_cases).Count -eq 64 -and @($holdouts.mutations).Count -eq 36) "Frozen cases or mutations changed."

foreach ($name in $metadata.frozen_files) {
    Assert ($metadata.frozen_hashes.$name -ceq (File-Hash $name)) "Frozen input changed: $name"
}

$candidateIds = @($candidates.candidates.id)
foreach ($id in @(
    "lsp_custom_methods_as_canonical_protocol",
    "mcp_2026_07_28_tools_as_canonical_protocol",
    "grpc_protobuf_service_with_editor_bridge",
    "stateful_anvl_jsonrpc_with_lsp_and_mcp_adapters",
    "self_describing_snapshot_kernel_with_stateful_lsp_and_stateless_mcp_facades"
)) {
    Assert ($candidateIds -ccontains $id) "Required candidate disappeared: $id"
}

$caseIds = [Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)
foreach ($case in $cases.frozen_cases) {
    Assert ($caseIds.Add([string]$case.id)) "Duplicate frozen case: $($case.id)"
    Assert (-not [string]::IsNullOrWhiteSpace([string]$case.kind)) "Case lacks kind: $($case.id)"
    Assert (-not [string]::IsNullOrWhiteSpace([string]$case.expectation)) "Case lacks expectation: $($case.id)"
}

$mutationIds = [Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)
foreach ($mutation in $holdouts.mutations) {
    Assert ($mutationIds.Add([string]$mutation.id)) "Duplicate mutation: $($mutation.id)"
    Assert (-not [string]::IsNullOrWhiteSpace([string]$mutation.mutation)) "Mutation lacks change: $($mutation.id)"
    Assert (-not [string]::IsNullOrWhiteSpace([string]$mutation.detects)) "Mutation lacks detector: $($mutation.id)"
}

$externalOfficial = @($research.sources | Where-Object { $_.kind -clike "official_*" })
$researchSources = @($research.sources | Where-Object kind -CEQ "research")
$contrary = @($research.sources | Where-Object contrary)
Assert (@($research.sources).Count -ge [int]$protocol.source_policy.minimum_sources) "Research source minimum not met."
Assert ($externalOfficial.Count -ge [int]$protocol.source_policy.minimum_external_primary_or_official) "External primary/official minimum not met."
Assert ($researchSources.Count -ge [int]$protocol.source_policy.minimum_research) "Research minimum not met."
Assert ($contrary.Count -ge [int]$protocol.source_policy.minimum_contrary_findings) "Contrary-evidence minimum not met."
Assert ($research.counts.sources -eq @($research.sources).Count -and $research.counts.external_primary_or_official -eq $externalOfficial.Count -and $research.counts.research -eq $researchSources.Count -and $research.counts.contrary_findings -eq $contrary.Count) "Declared research counts are stale."

$sourceIds = [Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)
foreach ($source in $research.sources) {
    Assert ($sourceIds.Add([string]$source.id)) "Duplicate research source: $($source.id)"
    foreach ($field in @("title", "locator", "pin", "accessed_on", "finding", "caution")) {
        Assert (-not [string]::IsNullOrWhiteSpace([string]$source.$field)) "Source $($source.id) lacks $field."
    }
}

foreach ($property in $results.input_hashes.PSObject.Properties) {
    Assert ($property.Value -ceq (File-Hash $property.Name)) "Result input hash is stale: $($property.Name)"
}

$modelOutputA = Normalized-Output "model.ps1"
$modelOutputB = Normalized-Output "model.ps1"
$independentOutputA = Normalized-Output "independent-model.ps1"
$independentOutputB = Normalized-Output "independent-model.ps1"
$wireOutputA = Normalized-Output "wire-model.ps1"
$wireOutputB = Normalized-Output "wire-model.ps1"
Assert ($modelOutputA -ceq $modelOutputB) "Candidate model is nondeterministic."
Assert ($independentOutputA -ceq $independentOutputB) "Independent model is nondeterministic."
Assert ($wireOutputA -ceq $wireOutputB) "Wire model is nondeterministic."
Assert ((Text-Hash $modelOutputA) -ceq $results.comparison.model_output_hash) "Candidate model output changed."
Assert ((Text-Hash $independentOutputA) -ceq $results.comparison.independent_output_hash) "Independent model output changed."
Assert ((Text-Hash $wireOutputA) -ceq $results.comparison.wire_output_hash) "Wire model output changed."

$model = $modelOutputA | ConvertFrom-Json
$independent = $independentOutputA | ConvertFrom-Json
$wire = $wireOutputA | ConvertFrom-Json
Assert ($model.frozen_cases -eq 64 -and $model.frozen_mutations -eq 36 -and $model.research_sources -eq 50) "Candidate model counts changed."
Assert (@($model.candidates).Count -eq 5 -and @($model.candidates | Where-Object hard_pass).Count -eq 3) "Hard-pass candidate set changed."
Assert ($model.selected -ceq "self_describing_snapshot_kernel_with_stateful_lsp_and_stateless_mcp_facades" -and $model.selected_score -eq 243) "Selected architecture or score changed."
Assert ($model.single_axis_winner_changes -eq 0 -and $model.doubled_wire_penalty_winner -ceq $model.selected) "Architecture sensitivity changed."
Assert ($model.mutation_links_nonempty) "A frozen mutation lacks a detector."

Assert ($independent.authority_state_space -eq 4320 -and $independent.future_exact_applicable_states -eq 1 -and $independent.m1e2_applicable_states -eq 0) "Independent authority state space changed."
Assert ($independent.unsafe_applicable_states -eq 0 -and $independent.incomplete_applicable_states -eq 0 -and $independent.stale_applicable_states -eq 0 -and $independent.self_approved_applicable_states -eq 0 -and $independent.invalid_grant_applicable_states -eq 0) "Unsafe, incomplete, stale, self-approved, or invalid-grant state became applicable."
Assert ($independent.lifecycle_valid_transitions -eq 8 -and $independent.lifecycle_rejected_transitions -eq 16 -and $independent.transitive_delta_order_independent) "Lifecycle or transitive capability model changed."
Assert (-not $independent.notifications_authorize -and -not $independent.adapters_import_authority -and -not $independent.session_ids_are_authority) "Notification, adapter, or session metadata gained authority."

$layered = @($wire.designs | Where-Object id -CEQ "layered_snapshot")[0]
$stateful = @($wire.designs | Where-Object id -CEQ "stateful_anvl")[0]
$mcp = @($wire.designs | Where-Object id -CEQ "mcp_stateless")[0]
Assert ($layered.framed_or_proxy_bytes -eq 3908 -and $stateful.framed_or_proxy_bytes -eq 2292 -and $mcp.framed_or_proxy_bytes -eq 7329) "Wire proxy changed."
Assert ($wire.layered_over_stateful_framed_overhead_basis_points -eq 7051 -and $layered.hidden_authority_facts -eq 0 -and $stateful.hidden_authority_facts -eq 3) "Wire overhead or hidden-authority result changed."
Assert ($wire.dependency_comparison.standard_library_framing.selected -and -not $wire.dependency_comparison.hand_written_json.selected -and $wire.dependency_comparison.serde_json.selected -and -not $wire.dependency_comparison.lsp_or_async_framework.selected) "Dependency comparison changed."
Assert ($wire.production_dependency_decision -ceq "standard_library_framing_plus_locked_serde_and_serde_json_after_owner_approved_fail_first_boundary") "Production dependency boundary changed."

$proposal = Get-Content -Raw -LiteralPath (Join-Path $root "proposal.md")
foreach ($needle in @(
    "Decision 0033", "protocol 0.3.2", "standard LSP", "self-describing",
    "quarantined", "analysis-only", "four immutable", "Requirement", "Grant",
    "method_unavailable", "serde_json", "MCP 2026-07-28", "owner-approved"
)) {
    Assert ($proposal.Contains($needle, [StringComparison]::OrdinalIgnoreCase)) "Owner proposal misses: $needle"
}
Assert ($owner.proposal_hash -ceq (File-Hash "proposal.md") -and $owner.review_packet_hash -ceq (File-Hash "review-packet.md")) "Owner packet hash is stale."

$taskPath = Join-Path $repo "tasks/M1E-002.json"
Assert (Test-Path -LiteralPath $taskPath -PathType Leaf) "M1E-002 task plan is missing."
$task = Get-Content -Raw -LiteralPath $taskPath | ConvertFrom-Json
Assert ($task.id -ceq "M1E-002") "M1E-002 task identity changed."

Assert ($competitive.schema -ceq "anvl-competitive-floor-addendum/1" -and $competitive.task -ceq "M1E-002" -and $competitive.timing -ceq "post_scoring_pre_owner_promotion") "Competitive addendum identity or timing changed."
Assert ($competitive.frozen_experiment_unchanged -and @($competitive.sources).Count -eq 5 -and @($competitive.assessment).Count -eq 4) "Competitive floor or frozen-experiment boundary changed."
Assert (-not $competitive.architecture_impact.candidate_or_score_changed -and $competitive.architecture_impact.claim.Contains("No current parity", [StringComparison]::Ordinal)) "Competitive addendum silently changed selection or made a parity claim."

$decisionPath = Join-Path $repo "spec/decisions/0033-self-describing-compiler-service.md"
if ($results.status -ceq "owner_decision_required") {
    Assert ($task.status -ceq "blocked_on_owner_decision" -and -not $task.development.behavior_change -and $task.development.strategy -ceq "validation_first") "M1E-002 is not correctly classified for the non-behavioral owner-gated phase."
    Assert ($task.development.rationale.Contains("before any production server", [StringComparison]::OrdinalIgnoreCase) -and $task.development.rationale.Contains("strategy tdd", [StringComparison]::OrdinalIgnoreCase)) "M1E-002 does not require a TDD transition before production."
    Assert ($task.completion_dependencies.external -ccontains "owner_decision") "M1E-002 owner dependency disappeared."
    Assert ($owner.approval -ceq "pending" -and $null -eq $owner.reviewer -and $null -eq $owner.decision -and $null -eq $owner.approved_on) "Owner review was inferred before approval."
    Assert (-not (Test-Path -LiteralPath $decisionPath)) "Decision 0033 exists before owner approval."
    Assert (-not (Test-Path -LiteralPath (Join-Path $repo "crates/anvl-service"))) "Production service exists before owner approval."
}
else {
    Assert ($results.status -in @("approved_implementation_active", "approved_implemented_platform_reproduced")) "Unknown experiment status."
    Assert ($owner.approval -ceq "approved" -and $owner.reviewer -ceq "hereswilson" -and $owner.decision -ceq "0033") "Owner approval is missing."
    Assert (Test-Path -LiteralPath $decisionPath -PathType Leaf) "Approved Decision 0033 is missing."
    Assert ($task.status -in @("in_progress", "complete") -and $task.development.behavior_change -and $task.development.strategy -ceq "tdd") "Approved M1E-002 did not transition to TDD production work."
    Assert (-not ($task.completion_dependencies.external -ccontains "owner_decision")) "Satisfied owner dependency remains open."
}

if ($results.status -ceq "approved_implemented_platform_reproduced") {
    Assert ($task.status -ceq "complete") "Reproduced M1E-002 task is not complete."
    $tdd = Read-Json "production-tdd.json"
    $mutations = Read-Json "production-mutations.json"
    $measurements = Read-Json "production-measurements.json"
    $platform = Read-Json "platform-conformance.json"
    Assert ($tdd.task -ceq "M1E-002" -and $tdd.strategy -ceq "fail_first_tdd" -and $tdd.red.exit_code -ne 0 -and $tdd.green.exit_code -eq 0 -and $tdd.green.passed -ge 10) "Production TDD evidence is incomplete."
    Assert ($mutations.task -ceq "M1E-002" -and $mutations.killed -eq 36 -and $mutations.total -eq 36 -and @($mutations.mutants).Count -eq 36) "Production mutation evidence is incomplete."
    $productionMutationIds = @($mutations.mutants.id | Sort-Object) -join "`n"
    $frozenMutationIds = @($holdouts.mutations.id | Sort-Object) -join "`n"
    Assert ($productionMutationIds -ceq $frozenMutationIds) "Production mutation identities do not match the frozen holdouts."
    Assert ($measurements.iterations -ge 20 -and $measurements.workload.median_elapsed_ns -gt 0 -and $measurements.workload.input_bytes -gt 0 -and $measurements.workload.output_bytes -gt 0 -and $measurements.memory_and_context.retained_input_plus_output_capacity_bytes -gt 0 -and $measurements.structural_proxies.release_executable_bytes -gt 0) "Production measurements are incomplete."
    Assert ($platform.windows.aggregate_check_passed -and $platform.ubuntu_wsl.aggregate_check_passed -and $platform.ubuntu_wsl.network -ceq "locked_offline" -and $platform.windows.canonical_result_matches -and $platform.ubuntu_wsl.canonical_result_matches) "Two-platform protocol reproduction is incomplete."
    Assert ($platform.windows.canonical_result_sha256 -ceq $platform.canonical_result_sha256 -and $platform.ubuntu_wsl.canonical_result_sha256 -ceq $platform.canonical_result_sha256) "Canonical protocol transcript differs by platform."
}

Write-Host "Protocol service experiment verified: 64 cases, 36 mutations, 50 sources, five designs, 4320 authority states, zero unsafe/incomplete/stale/self-approved/invalid-grant applications; status $($results.status)."
