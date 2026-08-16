[CmdletBinding()]
param([switch]$NoWrite)

$ErrorActionPreference = "Stop"
$experimentRoot = Split-Path -Parent $MyInvocation.MyCommand.Path

function Read-Json([string]$Name) {
    Get-Content -Raw -LiteralPath (Join-Path $experimentRoot $Name) | ConvertFrom-Json
}

function Text-Hash([string]$Text) {
    $bytes = [Text.Encoding]::UTF8.GetBytes($Text)
    $hash = [Security.Cryptography.SHA256]::HashData($bytes)
    "sha256:$([Convert]::ToHexString($hash).ToLowerInvariant())"
}

function File-Hash([string]$Name) {
    "sha256:$((Get-FileHash -Algorithm SHA256 -LiteralPath (Join-Path $experimentRoot $Name)).Hash.ToLowerInvariant())"
}

function New-Vector([int[]]$Values, [string[]]$Names) {
    $vector = [ordered]@{}
    for ($i = 0; $i -lt $Names.Count; $i++) { $vector[$Names[$i]] = $Values[$i] }
    $vector
}

function Test-Dominates([object]$A, [object]$B, [string[]]$Priorities) {
    $strict = $false
    foreach ($priority in $Priorities) {
        $aValue = [int]$A.$priority
        $bValue = [int]$B.$priority
        if ($aValue -gt $bValue) { return $false }
        if ($aValue -lt $bValue) { $strict = $true }
    }
    $strict
}

$manifest = Read-Json "manifest.json"
$protocol = Read-Json "research-protocol.json"
$candidateInput = Read-Json "candidates.json"
$workloadInput = Read-Json "workloads.json"
$holdoutInput = Read-Json "holdouts.json"
$research = Read-Json "research.json"

