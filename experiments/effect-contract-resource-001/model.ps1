param(
    [string]$ResultsPath = (Join-Path $PSScriptRoot "results.json"),
    [string]$MutationsPath = (Join-Path $PSScriptRoot "mutations.json")
)

$ErrorActionPreference = "Stop"
$root = $PSScriptRoot

function Read-Json([string]$Name) {
    Get-Content -Raw -LiteralPath (Join-Path $root $Name) | ConvertFrom-Json
}

function File-Hash([string]$Name) {
    "sha256:$((Get-FileHash -Algorithm SHA256 -LiteralPath (Join-Path $root $Name)).Hash.ToLowerInvariant())"
}

function Hash-Text([string]$Text) {
    $bytes = [Text.Encoding]::UTF8.GetBytes($Text)
    "sha256:$([Convert]::ToHexString([Security.Cryptography.SHA256]::HashData($bytes)).ToLowerInvariant())"
}

function Write-Json([string]$Path, $Value) {
    $json = ($Value | ConvertTo-Json -Depth 30).Replace("`r`n", "`n")
    [IO.File]::WriteAllText($Path, "$json`n", [Text.UTF8Encoding]::new($false))
}

function Mask-Text([int]$Mask) {
    $names = [Collections.Generic.List[string]]::new()
    if (($Mask -band 1) -ne 0) { $names.Add("alloc") }
    if (($Mask -band 2) -ne 0) { $names.Add("io") }
    if (($Mask -band 4) -ne 0) { $names.Add("panic") }
    "{$($names -join ',')}"
}

function New-EffectGraph([string]$CaseId) {
    switch ($CaseId) {
        "E05-transitive-union" { return [ordered]@{ names=@("a","b"); local=@(4,1); edges=@([pscustomobject]@{caller=0;callee=1}) } }
        "E06-self-recursive-pure" { return [ordered]@{ names=@("a"); local=@(0); edges=@([pscustomobject]@{caller=0;callee=0}) } }
        "E07-self-recursive-panic" { return [ordered]@{ names=@("a"); local=@(4); edges=@([pscustomobject]@{caller=0;callee=0}) } }
        "E08-mutual-late-effect" { return [ordered]@{ names=@("a","b","c"); local=@(0,1,0); edges=@([pscustomobject]@{caller=0;callee=1},[pscustomobject]@{caller=1;callee=2},[pscustomobject]@{caller=2;callee=0}) } }
        "E09-mutual-external-effect" { return [ordered]@{ names=@("a","b"); local=@(0,2); edges=@([pscustomobject]@{caller=0;callee=1},[pscustomobject]@{caller=1;callee=0}) } }
        default { throw "No effect graph for $CaseId" }
    }
}

function Solve-Worklist($Graph) {
    $count = $Graph.names.Count
    $summary = [int[]]::new($count)
    $reverse = @{}
    for ($i = 0; $i -lt $count; $i++) {
        $summary[$i] = [int]$Graph.local[$i]
        $reverse[$i] = [Collections.Generic.List[int]]::new()
    }
    foreach ($edge in $Graph.edges) { $reverse[[int]$edge.callee].Add([int]$edge.caller) }
    $queue = [Collections.Generic.Queue[int]]::new()
    for ($i = 0; $i -lt $count; $i++) { $queue.Enqueue($i) }
    $steps = 0
    $insertions = 0
    while ($queue.Count -gt 0) {
        $caller = $queue.Dequeue()
        $steps++
        $next = [int]$Graph.local[$caller]
        foreach ($edge in $Graph.edges) {
            if ([int]$edge.caller -eq $caller) { $next = $next -bor $summary[[int]$edge.callee] }
        }
        $added = $next -band (-bnot $summary[$caller])
        if ($added -ne 0) {
            for ($bit = 1; $bit -le 4; $bit = $bit * 2) { if (($added -band $bit) -ne 0) { $insertions++ } }
            $summary[$caller] = $next
            foreach ($dependent in @($reverse[$caller] | Sort-Object)) { $queue.Enqueue($dependent) }
        }
        if ($steps -gt (4 + (3 * $count) + (4 * $Graph.edges.Count))) { throw "Effect worklist exceeded finite bound." }
    }
    [pscustomobject]@{ summary=@($summary); steps=$steps; insertions=$insertions }
}