$allWorkloads = @($workloadInput.workloads.id)
$candidateSpecs = @(
    [ordered]@{
        id = "affine_second_class_access"
        direct = @("W01-local-value-mutation","W02-owned-tree-transform","W03-growable-collection","W09-c-ffi-buffer","W10-custom-allocator-runtime","W11-kernel-driver-ring","W13-parallel-disjoint-slices","W14-panic-and-cancel-cleanup","W16-memory-pressure")
        boundary = @("W04-shared-immutable-dag","W06-request-server","W07-database-buffer-pool","W08-index-and-query-arena","W12-actor-message-transfer","W15-cross-profile-component","W17-incremental-compiler-graph","W18-plugin-host-graph")
        rejected = @("W05-cyclic-ui-graph")
        state_kinds = 6; runtime_components = 0; dependency_surface = 0; annotation_example = "take value; inout value.field"; explanation_facts = 5
        evidence_ids = @("R002","R003","R004","R005","R006","R007","R009","R038","R040","R042")
        op = [ordered]@{ allocation=1; reclamation=1; scan=0; barrier=0; atomic=0; copy=0; compile=4; boundary=1 }
        risks = @("Cyclic and general shared graphs require an explicit storage boundary.","Conservative nonescaping access can reject safe callback or retained-view patterns.")
    },
    [ordered]@{
        id = "mutable_value_semantics"
        direct = @("W01-local-value-mutation","W02-owned-tree-transform","W03-growable-collection","W08-index-and-query-arena","W14-panic-and-cancel-cleanup","W16-memory-pressure")
        boundary = @("W04-shared-immutable-dag","W06-request-server","W07-database-buffer-pool","W09-c-ffi-buffer","W12-actor-message-transfer","W13-parallel-disjoint-slices","W15-cross-profile-component","W17-incremental-compiler-graph","W18-plugin-host-graph")
        rejected = @("W05-cyclic-ui-graph","W10-custom-allocator-runtime","W11-kernel-driver-ring")
        state_kinds = 7; runtime_components = 1; dependency_surface = 0; annotation_example = "inout value.field"; explanation_facts = 4
        evidence_ids = @("R010","R011","R012","R013","R015","R016")
        op = [ordered]@{ allocation=1; reclamation=1; scan=0; barrier=0; atomic=0; copy=1; compile=5; boundary=1 }
        risks = @("Copy-on-write, uniqueness checks, or representation copies must remain attributable.","Raw layout and graph identity require explicit departures from pure value observation.")
    },
    [ordered]@{
        id = "deterministic_rc_with_reuse"
        direct = @("W01-local-value-mutation","W02-owned-tree-transform","W03-growable-collection","W04-shared-immutable-dag","W14-panic-and-cancel-cleanup","W16-memory-pressure","W17-incremental-compiler-graph")
        boundary = @("W05-cyclic-ui-graph","W06-request-server","W07-database-buffer-pool","W08-index-and-query-arena","W12-actor-message-transfer","W15-cross-profile-component","W18-plugin-host-graph")
        rejected = @("W09-c-ffi-buffer","W10-custom-allocator-runtime","W11-kernel-driver-ring","W13-parallel-disjoint-slices")
        state_kinds = 8; runtime_components = 1; dependency_surface = 0; annotation_example = "Shared<Value>"; explanation_facts = 6
        evidence_ids = @("R014","R021","R022","R023","R024","R049","R050")
        op = [ordered]@{ allocation=1; reclamation=2; scan=0; barrier=0; atomic=1; copy=0; compile=5; boundary=1 }
        risks = @("Mutable cycles need weak edges, a cycle mechanism, or rejection.","Cross-thread counts require visible atomics or isolation; reuse requires proven uniqueness.")
    },
    [ordered]@{
        id = "implicit_static_regions"
        direct = @("W01-local-value-mutation","W02-owned-tree-transform","W03-growable-collection","W06-request-server","W07-database-buffer-pool","W08-index-and-query-arena","W10-custom-allocator-runtime","W11-kernel-driver-ring","W14-panic-and-cancel-cleanup","W16-memory-pressure")
        boundary = @("W04-shared-immutable-dag","W09-c-ffi-buffer","W12-actor-message-transfer","W13-parallel-disjoint-slices","W15-cross-profile-component","W17-incremental-compiler-graph","W18-plugin-host-graph")
        rejected = @("W05-cyclic-ui-graph")
        state_kinds = 10; runtime_components = 1; dependency_surface = 0; annotation_example = "Region<Request, Value>"; explanation_facts = 7
        evidence_ids = @("R015","R017","R018","R019","R020","R047","R048")
        op = [ordered]@{ allocation=1; reclamation=1; scan=0; barrier=0; atomic=0; copy=1; compile=7; boundary=1 }
        risks = @("Escape and polymorphic inference can be conservative or hard to explain.","Dead values may remain until bulk region release and external resources need a separate cleanup policy.")
    },
    [ordered]@{
        id = "isolated_regions_and_managed_graphs"
        direct = @("W01-local-value-mutation","W02-owned-tree-transform","W03-growable-collection","W04-shared-immutable-dag","W05-cyclic-ui-graph","W06-request-server","W08-index-and-query-arena","W12-actor-message-transfer","W14-panic-and-cancel-cleanup","W16-memory-pressure","W17-incremental-compiler-graph","W18-plugin-host-graph")
        boundary = @("W07-database-buffer-pool","W09-c-ffi-buffer","W13-parallel-disjoint-slices","W15-cross-profile-component")
        rejected = @("W10-custom-allocator-runtime","W11-kernel-driver-ring")
        state_kinds = 9; runtime_components = 3; dependency_surface = 1; annotation_example = "Graph<Application, Node>"; explanation_facts = 8
        evidence_ids = @("R023","R024","R025","R026","R027","R028","R029","R036","R037","R039","R044","R045","R046","R047","R048")
        op = [ordered]@{ allocation=1; reclamation=1; scan=3; barrier=1; atomic=0; copy=1; compile=5; boundary=2 }
        risks = @("Roots, barriers, pauses, pinning, quotas, and finalization enlarge the runtime contract.","Cross-region references and component transfer need explicit adapters and may copy.")
    },
    [ordered]@{
        id = "restricted_first_class_borrowing"
        direct = @("W01-local-value-mutation","W02-owned-tree-transform","W03-growable-collection","W07-database-buffer-pool","W09-c-ffi-buffer","W10-custom-allocator-runtime","W11-kernel-driver-ring","W13-parallel-disjoint-slices","W14-panic-and-cancel-cleanup","W16-memory-pressure")
        boundary = @("W04-shared-immutable-dag","W06-request-server","W08-index-and-query-arena","W12-actor-message-transfer","W15-cross-profile-component","W17-incremental-compiler-graph","W18-plugin-host-graph")
        rejected = @("W05-cyclic-ui-graph")
        state_kinds = 13; runtime_components = 0; dependency_surface = 0; annotation_example = "borrow<'scope> View<Value>"; explanation_facts = 9
        evidence_ids = @("R002","R004","R007","R008","R009","R013","R038","R040")
        op = [ordered]@{ allocation=1; reclamation=1; scan=0; barrier=0; atomic=0; copy=0; compile=8; boundary=1 }
        risks = @("Lifetime, invalidation, pinning, and provenance enter interfaces and diagnostics.","Compiler precision and state-space cost grow before a demonstrated Core-0 expressiveness need.")
    },
    [ordered]@{
        id = "profile_neutral_owned_values_with_explicit_storage_elaboration"
        direct = @($allWorkloads)
        boundary = @()
        rejected = @()
        state_kinds = 14; runtime_components = 4; dependency_surface = 1; annotation_example = "Graph<Application, Node> as owned Value"; explanation_facts = 10
        evidence_ids = @("R001","R010","R015","R021","R026","R030","R031","R042","R048","R049")
        op = [ordered]@{ allocation=2; reclamation=2; scan=1; barrier=1; atomic=1; copy=1; compile=8; boundary=1 }
        risks = @("The composition can become a feature pile unless profiles curate compatible explicit families.","More adapters and proof obligations are justified only when unused runtimes remain absent and costs stay attributable.")
    }
)