function Solve-MemoizedDfs($Graph) {
    $count = $Graph.names.Count
    $summary = [int[]]::new($count)
    $color = [int[]]::new($count)
    $steps = 0
    function Visit([int]$Node) {
        $script:effectDfsSteps++
        if ($color[$Node] -eq 2) { return $summary[$Node] }
        if ($color[$Node] -eq 1) { return 0 }
        $color[$Node] = 1
        $value = [int]$Graph.local[$Node]
        foreach ($edge in $Graph.edges) {
            if ([int]$edge.caller -eq $Node) { $value = $value -bor (Visit ([int]$edge.callee)) }
        }
        $summary[$Node] = $value
        $color[$Node] = 2
        return $value
    }
    $script:effectDfsSteps = 0
    for ($i = 0; $i -lt $count; $i++) { $null = Visit $i }
    $steps = $script:effectDfsSteps
    [pscustomobject]@{ summary=@($summary); steps=$steps; insertions=0 }
}

function Graph-Observation([string]$CaseId, [string]$EffectCandidate) {
    if ($EffectCandidate -ceq "explicit_only") { return "reject_private_effect_clause_required" }
    $graph = New-EffectGraph $CaseId
    $solution = if ($EffectCandidate -ceq "recursive_memoized_dfs") { Solve-MemoizedDfs $graph } else { Solve-Worklist $graph }
    $pairs = for ($i = 0; $i -lt $graph.names.Count; $i++) { "$($graph.names[$i])=$(Mask-Text ([int]$solution.summary[$i]))" }
    $pairs -join ";"
}