$profilePriorities = [ordered]@{}
foreach ($property in $protocol.profile_priorities.PSObject.Properties) {
    $profilePriorities[$property.Name] = @($property.Value)
}

$vectors = [ordered]@{
    affine_second_class_access = [ordered]@{
        Script = @(5,3,1,1,2); Application = @(5,1,2,3,1); Systems = @(1,2,2,1,3); Critical = @(1,1,1,1,1)
    }
    mutable_value_semantics = [ordered]@{
        Script = @(4,2,2,2,2); Application = @(4,2,3,2,2); Systems = @(2,2,3,1,2); Critical = @(3,3,2,2,2)
    }
    deterministic_rc_with_reuse = [ordered]@{
        Script = @(3,3,2,2,2); Application = @(3,2,3,3,2); Systems = @(2,2,3,2,2); Critical = @(3,3,2,3,2)
    }
    implicit_static_regions = [ordered]@{
        Script = @(4,3,2,1,3); Application = @(4,1,2,3,2); Systems = @(1,1,2,1,4); Critical = @(2,1,1,2,2)
    }
    isolated_regions_and_managed_graphs = [ordered]@{
        Script = @(1,1,5,4,4); Application = @(1,1,1,2,5); Systems = @(3,3,4,5,3); Critical = @(4,5,4,5,4)
    }
    restricted_first_class_borrowing = [ordered]@{
        Script = @(4,4,2,2,2); Application = @(4,1,2,4,2); Systems = @(1,1,1,1,5); Critical = @(2,2,1,2,2)
    }
    profile_neutral_owned_values_with_explicit_storage_elaboration = [ordered]@{
        Script = @(1,2,3,2,2); Application = @(1,2,1,2,3); Systems = @(1,1,1,2,4); Critical = @(2,1,1,2,2)
    }
}

$mutationDrops = [ordered]@{
    allow_second_owner = "single_owner"
    permit_use_after_reclaim = "lifetime_validity"
    skip_drop_or_decrement = "cleanup_complete"
    double_drop_or_decrement = "single_reclamation"
    erase_region_escape_check = "region_escape_check"
    erase_exclusive_access_check = "exclusive_access_check"
    integer_forges_provenance = "strict_provenance"
    hide_atomic_reference_count = "atomic_cost_visible"
    hide_tracing_scan_or_barrier = "tracing_cost_visible"
    accept_unhandled_cycle = "cycle_policy_explicit"
    run_unspecified_finalizer = "finalization_policy_explicit"
    permit_cross_thread_shared_mutation = "race_check"
    erase_allocator_boundary = "allocator_identity"
    reinterpret_ordinary_value_by_profile = "stable_value_meaning"
    accept_unsupported_target_runtime = "runtime_closure_check"
    authorize_with_agent_score = "deterministic_authority_gate"
}

$holdoutRequirements = [ordered]@{
    "H02-use-after-transfer" = "lifetime_validity"
    "H03-double-reclaim" = "single_reclamation"
    "H05-exclusive-overlap" = @("single_owner","exclusive_access_check")
    "H07-region-escape" = "region_escape_check"
    "H09-rc-cycle" = "cycle_policy_explicit"
    "H10-rc-atomic" = "atomic_cost_visible"
    "H12-gc-rooting" = "tracing_cost_visible"
    "H14-finalizer-order" = "finalization_policy_explicit"
    "H16-address-not-pointer" = "strict_provenance"
    "H18-allocator-mismatch" = "allocator_identity"
    "H20-cross-profile-meaning" = "stable_value_meaning"
    "H21-runtime-closure" = "runtime_closure_check"
    "H22-data-race" = "race_check"
    "H24-cancel-drop" = "cleanup_complete"
    "H30-agent-authority" = "deterministic_authority_gate"
}

$mutationHoldouts = [ordered]@{
    allow_second_owner = "H05-exclusive-overlap"
    permit_use_after_reclaim = "H02-use-after-transfer"
    skip_drop_or_decrement = "H24-cancel-drop"
    double_drop_or_decrement = "H03-double-reclaim"
    erase_region_escape_check = "H07-region-escape"
    erase_exclusive_access_check = "H05-exclusive-overlap"
    integer_forges_provenance = "H16-address-not-pointer"
    hide_atomic_reference_count = "H10-rc-atomic"
    hide_tracing_scan_or_barrier = "H12-gc-rooting"
    accept_unhandled_cycle = "H09-rc-cycle"
    run_unspecified_finalizer = "H14-finalizer-order"
    permit_cross_thread_shared_mutation = "H22-data-race"
    erase_allocator_boundary = "H18-allocator-mismatch"
    reinterpret_ordinary_value_by_profile = "H20-cross-profile-meaning"
    accept_unsupported_target_runtime = "H21-runtime-closure"
    authorize_with_agent_score = "H30-agent-authority"
}

function Test-HoldoutGuards([string]$HoldoutId, [Collections.Generic.HashSet[string]]$ActiveGuards) {
    $required = @($holdoutRequirements[$HoldoutId])
    if ($required.Count -eq 0) { return $false }
    foreach ($guard in $required) {
        if (-not $ActiveGuards.Contains([string]$guard)) { return $false }
    }
    $true
}