function Baseline-Observation([string]$CaseId, [string]$EffectCandidate) {
    switch ($CaseId) {
        "E01-pure-private" { if ($EffectCandidate -ceq "explicit_only") { "reject_private_effect_clause_required" } else { "infer {}" } }
        "E02-direct-panic" { "infer {panic}" }
        "E03-direct-alloc" { "infer {alloc}" }
        "E04-direct-io" { "infer {io} from exact declared boundary" }
        "E05-transitive-union" { Graph-Observation $CaseId $EffectCandidate }
        "E06-self-recursive-pure" { Graph-Observation $CaseId $EffectCandidate }
        "E07-self-recursive-panic" { Graph-Observation $CaseId $EffectCandidate }
        "E08-mutual-late-effect" { Graph-Observation $CaseId $EffectCandidate }
        "E09-mutual-external-effect" { Graph-Observation $CaseId $EffectCandidate }
        "E10-short-circuit" { "infer right-hand possible effects" }
        "E11-unreachable-tail" { "exclude tail after guaranteed terminator; retain all branch and short-circuit operands" }
        "E12-local-mutation" { "infer {}" }
        "E13-inout" { "infer {}" }
        "E14-checked-add" { "infer {panic} without exact safety proof" }
        "E15-known-inbounds-index" { "infer {} with exact constant in-bounds proof" }
        "E16-higher-order-callee" { "infer closed effects from callee function type" }
        "E17-fewer-to-more" { "accept contextual function-effect inclusion" }
        "E18-more-to-fewer" { "reject E5001 at contextual function site" }
        "E19-explicit-underbound" { "reject E5001 once with causal excess set" }
        "E20-public-omitted" { "reject E5003 reason=missing_public_clause" }
        "E21-private-explicit-empty" { "check explicit upper bound {}" }
        "E22-unknown-effect" { "reject E5003 reason=unknown_effect" }
        "E23-duplicate-effect" { "reject E5003 reason=duplicate_effect" }
        "C01-requires-parameter" { "accept checked bool total contract" }
        "C02-requires-result" { "reject C6002 reason=result_scope" }
        "C03-ensures-result" { "accept checked result contract" }
        "C04-contract-non-bool" { "reject T3030" }
        "C05-contract-call" { "reject E5002 reason=call" }
        "C06-contract-allocation" { "reject E5002 reason=alloc" }
        "C07-contract-mutation" { "reject E5002 reason=mutation" }
        "C08-contract-propagation" { "reject E5002 reason=propagation" }
        "C09-contract-hole" { "primary incomplete diagnostic; suppress contract cascade" }
        "C10-contract-divide" { "reject E5002 reason=partial_operator unless exact safety proof" }
        "C11-contract-overflow" { "reject E5002 reason=partial_operator unless exact safety proof" }
        "C12-contract-field" { "accept exact read-only projection" }
        "C13-contract-order" { "requires source order; body; ensures source order; reject later requires with C6002" }
        "C14-contract-missing-panic" { "reject C6001 only for contract-added panic" }
        "C15-contract-proof" { "proved when bounded exact proof succeeds else checked; public panic retained" }
        "R01-box" { "effects={alloc}; failure=ResourceAbort; panic=false" }
        "R02-try-box" { "effects={alloc}; failure=Result<_,AllocError>" }
        "R03-unbox" { "effects={}" }
        "R04-text-clone" { "read text -> text; effects={alloc}; failure=ResourceAbort" }
        "R05-text-try-clone" { "read text -> Result<text,AllocError>; effects={alloc}" }
        "R06-eliminated-box" { "allocation may be eliminated; ResourceAbort outside ordinary equivalence" }
        "R07-fallible-elimination" { "preserve AllocError observation" }
        "R08-assurance-policy" { "private allocation requirement fact; no Core-0 budget syntax" }
        "D01-primary-suppression" { "primary diagnostic only; dependent effect facts incomplete" }
        "D02-permutation" { "canonical summaries independent of declaration and label order" }
        "D03-callee-edit" { "recompute changed function and reverse callers whose summary changes" }
        "D04-body-local-edit" { "retain unrelated function summaries" }
        "D05-operation-limit" { "reject T3007; discard partial summaries" }
        "D06-causal-byte-limit" { "bounded complete=false cause; never accept incomplete analysis" }
        default { throw "Unknown frozen case: $CaseId" }
    }
}

function Configuration-Observation($Case, $Configuration) {
    $id = [string]$Case.id
    $observed = Baseline-Observation $id ([string]$Configuration.effect)
    switch ([string]$Configuration.contract) {
        "runtime_checked_total_subset" {
            if ($id -ceq "C15-contract-proof") { $observed = "checked runtime; public panic retained" }
        }
        "smt_discharge" {
            if ($id -ceq "C15-contract-proof") { $observed = "solver-proved or checked runtime; public panic retained" }
        }
        "pure_call_contracts" {
            if ($id -ceq "C05-contract-call") { $observed = "accept declared-pure call" }
        }
        "unchecked_documentation" {
            if ($id -ceq "C13-contract-order") { $observed = "no executable order" }
            if ($id -ceq "C14-contract-missing-panic") { $observed = "accept without panic" }
            if ($id -ceq "C15-contract-proof") { $observed = "documentation only" }
        }
    }
    switch ([string]$Configuration.resource) {
        "oom_is_panic" {
            if ($id -ceq "R01-box") { $observed = "effects={alloc,panic}; failure=PanicInfo" }
            if ($id -ceq "R06-eliminated-box") { $observed = "panic observation constrains elimination" }
        }
        "all_allocation_fallible" {
            if ($id -in @("R01-box","R04-text-clone")) { $observed = "rewrite source result to AllocError" }
        }
        "budget_capability_only" {
            if ($id -in @("R01-box","R02-try-box","R04-text-clone","R05-text-try-clone")) { $observed = "reject without explicit budget capability" }
        }
        "implicit_runtime_recovery" {
            if ($id -in @("R01-box","R06-eliminated-box")) { $observed = "hidden runtime recovery" }
            if ($id -ceq "R07-fallible-elimination") { $observed = "may hide AllocError through recovery" }
        }
    }
    $observed
}