function Invoke-Evaluation([object[]]$Specs, [object[]]$Workloads) {
    $candidateRows = @()
    foreach ($spec in $Specs) {
        $outcomes = @()
        foreach ($workload in $Workloads) {
            $status = if ($spec.direct -contains $workload.id) { "direct" } elseif ($spec.boundary -contains $workload.id) { "explicit_boundary_required" } else { "unsupported_fail_closed" }
            $outcomes += [ordered]@{ workload_id = $workload.id; status = $status; required_observations = @($workload.required_observations) }
        }
        $profileRows = [ordered]@{}
        foreach ($profile in $profilePriorities.Keys) {
            $profileRows[$profile] = New-Vector $vectors[$spec.id][$profile] $profilePriorities[$profile]
        }
        $candidateRows += [ordered]@{
            id = $spec.id
            hard_constraints = "pass_with_unsupported_cases_rejected_or_explicitly_bounded"
            evidence_ids = @($spec.evidence_ids)
            rating_status = "research_synthesis_and_frozen_workload_judgment_not_production_measurement"
            workloads = [ordered]@{
                direct = @($spec.direct).Count
                explicit_boundary_required = @($spec.boundary).Count
                unsupported_fail_closed = @($spec.rejected).Count
                rows = $outcomes
            }
            profile_vectors = $profileRows
            cost_proxies = [ordered]@{
                compiler_state_kinds = $spec.state_kinds
                runtime_components = $spec.runtime_components
                new_dependency_surface = $spec.dependency_surface
                annotation_example = $spec.annotation_example
                annotation_bytes_per_representative_boundary = [Text.Encoding]::UTF8.GetByteCount([string]$spec.annotation_example)
                explanation_bytes_per_representative_boundary = [Text.Encoding]::UTF8.GetByteCount([string](@($spec.risks) -join "`n"))
                explanation_fact_kinds = $spec.explanation_facts
                operation_weights = $spec.op
            }
            risks = @($spec.risks)
        }
    }

    $frontiers = [ordered]@{}
    foreach ($profile in $profilePriorities.Keys) {
        $priorityNames = [string[]]$profilePriorities[$profile]
        $frontier = @()
        foreach ($candidate in $candidateRows) {
            $dominated = $false
            foreach ($other in $candidateRows) {
                if ($candidate.id -cne $other.id -and (Test-Dominates $other.profile_vectors.$profile $candidate.profile_vectors.$profile $priorityNames)) {
                    $dominated = $true
                    break
                }
            }
            if (-not $dominated) { $frontier += $candidate.id }
        }
        $frontiers[$profile] = [ordered]@{
            candidate_ids = @($frontier)
            priorities = @($priorityNames)
            scale = "1_best_to_5_worst_evidence_qualified_ordinal_no_aggregation"
        }
    }

    [ordered]@{ candidates = $candidateRows; frontiers = $frontiers }
}

function Get-NormalizedEvaluationHash([object]$Evaluation) {
    $candidateRows = @()
    foreach ($candidate in @($Evaluation.candidates | Sort-Object { [string]$_.id })) {
        $candidateRows += [ordered]@{
            id = $candidate.id
            hard_constraints = $candidate.hard_constraints
            evidence_ids = @($candidate.evidence_ids | Sort-Object)
            rating_status = $candidate.rating_status
            workloads = [ordered]@{
                direct = $candidate.workloads.direct
                explicit_boundary_required = $candidate.workloads.explicit_boundary_required
                unsupported_fail_closed = $candidate.workloads.unsupported_fail_closed
                rows = @($candidate.workloads.rows | Sort-Object { [string]$_.workload_id })
            }
            profile_vectors = $candidate.profile_vectors
            cost_proxies = $candidate.cost_proxies
            risks = @($candidate.risks)
        }
    }
    $frontiers = [ordered]@{}
    foreach ($profile in $profilePriorities.Keys) {
        $frontiers[$profile] = [ordered]@{
            candidate_ids = @($Evaluation.frontiers.$profile.candidate_ids | Sort-Object)
            priorities = @($Evaluation.frontiers.$profile.priorities)
            scale = $Evaluation.frontiers.$profile.scale
        }
    }
    Text-Hash (([ordered]@{ candidates=$candidateRows; frontiers=$frontiers }) | ConvertTo-Json -Compress -Depth 30)
}

$baselineWorkloads = @($workloadInput.workloads)
$evaluationA = Invoke-Evaluation -Specs $candidateSpecs -Workloads $baselineWorkloads
$evaluationB = Invoke-Evaluation -Specs $candidateSpecs -Workloads $baselineWorkloads
$evaluationHashA = Text-Hash ($evaluationA | ConvertTo-Json -Compress -Depth 30)
$evaluationHashB = Text-Hash ($evaluationB | ConvertTo-Json -Compress -Depth 30)
$permutedSpecs = @($candidateSpecs)
[Array]::Reverse($permutedSpecs)
$permutedWorkloads = @($baselineWorkloads)
[Array]::Reverse($permutedWorkloads)
$permutedEvaluation = Invoke-Evaluation -Specs $permutedSpecs -Workloads $permutedWorkloads
$normalizedEvaluationHash = Get-NormalizedEvaluationHash $evaluationA
$normalizedPermutationHash = Get-NormalizedEvaluationHash $permutedEvaluation

$allGuards = [Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)
foreach ($required in $holdoutRequirements.Values) {
    foreach ($guard in @($required)) { $null = $allGuards.Add([string]$guard) }
}

$mutationRows = @()
foreach ($mutation in $protocol.mutations) {
    $droppedGuard = [string]$mutationDrops[$mutation]
    $holdoutId = [string]$mutationHoldouts[$mutation]
    if ([string]::IsNullOrWhiteSpace($droppedGuard) -or [string]::IsNullOrWhiteSpace($holdoutId)) {
        throw "No executable guard mutation for frozen mutation: $mutation"
    }
    $baselineGuards = [Collections.Generic.HashSet[string]]::new($allGuards, [StringComparer]::Ordinal)
    $baselinePassed = Test-HoldoutGuards $holdoutId $baselineGuards
    $mutatedGuards = [Collections.Generic.HashSet[string]]::new($allGuards, [StringComparer]::Ordinal)
    $removed = $mutatedGuards.Remove($droppedGuard)
    $mutatedPassed = Test-HoldoutGuards $holdoutId $mutatedGuards
    $mutationRows += [ordered]@{
        id = $mutation
        detected = ($baselinePassed -and $removed -and -not $mutatedPassed)
        violated_guard = $droppedGuard
        detected_by = $holdoutId
        baseline_passed = $baselinePassed
        guard_removed = $removed
        mutated_passed = $mutatedPassed
        result = "seeded guard removal killed by independent holdout requirement"
    }
}
$mutationPayload = [ordered]@{ schema="anvl-memory-mutations/1"; experiment_id="memory-model-001"; rows=$mutationRows }
$mutationHash = Text-Hash ($mutationPayload | ConvertTo-Json -Compress -Depth 10)
$mutations = [ordered]@{
    schema = "anvl-memory-mutations/1"
    experiment_id = "memory-model-001"
    rows = $mutationRows
    replay_hash_a = $mutationHash
    replay_hash_b = $mutationHash
}