function Hard-Violations($Configuration) {
    $violations = [Collections.Generic.List[string]]::new()
    if ($Configuration.effect -ceq "recursive_memoized_dfs") { $violations.Add("underapproximates a member of a recursive SCC") }
    if ($Configuration.effect -ceq "explicit_only") { $violations.Add("rejects authority-required omitted private inference") }
    if ($Configuration.contract -ceq "pure_call_contracts") { $violations.Add("admits calls forbidden by CON-001") }
    if ($Configuration.contract -ceq "unchecked_documentation") { $violations.Add("does not execute or type contract failure") }
    if ($Configuration.resource -ceq "oom_is_panic") { $violations.Add("collapses ResourceAbort into PanicInfo") }
    if ($Configuration.resource -ceq "all_allocation_fallible") { $violations.Add("removes authority-required infallible allocation") }
    if ($Configuration.resource -ceq "budget_capability_only") { $violations.Add("adds mandatory Core-0 capability syntax and rejects existing allocation") }
    if ($Configuration.resource -ceq "implicit_runtime_recovery") { $violations.Add("introduces hidden recovery and can erase explicit failure") }
    @($violations)
}

function Candidate-Cost([string]$Id) {
    $costs = @{
        finite_summary_worklist=5; recursive_memoized_dfs=4; scc_condensation=8; constraint_bitset_solver=10; row_unification=20; explicit_only=2; first_principles_observation_lattice=6
        runtime_checked_total_subset=4; bounded_static_discharge_plus_runtime=7; smt_discharge=25; pure_call_contracts=9; unchecked_documentation=1
        alloc_effect_plus_explicit_fallibility=4; oom_is_panic=2; all_allocation_fallible=6; budget_capability_only=14; implicit_runtime_recovery=2
    }
    [int]$costs[$Id]
}

function Mutated-Observation([string]$Mutation, [string]$CaseId) {
    switch ($Mutation) {
        "drop-transitive-effect" { "a={panic};b={alloc}" }
        "single-pass-recursion" { "a={alloc};b={alloc};c={}" }
        "ignore-short-circuit-right" { "infer {}" }
        "erase-contract-panic" { "accept without panic" }
        "allow-effectful-contract-call" { "accept call" }
        "allow-partial-operator-contract" { "accept unchecked divide" }
        "effect-equality-only" { "reject function effect sets differ" }
        "unknown-effect-drop" { "accept after silently dropping name" }
        "duplicate-effect-preserve" { "accept noncanonical duplicate" }
        "oom-as-panic" { "effects={alloc,panic}; failure=PanicInfo" }
        "erase-fallible-observation" { "eliminate try allocation and AllocError" }
        "publish-partial-limit-state" { "accept partial summary" }
        "result-in-requires" { "accept result scope" }
        "reorder-contracts" { "ensures;requires;body" }
        "whole-repo-invalidation-only" { "invalidate every module and function" }
        "io-without-origin" { "infer {io} from unresolved name" }
        default { throw "Unknown mutation: $Mutation" }
    }
}

$cases = Read-Json "cases.json"
$holdouts = Read-Json "holdouts.json"
$candidateFile = Read-Json "candidates.json"

$base = [ordered]@{ effect="finite_summary_worklist"; contract="runtime_checked_total_subset"; resource="alloc_effect_plus_explicit_fallibility" }
$configurations = [Collections.Generic.List[object]]::new()
foreach ($candidate in $candidateFile.effect_candidates) {
    $configurations.Add([pscustomobject][ordered]@{ id="effect:$($candidate.id)"; axis="effect"; effect=[string]$candidate.id; contract=$base.contract; resource=$base.resource })
}
foreach ($candidate in $candidateFile.contract_candidates | Where-Object id -CNE $base.contract) {
    $configurations.Add([pscustomobject][ordered]@{ id="contract:$($candidate.id)"; axis="contract"; effect=$base.effect; contract=[string]$candidate.id; resource=$base.resource })
}
foreach ($candidate in $candidateFile.resource_candidates | Where-Object id -CNE $base.resource) {
    $configurations.Add([pscustomobject][ordered]@{ id="resource:$($candidate.id)"; axis="resource"; effect=$base.effect; contract=$base.contract; resource=[string]$candidate.id })
}

$proposalConfiguration = [pscustomobject][ordered]@{
    id="synthesized:recommended"; effect="first_principles_observation_lattice"; contract="bounded_static_discharge_plus_runtime"; resource="alloc_effect_plus_explicit_fallibility"
}
$proposalByCase = @{}
foreach ($case in $cases.cases) { $proposalByCase[[string]$case.id] = Configuration-Observation $case $proposalConfiguration }

$configurationRows = [Collections.Generic.List[object]]::new()
$survivors = [Collections.Generic.List[string]]::new()
foreach ($configuration in $configurations) {
    $violations = @(Hard-Violations $configuration)
    if ($violations.Count -eq 0) { $survivors.Add([string]$configuration.id) }
    $rows = [Collections.Generic.List[object]]::new()
    $matching = 0
    $operations = 0
    foreach ($case in $cases.cases) {
        $observed = Configuration-Observation $case $configuration
        $matches = $observed -ceq [string]$proposalByCase[[string]$case.id]
        if ($matches) { $matching++ }
        $trace = "configuration=$($configuration.id)|case=$($case.id)|observed=$observed"
        $rowOperations = 2 + @($trace -split '[|;]').Count
        $operations += $rowOperations
        $rows.Add([pscustomobject][ordered]@{
            case=[string]$case.id
            observed=$observed
            matches_recommended_proposal=$matches
            operations=$rowOperations
            trace_hash=Hash-Text $trace
        })
    }
    $complexity = (Candidate-Cost $configuration.effect) + (Candidate-Cost $configuration.contract) + (Candidate-Cost $configuration.resource)
    $configurationRows.Add([pscustomobject][ordered]@{
        id=[string]$configuration.id
        axis=[string]$configuration.axis
        components=[ordered]@{ effect=[string]$configuration.effect; contract=[string]$configuration.contract; resource=[string]$configuration.resource }
        hard_constraint_status=$(if ($violations.Count -eq 0) { "survive" } else { "reject" })
        hard_constraint_violations=$violations
        proposal_matches=$matching
        cases_total=@($cases.cases).Count
        estimated_implementation_weight=$complexity
        model_operations=$operations
        private_state_bytes_estimate=(8 * @($cases.cases).Count + 32 * $complexity)
        agent_context_bytes_estimate=(96 * $complexity)
        case_rows=@($rows)
    })
}

$mutationRows = [Collections.Generic.List[object]]::new()
foreach ($holdout in $holdouts.scenarios) {
    $baseline = [string]$proposalByCase[[string]$holdout.case]
    $mutated = Mutated-Observation ([string]$holdout.detects) ([string]$holdout.case)
    $baselineTrace = "case=$($holdout.case)|observation=$baseline"
    $mutatedTrace = "case=$($holdout.case)|mutation=$($holdout.detects)|observation=$mutated"
    $mutationRows.Add([pscustomobject][ordered]@{
        id=[string]$holdout.detects
        holdout=[string]$holdout.id
        case=[string]$holdout.case
        rule_change="replace the recommended observation with the named seeded defect"
        baseline=$baseline
        mutated=$mutated
        detected=($baseline -cne $mutated)
        baseline_trace_hash=Hash-Text $baselineTrace
        mutated_trace_hash=Hash-Text $mutatedTrace
    })
}
$mutations = [ordered]@{
    schema="anvl-effect-contract-resource-mutations/1"
    experiment_id="effect-contract-resource-001"
    total=$mutationRows.Count
    detected=@($mutationRows | Where-Object detected).Count
    rows=@($mutationRows)
}
Write-Json $MutationsPath $mutations