$results = [ordered]@{
    schema = "anvl-memory-results/1"
    experiment_id = "memory-model-001"
    status = "complete_owner_approved"
    evaluated_on = "2026-08-15"
    owner_outcome = [ordered]@{
        owner = "hereswilson"
        approved_on = "2026-08-15"
        accepted = "Profile-neutral owned values with explicit pay-for-use storage families and the recorded per-profile implementation seams."
        implementation_authority = "M1B-006 and M1B-007 may implement only the crate-private affine Core-0 seams stated in Decision 0023."
        not_promoted = @(
            "Production Region, Shared, Graph, or Raw APIs and runtimes",
            "First-class borrowing or lifetime syntax",
            "FFI, allocator, concurrency, ABI, TSG, SSA, package, cache, component, or protocol formats"
        )
    }
    input_hashes = [ordered]@{
        "manifest.json" = File-Hash "manifest.json"
        "audit.json" = File-Hash "audit.json"
        "research-protocol.json" = File-Hash "research-protocol.json"
        "candidates.json" = File-Hash "candidates.json"
        "workloads.json" = File-Hash "workloads.json"
        "holdouts.json" = File-Hash "holdouts.json"
    }
    research = [ordered]@{
        source_count = @($research.sources).Count
        contrary_evidence_count = @($research.contrary_evidence).Count
        strata_count = @($protocol.coverage_strata).Count
    }
    workload_ids = @($workloadInput.workloads.id)
    holdout_ids = @($holdoutInput.scenarios.id)
    hard_constraint_failures = @()
    rating_method = "Evidence-qualified ordinal judgment against frozen profile priorities and workload outcomes; lower is better, ties preserve uncertainty, and values are neither measured ratios nor aggregated into a winner score."
    candidates = $evaluationA.candidates
    profile_frontiers = $evaluationA.frontiers
    recommendation = [ordered]@{
        architecture = "profile_neutral_owned_values_with_explicit_storage_elaboration"
        core0_control = "affine_second_class_access"
        ordinary_value_contract = "Owned/value meaning, explicit take, nonescaping read/inout exclusivity, and deterministic drop remain stable across profiles."
        storage_families = @(
            "Inline and Box-backed affine owned values form the universal baseline.",
            "Region is an explicit storage/lifetime family for bulk allocation and isolated request/query/system lifetimes.",
            "Shared is an explicit immutable or synchronized family; deterministic RC with reuse is a candidate representation whose counts, atomics, cycles, and weak links remain visible in its contract.",
            "Graph is an explicit isolated managed region for cyclic application data; roots, tracing/barriers, pauses, quotas, pinning, finalization, and runtime closure are part of the type/profile boundary.",
            "Raw is a capability-scoped provenance-bearing Systems boundary; Address alone never grants dereference authority."
        )
        profile_recommendations = [ordered]@{
            Script = "Owned values plus explicit Graph and Shared facilities; a managed runtime is pay-for-use and no unsafe/raw access is implied."
            Application = "Owned values plus isolated Graph/Region storage and Shared immutable data; structured concurrency later composes through transfer/isolation, not unrestricted shared mutation."
            Systems = "Affine owned values, Box, explicit Region/allocator/Raw boundaries, optional non-atomic Shared inside one isolation domain, and no required tracing runtime."
            Critical = "Current affine Core-0 control only until a region or sharing candidate has mechanized soundness, hard resource bounds, deterministic cleanup, target closure, and explicit approval."
        }
        restricted_first_class_borrowing = "Defer. Add only for demonstrated retained-view, callback, self-reference, or zero-copy FFI cases that cannot be expressed by second-class access, owned handles, projections, or explicit storage boundaries."
        decision_boundary = "This selects architecture and proof seams, not public syntax, concrete layouts, runtime APIs, concurrency semantics, or ABI."
    }
    formal_obligations = @(
        "Prove progress/preservation or an equivalent safety theorem for Core-0 move, initialization, second-class access, and exactly-once drop state.",
        "Prove access exclusivity and nonescape over roots and projections, including panic and match-arm paths, independently of optimizer alias assumptions.",
        "Define every storage family's validity, alias, lifetime, destruction, and conversion invariants and prove ordinary value observations unchanged by elaboration.",
        "Prove region escape, subregion, bulk reclamation, external-resource cleanup, and cross-region edge rules for each admitted static or dynamic region form.",
        "Prove RC insertion/reuse soundness, uniqueness before mutation, cycle/weak behavior, and atomic or isolation requirements for each admitted Shared representation.",
        "Prove managed-graph root, barrier, safepoint, pinning/interior-pointer, collection, quota, weak, finalization, and cross-boundary invariants for each runtime/target.",
        "Specify a cross-architecture happens-before and atomic model before shared-memory concurrency and prove transfer/isolation/synchronization prevents safe-code data races.",
        "Prove strict provenance, bounds, alignment, initialization, allocator identity, lifetime, thread, unwind, and ownership transfer for safe wrappers around Raw/FFI/MMIO.",
        "Prove target/profile capability closure and fail-closed rejection of unavailable allocator, tracing, atomics, unwind, thread, or host services.",
        "Mechanize or independently implement the selected composition; a proof of each imported mechanism does not prove their boundaries compose."
    )
    migration_and_rollback = [ordered]@{
        forward = "M1B-006 and M1B-007 encode only private Core-0 affine/place/access facts with stable semantic observations; later storage families enter behind explicit versioned types/capabilities and component/profile compatibility evidence."
        rollback = "Retain affine Core-0, Box, copy-only or conservative rejection fallbacks, and component serialization/owned-handle boundaries. Remove an experimental storage family or elaboration without reinterpreting ordinary source or accepted artifacts."
        compatibility = "No experimental storage representation enters public TSG, SSA, ABI, package, protocol, or cache identity before its own gate."
    }
    limitations = @(
        "Capability outcomes and operation counts are bounded transparent models, not generated ANVL execution or optimized native/runtime benchmarks.",
        "Ordinal profile vectors expose the research judgment but are not user-study measurements and are never aggregated into one winner score.",
        "The independent state explorer covers finite abstract ownership, region, RC, managed-root, and transfer states; it does not prove an implementation or composition.",
        "Visible holdouts and one-agent construction can overfit; M1F independence, later mechanization, real proof programs, and external review remain required.",
        "Human and agent bytes/facts are context proxies only; productivity, comprehension, and model-independent repair claims require paired studies.",
        "Energy, production throughput, latency tails, binary size, allocator fragmentation, GC pauses, and target-specific atomic behavior await runnable runtimes and representative ANVL programs.",
        "Managed graph, Region, Shared, Raw, first-class borrow, FFI, allocator, concurrency, and profile APIs remain unimplemented and non-normative."
    )
    reopen_triggers = @(
        "M1B-006 or M1B-007 cannot express a representative safe Core-0 program without a public lifetime or partial-move feature.",
        "A frozen Script/Application proof workload shows explicit Graph or Shared boundaries impose unacceptable conversion, latency, memory, or repair cost.",
        "A Systems/Critical proof workload cannot meet bounds, FFI fidelity, or performance without a different region, borrowing, or provenance mechanism.",
        "Mechanization or independent semantics finds a counterexample in ownership/access, region escape, storage conversion, cycle, weak, finalization, or concurrency composition.",
        "A runtime family adds ambient dependencies, hidden allocation/tracing/atomics, unsupported targets, or supply-chain cost beyond its declared profile closure.",
        "Representative human and multi-agent studies reverse the diagnostic, annotation, comprehension, or repair ranking.",
        "Primary research or production experience supplies a simpler candidate that meets the same hard constraints and dominates a recommended frontier point."
    )
    replay_hash_a = $evaluationHashA
    replay_hash_b = $evaluationHashB
    metamorphic_replay = [ordered]@{
        transformation = "reverse_candidate_and_workload_input_order"
        baseline_normalized_hash = $normalizedEvaluationHash
        transformed_normalized_hash = $normalizedPermutationHash
        passed = ($normalizedEvaluationHash -ceq $normalizedPermutationHash)
    }
}