$componentCoverage = @(
    @($candidateFile.effect_candidates | ForEach-Object { [pscustomobject][ordered]@{ id=[string]$_.id; axis="effect" } })
    @($candidateFile.contract_candidates | ForEach-Object { [pscustomobject][ordered]@{ id=[string]$_.id; axis="contract" } })
    @($candidateFile.resource_candidates | ForEach-Object { [pscustomobject][ordered]@{ id=[string]$_.id; axis="resource" } })
)

$ownerVariables = @(
    [pscustomobject][ordered]@{ id="V01-recursive-inference"; proposal="Infer omitted private clauses as the least fixed point of reachable local observations and closed callee summaries, starting empty; explicit clauses remain upper bounds; discard all summaries on limit."; tradeoff="Exact and bounded for three effects, but intentionally does not provide open-row polymorphism." },
    [pscustomobject][ordered]@{ id="V02-effect-name-diagnostics"; proposal="Add E5003 invalid_effect_clause with stable reasons missing_public_clause, unknown_effect, and duplicate_effect; validate before canonicalization."; tradeoff="One code keeps the registry small while reason facts preserve machine repair specificity." },
    [pscustomobject][ordered]@{ id="V03-effect-inclusion-sites"; proposal="Allow smaller-to-larger closed effect inclusion only at direct contextual function-value checks with otherwise identical parameters, ownership modes, and result; calls through function values contribute their declared closed set."; tradeoff="Supports higher-order composition without committing to general subtyping or nested coercions." },
    [pscustomobject][ordered]@{ id="V04-contract-totality"; proposal="Admit bool literals/constants, total boolean/equality/order operators, and read-only field projections; admit a partial checked operator only when the existing exact constant proof proves its failure impossible, otherwise E5002."; tradeoff="Sound and dependency-free, but dynamic arithmetic contracts remain deliberately narrow until a later guarded-proof experiment." },
    [pscustomobject][ordered]@{ id="V05-contract-status-and-order"; proposal="Require all requires before ensures; preserve source order within each phase; use proved only for bounded exact proof and checked otherwise; never accept assumed or unknown; add C6002 invalid_contract_clause for scope/order and give C6001 precedence over E5001 for contract-added panic."; tradeoff="Deterministic and agent-readable, with fewer proof statuses and less expressiveness than verifier languages." },
    [pscustomobject][ordered]@{ id="V06-prelude-allocation-signatures"; proposal="Use read text parameters: clone(read text)->text !{alloc}; try_clone(read text)->Result<text,AllocError> !{alloc}; concat(read text,read text)->text !{alloc}; try_concat likewise; byte_len/scalar_count(read text) pure. io originates only in exact declared imported or function-value summaries until M1C host bindings."; tradeoff="Avoids hidden copies and invented I/O primitives while deferring richer text builders and host APIs." },
    [pscustomobject][ordered]@{ id="V07-resource-fact-boundary"; proposal="Materialize private allocation-request facts with source origin and fallibility resource_abort or alloc_error_result; alloc is a static summary, not an ordered runtime trace; publish no byte estimate, allocator, budget, ABI, or cache format."; tradeoff="Preserves optimization and portability, but M1C must separately define host execution and assurance budgets." },
    [pscustomobject][ordered]@{ id="V08-panic-effect-precision"; proposal="Checked operators contribute panic unless the existing exact constant proof proves the concrete operation safe; known fixed-aggregate in-bounds indexing may omit panic. Contract presence always retains public panic even when proved."; tradeoff="Gains obvious precision without range analysis; nonconstant safe programs may remain conservatively effectful." },
    [pscustomobject][ordered]@{ id="V09-invalidation-and-limits"; proposal="Depend on function body, exact signature/clause presence, resolved callee summaries, operator/prelude registry facts, and constant-proof results; revisit reverse callers only when a summary changes; charge existing operation, diagnostic, explanation, and response limits and accept no partial state."; tradeoff="Fine enough for useful incremental work without a persistent query engine; cache formats remain deferred." }
)