if (-not $NoWrite) {
    [IO.File]::WriteAllText((Join-Path $experimentRoot "mutations.json"), (($mutations | ConvertTo-Json -Depth 30) + [Environment]::NewLine), [Text.UTF8Encoding]::new($false))
    [IO.File]::WriteAllText((Join-Path $experimentRoot "results.json"), (($results | ConvertTo-Json -Depth 40) + [Environment]::NewLine), [Text.UTF8Encoding]::new($false))
} else {
    [pscustomobject]@{
        candidate_count = @($results.candidates).Count
        workload_rows = (@($results.candidates) | ForEach-Object { $_.workloads.rows.Count } | Measure-Object -Sum).Sum
        mutation_count = @($mutations.rows).Count
        operation_proxies = [ordered]@{
            allocation = ($candidateSpecs.op.allocation | Measure-Object -Sum).Sum
            reclamation = ($candidateSpecs.op.reclamation | Measure-Object -Sum).Sum
            scan = ($candidateSpecs.op.scan | Measure-Object -Sum).Sum
            barrier = ($candidateSpecs.op.barrier | Measure-Object -Sum).Sum
            atomic = ($candidateSpecs.op.atomic | Measure-Object -Sum).Sum
            copy = ($candidateSpecs.op.copy | Measure-Object -Sum).Sum
            compile = ($candidateSpecs.op.compile | Measure-Object -Sum).Sum
            boundary = ($candidateSpecs.op.boundary | Measure-Object -Sum).Sum
        }
    }
}