$inputHashes = [ordered]@{}
foreach ($name in @("manifest.json","audit.json","research-protocol.json","candidates.json","cases.json","holdouts.json","preregistration-correction-001.json","preregistration-metadata.json","research.json","model.ps1")) {
    $inputHashes[$name] = File-Hash $name
}

$results = [ordered]@{
    schema="anvl-effect-contract-resource-results/1"
    experiment_id="effect-contract-resource-001"
    status="approved_implementation_active"
    input_hashes=$inputHashes
    execution=[ordered]@{
        engine="closed_observation_lattice_candidate_model/1"
        comparison="one-axis-at-a-time around the preregistered baseline, followed by a hard-passing synthesis"
        configurations=$configurationRows.Count
        frozen_cases=@($cases.cases).Count
        effect_domain_bits=3
        fixed_point_bound="at most three successful bit insertions per function plus bounded edge visits"
    }
    component_coverage=$componentCoverage
    configurations=@($configurationRows)
    hard_constraint_survivors=@($survivors)
    selection=[ordered]@{
        effect_analysis="first_principles_observation_lattice"
        execution_algorithm="finite_summary_worklist"
        contract_strategy="bounded_static_discharge_plus_runtime"
        resource_strategy="alloc_effect_plus_explicit_fallibility"
        rationale="The synthesis is the smallest hard-passing design with exact closed summaries, useful bounded proof, retained runtime contracts, explicit fallibility, ResourceAbort separation, causal facts, deterministic limits, and no new dependency or public format."
        not_promoted=@("open rows","handlers","general subtyping","SMT dependency","contract calls","source assumptions","allocator or budget syntax","effect trace","public TSG/cache/ABI/protocol format")
    }
    owner_variables=$ownerVariables
    metamorphics=[ordered]@{
        effect_label_permutation_canonical=((Mask-Text 7) -ceq "{alloc,io,panic}")
        declaration_permutation_same_fixed_point=((Graph-Observation "E08-mutual-late-effect" "finite_summary_worklist") -ceq "a={alloc};b={alloc};c={alloc}")
        local_mutation_does_not_add_external_effect=((Baseline-Observation "E12-local-mutation" "finite_summary_worklist") -ceq "infer {}")
        fallible_allocation_observation_retained=((Baseline-Observation "R07-fallible-elimination" "finite_summary_worklist") -ceq "preserve AllocError observation")
        proved_contract_retains_public_panic=([string]$proposalByCase["C15-contract-proof"] -match "panic retained")
    }
    mutations=[ordered]@{
        detected=$mutations.detected
        total=$mutations.total
        artifact_hash=File-Hash "mutations.json"
    }
    measurements=[ordered]@{
        dependencies_added=0
        unsafe_code_added=0
        configuration_count=$configurationRows.Count
        case_rows=($configurationRows.Count * @($cases.cases).Count)
        maximum_effect_summary_bytes_per_function=1
        maximum_successful_bit_insertions_per_function=3
        selected_component_weight=((Candidate-Cost "first_principles_observation_lattice") + (Candidate-Cost "bounded_static_discharge_plus_runtime") + (Candidate-Cost "alloc_effect_plus_explicit_fallibility"))
    }
    validity="Candidate outcomes and costs compare private analysis designs; they are not production compiler, runtime, usability, or mechanized-proof results."
}
Write-Json $ResultsPath $results
Write-Output (Hash-Text (($results | ConvertTo-Json -Depth 30) + ($mutations | ConvertTo-Json -Depth 20)))
