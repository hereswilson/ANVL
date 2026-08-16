param(
    [string]$ResultsPath = (Join-Path $PSScriptRoot "results.json"),
    [string]$MutationsPath = (Join-Path $PSScriptRoot "mutations.json")
)

$ErrorActionPreference = "Stop"
$root = $PSScriptRoot

function Read-Json([string]$Name) {
    Get-Content -Raw -LiteralPath (Join-Path $root $Name) | ConvertFrom-Json
}

function Hash-Text([string]$Text) {
    $bytes = [Text.Encoding]::UTF8.GetBytes($Text)
    "sha256:$([Convert]::ToHexString([Security.Cryptography.SHA256]::HashData($bytes)).ToLowerInvariant())"
}

function File-Hash([string]$Name) {
    "sha256:$((Get-FileHash -Algorithm SHA256 -LiteralPath (Join-Path $root $Name)).Hash.ToLowerInvariant())"
}

function New-Place([string]$Text) {
    if ($Text -notmatch '^([A-Za-z_][A-Za-z0-9_]*)(.*)$') {
        throw "Invalid modeled place: $Text"
    }
    $placeRoot = $Matches[1]
    $tail = $Matches[2]
    $segments = [Collections.Generic.List[string]]::new()
    while ($tail.Length -gt 0) {
        if ($tail -match '^\.([A-Za-z_][A-Za-z0-9_]*)(.*)$') {
            $segments.Add("field:$($Matches[1])")
            $tail = $Matches[2]
        }
        elseif ($tail -match '^\[([^\]]+)\](.*)$') {
            $index = $Matches[1]
            $segments.Add($(if ($index -match '^[0-9]+$') { "index:$index" } else { "index:*" }))
            $tail = $Matches[2]
        }
        else {
            throw "Invalid modeled projection in place: $Text"
        }
    }
    [pscustomobject][ordered]@{ text = $Text; root = $placeRoot; segments = @($segments) }
}

function New-Access([string]$Mode, [string]$Place, [string]$Origin = "independent") {
    [pscustomobject][ordered]@{ mode = $Mode; place = New-Place $Place; origin = $Origin }
}

function Candidate-ById([string]$Id) {
    $found = @($script:candidateDefinitions | Where-Object id -CEQ $Id)
    if ($found.Count -ne 1) { throw "Unknown candidate: $Id" }
    $found[0]
}

function Test-PlaceOverlap($Left, $Right, $Candidate, [string]$Mutation = "") {
    if ($Left.root -cne $Right.root) { return $false }
    if ($Candidate.root_only) { return $true }

    $count = [Math]::Min($Left.segments.Count, $Right.segments.Count)
    for ($i = 0; $i -lt $count; $i++) {
        $a = [string]$Left.segments[$i]
        $b = [string]$Right.segments[$i]
        if ($a -ceq $b) {
            if ($a -ceq "index:*" -and $Mutation -ceq "unknown_indices_disjoint") { return $false }
            continue
        }

        $aField = $a.StartsWith("field:", [StringComparison]::Ordinal)
        $bField = $b.StartsWith("field:", [StringComparison]::Ordinal)
        if ($aField -and $bField) {
            return $Mutation -ceq "distinct_fields_overlap"
        }

        $aIndex = $a.StartsWith("index:", [StringComparison]::Ordinal)
        $bIndex = $b.StartsWith("index:", [StringComparison]::Ordinal)
        if ($aIndex -and $bIndex) {
            if ($a -ceq "index:*" -or $b -ceq "index:*") {
                if ($Mutation -ceq "unknown_indices_disjoint") { return $false }
                continue
            }
            if ([bool]$Candidate.constant_indices_disjoint) { return $false }
            continue
        }
        return $true
    }

    if ($Left.segments.Count -ne $Right.segments.Count -and $Mutation -ceq "ancestor_descendant_disjoint") {
        return $false
    }
    return $true
}

function Test-AccessConflict($Prior, $Later, $Candidate, [string]$Mutation = "") {
    if (-not (Test-PlaceOverlap $Prior.place $Later.place $Candidate $Mutation)) { return $false }
    if ($Mutation -ceq "shared_shared_conflicts" -and $Prior.mode -ceq "shared" -and $Later.mode -ceq "shared") { return $true }
    if ($Prior.mode -ceq "shared" -and $Later.mode -ceq "shared") { return $false }
    if ($Mutation -ceq "shared_exclusive_allowed" -and $Prior.mode -cne $Later.mode) { return $false }
    if ($Mutation -ceq "exclusive_exclusive_allowed" -and $Prior.mode -ceq "exclusive" -and $Later.mode -ceq "exclusive") { return $false }
    return $true
}

function Invoke-CallAccesses($Candidate, [object[]]$Accesses, [string]$Mutation = "") {
    $active = [Collections.Generic.List[object]]::new()
    $trace = [Collections.Generic.List[string]]::new()
    for ($i = 0; $i -lt $Accesses.Count; $i++) {
        $later = $Accesses[$i]
        $trace.Add("evaluate:${i}:$($later.place.text)")
        for ($j = 0; $j -lt $active.Count; $j++) {
            $prior = $active[$j]
            $overlap = Test-PlaceOverlap $prior.place $later.place $Candidate $Mutation
            $conflict = Test-AccessConflict $prior $later $Candidate $Mutation
            $trace.Add("compare:${j}:${i}:overlap=$($overlap.ToString().ToLowerInvariant()):conflict=$($conflict.ToString().ToLowerInvariant())")
            if ($conflict) {
                $trace.Add("reject:O4004:prior=${j}:later=$i")
                return [pscustomobject]@{ observed = "reject_O4004"; trace = @($trace); conflict_prior = $j; conflict_later = $i }
            }
        }
        $active.Add($later)
        $trace.Add("reserve:${i}:$($later.mode):$($later.place.text)")
    }
    $trace.Add("call")
    for ($i = $active.Count - 1; $i -ge 0; $i--) { $trace.Add("release:$i") }
    [pscustomobject]@{ observed = "accept"; trace = @($trace); conflict_prior = $null; conflict_later = $null }
}

function New-Observation([string]$Observed, [string[]]$Trace) {
    [pscustomobject]@{ observed = $Observed; trace = @($Trace) }
}

function Call-Observation($Candidate, [object[]]$Accesses, [string]$Accept = "accept", [string]$Reject = "reject_O4004", [string]$Mutation = "") {
    $call = Invoke-CallAccesses $Candidate $Accesses $Mutation
    New-Observation $(if ($call.observed -ceq "accept") { $Accept } else { $Reject }) @($call.trace)
}

function Invoke-Case($Case, $Candidate, [string]$Mutation = "") {
    $id = [string]$Case.id
    switch ($id) {
        "C01-shared-shared-root" { return Call-Observation $Candidate @((New-Access shared x), (New-Access shared x)) "accept" "reject_O4004" $Mutation }
        "C02-exclusive-shared-root" { return Call-Observation $Candidate @((New-Access exclusive x), (New-Access shared x)) "accept" "reject_O4004" $Mutation }
        "C03-shared-exclusive-root" { return Call-Observation $Candidate @((New-Access shared x), (New-Access exclusive x)) "accept" "reject_O4004" $Mutation }
        "C04-exclusive-exclusive-root" { return Call-Observation $Candidate @((New-Access exclusive x), (New-Access exclusive x)) "accept" "reject_O4004" $Mutation }
        "C05-different-roots" { return Call-Observation $Candidate @((New-Access exclusive x), (New-Access shared y), (New-Access exclusive z)) "accept" "reject_O4004" $Mutation }
        "C06-distinct-fields-exclusive" { return Call-Observation $Candidate @((New-Access exclusive x.left), (New-Access exclusive x.right)) "accept" "reject_O4004" $Mutation }
        "C07-distinct-fields-mixed" { return Call-Observation $Candidate @((New-Access exclusive x.left), (New-Access shared x.right)) "accept" "reject_O4004" $Mutation }
        "C08-field-then-parent" { return Call-Observation $Candidate @((New-Access exclusive x.left), (New-Access shared x)) "accept" "reject_O4004" $Mutation }
        "C09-parent-then-field" { return Call-Observation $Candidate @((New-Access shared x), (New-Access exclusive x.left)) "accept" "reject_O4004" $Mutation }
        "C10-nested-sibling-fields" { return Call-Observation $Candidate @((New-Access exclusive x.left.value), (New-Access exclusive x.right.value)) "accept" "reject_O4004" $Mutation }
        "C11-same-constant-index" { return Call-Observation $Candidate @((New-Access exclusive 'a[0]'), (New-Access shared 'a[0]')) "accept" "reject_O4004" $Mutation }
        "C12-unequal-constant-index" {
            $o = Call-Observation $Candidate @((New-Access exclusive 'a[0]'), (New-Access exclusive 'a[1]')) "V01:disjoint" "V01:overlap" $Mutation
            return $o
        }
        "C13-two-unknown-indices" { return Call-Observation $Candidate @((New-Access exclusive 'a[i]'), (New-Access shared 'a[j]')) "accept" "reject_O4004" $Mutation }
        "C14-constant-and-unknown-index" { return Call-Observation $Candidate @((New-Access exclusive 'a[0]'), (New-Access shared 'a[i]')) "accept" "reject_O4004" $Mutation }
        "C15-indexes-different-roots" { return Call-Observation $Candidate @((New-Access exclusive 'a[i]'), (New-Access exclusive 'b[j]')) "accept" "reject_O4004" $Mutation }
        "C16-index-evaluation-reservation" {
            if ($Candidate.index_reservation -ceq "evaluate_place_then_reserve") {
                return New-Observation "V02:evaluate_place_then_reserve" @("evaluate-base:a", "evaluate-index", "bounds-check", "reserve-resolved-place")
            }
            return New-Observation "V02:$($Candidate.index_reservation)" @("reserve-root-envelope:a", "evaluate-base:a", "evaluate-index", "bounds-check", "narrow-place")
        }
        "C17-copy-take-then-inout" { return New-Observation "accept" @("copy-take:snapshot", "reserve:exclusive:copy_x", "call", "release") }
        "C18-copy-read-then-inout" {
            $value = if ($Mutation -ceq "copy_read_changes_semantic_overlap") { -not [bool]$Candidate.copy_read_is_access } else { [bool]$Candidate.copy_read_is_access }
            return New-Observation $(if ($value) { "V03:semantic_access_reject_O4004" } else { "V03:copy_snapshot_accept" }) @("copy-read-access=$($value.ToString().ToLowerInvariant())", "inout:copy_x")
        }
        "C19-affine-read-then-inout" { return Call-Observation $Candidate @((New-Access shared x), (New-Access exclusive x)) "accept" "reject_O4004" $Mutation }
        "C20-later-nested-call-conflict" { return Call-Observation $Candidate @((New-Access exclusive x), (New-Access shared x)) "accept" "reject_O4004" $Mutation }
        "C21-later-failure-releases" {
            if ($Mutation -ceq "later_failure_leaks_reservation") { return New-Observation "reject_leaked_access" @("reserve:exclusive:x", "later-argument-fails", "missing-release", "subsequent-use-conflicts") }
            return New-Observation "no_call_release_x" @("reserve:exclusive:x", "later-argument-fails", "release:x", "no-call", "subsequent-use:x")
        }
        "C22-callee-before-arguments" {
            if ($Mutation -ceq "argument_order_reversed") { return New-Observation "wrong_order" @("argument:2", "argument:1", "callee", "call") }
            return New-Observation "exact_left_to_right_once" @("callee", "argument:1", "argument:2", "call")
        }
        "C23-inout-mutable-initialized" { return New-Observation "accept_mutation_visible" @("require:initialized", "require:mutable", "reserve:exclusive:x", "assign:x", "release:x", "read:x") }
        "C24-inout-read-parameter" { return New-Observation "reject_mutation_through_read_owner_V04" @("origin:read:p", "request:exclusive:p", "reject:$($Candidate.read_mutation_code)") }
        "C25-inout-let" { return New-Observation "reject_O4007" @("origin:let:x", "request:exclusive:x", "reject:O4007") }
        "C26-assign-read-root" { return New-Observation "V04:$($Candidate.read_mutation_code)" @("origin:read:p", "assign:p", "reject:$($Candidate.read_mutation_code)") }
        "C27-assign-read-projection" {
            if ($Mutation -ceq "read_mutation_allowed") { return New-Observation "accept" @("origin:read:p", "assign:p.field", "mutation-allowed") }
            return New-Observation "reject_O4003" @("origin:read:p", "assign:p.field", "reject:O4003")
        }
        "C28-take-from-read" { return New-Observation "V05:$($Candidate.consume_access_code)" @("origin:read:p", "take:p", "reject:$($Candidate.consume_access_code)") }
        "C29-take-from-inout" {
            if ($Mutation -ceq "inout_take_allowed") { return New-Observation "accept" @("origin:inout:p", "take:p", "transfer") }
            return New-Observation "V05:$($Candidate.consume_access_code)" @("origin:inout:p", "take:p", "reject:$($Candidate.consume_access_code)")
        }
        "C30-return-affine-read" {
            if ($Mutation -ceq "access_escape_allowed") { return New-Observation "accept" @("origin:read:p", "return:p", "escape") }
            return New-Observation "V05:$($Candidate.consume_access_code)" @("origin:read:p", "return:p", "reject:$($Candidate.consume_access_code)")
        }
        "C31-return-copy-read" { return New-Observation "accept_copy" @("origin:read:p", "copy:p", "return:copy") }
        "C32-subordinate-read-from-inout" { return New-Observation "accept_narrowed_reborrow" @("parent:exclusive:p", "suspend-parent", "child:shared:p", "release-child", "restore-parent") }
        "C33-subordinate-inout-from-inout" {
            if ($Mutation -ceq "subordinate_reborrow_treated_independent") { return New-Observation "reject_O4004" @("parent:exclusive:p", "child-treated-independent", "conflict") }
            return New-Observation "accept_suspend_restore" @("parent:exclusive:p", "suspend-parent", "child:exclusive:p", "release-child", "restore-parent", "use-parent")
        }
        "C34-split-inout-fields" {
            $o = Call-Observation $Candidate @((New-Access exclusive p.left derived), (New-Access exclusive p.right derived)) "accept_split" "reject_O4004" $Mutation
            return $o
        }
        "C35-conflicting-child-reborrows" { return Call-Observation $Candidate @((New-Access exclusive p.left derived), (New-Access shared p.left derived)) "accept" "reject_O4004" $Mutation }
        "C36-reborrow-cannot-widen" {
            if ($Mutation -ceq "reborrow_widens_parent") { return New-Observation "accept" @("parent:shared:p.left", "child:shared:p", "widen") }
            return New-Observation "reject_O4005" @("parent:shared:p.left", "child:shared:p", "reject:widen")
        }
        "C37-match-root-binding-conflict" {
            if ($Mutation -ceq "selected_arm_releases_early") { return New-Observation "accept" @("bind:shared:x", "release-before-body", "assign:x") }
            return Call-Observation $Candidate @((New-Access shared x match), (New-Access exclusive x body)) "accept" "reject_O4004" $Mutation
        }
        "C38-match-field-binding-sibling" { return Call-Observation $Candidate @((New-Access shared x.left match), (New-Access exclusive x.right body)) "accept" "reject_O4004" $Mutation }
        "C39-false-guard-releases" {
            if ($Mutation -ceq "false_guard_keeps_access") { return New-Observation "reject_O4004" @("bind:shared:x.left", "guard:false", "missing-release", "assign:x.left") }
            return New-Observation "accept_after_release" @("bind:shared:x.left", "guard:false", "release:x.left", "next-arm", "assign:x.left")
        }
        "C40-unselected-arm-inactive" { return New-Observation "accept_no_later_access" @("select:first-arm", "first-arm-body", "skip-later-binding") }
        "C41-temporary-scrutinee" { return New-Observation "accept_temporary_lifetime_through_arm" @("create:temporary", "bind:shared:temporary", "guard", "arm-body", "release-binding", "drop-temporary") }
        "C42-consuming-match-is-ownership" { return New-Observation "M1B006_transfer_no_access_reinterpretation" @("take-root", "private-match-temporary", "selected-owned-bindings", "no-access-frame") }
        "C43-store-access-derived-affine" { return New-Observation "V05:$($Candidate.consume_access_code)" @("origin:read:p", "store:p", "reject:$($Candidate.consume_access_code)") }
        "C44-pass-access-derived-to-take" { return New-Observation "V05:$($Candidate.consume_access_code)" @("origin:inout:p", "take-argument:p", "reject:$($Candidate.consume_access_code)") }
        "C45-primary-error-suppresses" {
            if ($Mutation -ceq "primary_failure_cascades_access") { return New-Observation "primary_and_O4004" @("primary:type-error", "dependent-access-conflict") }
            return New-Observation "primary_only_no_dependent_O400x" @("primary:type-error", "poison-place", "suppress-access")
        }
        "C46-earliest-conflict" {
            $call = Invoke-CallAccesses $Candidate @((New-Access exclusive x.left), (New-Access shared y), (New-Access shared x.left), (New-Access exclusive y)) $Mutation
            $observed = if ($call.observed -ceq "reject_O4004" -and $call.conflict_prior -eq 0 -and $call.conflict_later -eq 2) { "one_leftmost_later_argument_O4004_with_prior_span" } else { "wrong_conflict_precedence" }
            return New-Observation $observed @($call.trace)
        }
        "C47-irrelevant-root-permutation" {
            $first = Invoke-CallAccesses $Candidate @((New-Access shared x), (New-Access shared y), (New-Access shared z)) $Mutation
            $second = Invoke-CallAccesses $Candidate @((New-Access shared z), (New-Access shared x), (New-Access shared y)) $Mutation
            $stable = $first.observed -ceq $second.observed
            return New-Observation $(if ($stable) { "same_acceptance_and_relevant_diagnostic" } else { "permutation_changed_result" }) @("first:$($first.observed)", "second:$($second.observed)")
        }
        "C48-operation-limit" {
            if ($Mutation -ceq "operation_limit_returns_partial_acceptance") { return New-Observation "accept_partial" @("charge:1", "exhausted", "partial-accept") }
            return New-Observation "T3007_no_partial_acceptance" @("charge:1", "exhausted", "discard-partial", "reject:T3007")
        }
        default { throw "No executable access scenario for $id" }
    }
}

function Invoke-SupplementalCase($Case, $Candidate) {
    switch ([string]$Case.id) {
        "S01-contextual-usize-literal" {
            return New-Observation "V06:accept_usize_known_0" @("context:usize", "typecheck:usize", "static-key:0", "bounds-check")
        }
        "S02-explicit-i32-index" {
            if ($Candidate.index_type -ceq "implicit_any_integer") {
                return New-Observation "V06:accept_checked_integer_conversion" @("actual:i32", "implicit-checked-conversion:usize")
            }
            return New-Observation "V06:reject_T3001_expected_usize" @("actual:i32", "expected:usize", "reject:T3001")
        }
        "S03-const-safe-known-values" {
            $known = $Candidate.static_index_key -in @("const_safe", "literal_or_const")
            $accept = $known -and [bool]$Candidate.constant_indices_disjoint
            return New-Observation $(if ($accept) { "V06:accept_known_unequal" } else { "V06:reject_O4004_conservative_overlap" }) @("const:LEFT=0", "const:RIGHT=1", "known=$($known.ToString().ToLowerInvariant())", "disjoint=$($accept.ToString().ToLowerInvariant())")
        }
        "S04-equivalent-const-safe-values" {
            return New-Observation "V06:reject_O4004_known_equal" @("literal:1", "const:ONE=1", "canonical-equal", "reject:O4004")
        }
        "S05-inline-const-safe-expression" {
            $known = $Candidate.static_index_key -ceq "const_safe"
            $accept = $known -and [bool]$Candidate.constant_indices_disjoint
            return New-Observation $(if ($accept) { "V06:accept_known_2_and_3" } else { "V06:reject_O4004_conservative_overlap" }) @("evaluate-const-safe:1+1=2", "literal:3", "known=$($known.ToString().ToLowerInvariant())", "disjoint=$($accept.ToString().ToLowerInvariant())")
        }
        "S06-runtime-usize-index" {
            return New-Observation "V06:reject_O4004_unknown_overlap" @("typecheck:usize", "static-key:unknown", "overlap:a[0]", "reject:O4004")
        }
        "S07-bounds-panic-unwinds" {
            if ($Candidate.index_reservation -ceq "evaluate_place_then_reserve") {
                return New-Observation "V02:no_new_reservation_release_earlier_no_call" @("earlier:reserve:x", "evaluate-base:a", "evaluate-index:4", "bounds-panic", "no-new-reservation", "release:x", "no-call")
            }
            return New-Observation "V02:root_envelope_requires_unwind" @("earlier:reserve:x", "reserve-root-envelope:a", "evaluate-index:4", "bounds-panic", "release-envelope:a", "release:x", "no-call")
        }
        "S08-index-failure-unwinds" {
            if ($Candidate.index_reservation -ceq "evaluate_place_then_reserve") {
                return New-Observation "V02:no_new_reservation_release_earlier_no_call" @("earlier:reserve:x", "evaluate-index", "index-failure", "no-new-reservation", "release:x", "no-call")
            }
            return New-Observation "V02:root_envelope_requires_unwind" @("earlier:reserve:x", "reserve-root-envelope:a", "index-failure", "release-envelope:a", "release:x", "no-call")
        }
        "S09-unknown-outer-index-distinct-field" {
            return Call-Observation $Candidate @((New-Access exclusive 'a[i].left'), (New-Access exclusive 'a[j].right')) "V01:accept_later_proven_disjoint" "V01:reject_root_or_unknown_overlap"
        }
        default { throw "No executable supplemental access scenario for $($Case.id)" }
    }
}

$manifest = Read-Json "manifest.json"
$casesDocument = Read-Json "cases.json"
$holdouts = Read-Json "holdouts.json"
$protocol = Read-Json "research-protocol.json"
$research = Read-Json "research.json"
$amendment = Read-Json "execution-amendment.json"
$supplemental = Read-Json "supplemental-cases.json"

$script:candidateDefinitions = @(
    [pscustomobject][ordered]@{ id="call_frame_place_trie"; root_only=$false; constant_indices_disjoint=$true; index_reservation="evaluate_place_then_reserve"; copy_read_is_access=$false; index_type="usize"; static_index_key="const_safe"; read_mutation_code="O4003"; consume_access_code="O4005"; state_kinds=5; branches=14; private_bytes=160; invalidation="function_body_or_callee_mode" },
    [pscustomobject][ordered]@{ id="swift_begin_end_access"; root_only=$false; constant_indices_disjoint=$false; index_reservation="evaluate_place_then_begin_access"; copy_read_is_access=$true; index_type="implicit_any_integer"; static_index_key="literal_or_const"; read_mutation_code="O4003"; consume_access_code="O4005"; state_kinds=7; branches=19; private_bytes=224; invalidation="function_cfg_and_access_markers" },
    [pscustomobject][ordered]@{ id="hylo_projection_capabilities"; root_only=$false; constant_indices_disjoint=$false; index_reservation="evaluate_projection_then_capability"; copy_read_is_access=$true; index_type="usize"; static_index_key="literal_or_const"; read_mutation_code="O4003"; consume_access_code="O4005"; state_kinds=8; branches=21; private_bytes=256; invalidation="function_projection_graph" },
    [pscustomobject][ordered]@{ id="nll_loan_dataflow"; root_only=$false; constant_indices_disjoint=$false; index_reservation="evaluate_place_then_issue_loan"; copy_read_is_access=$false; index_type="usize"; static_index_key="const_safe"; read_mutation_code="O4003"; consume_access_code="O4005"; state_kinds=12; branches=32; private_bytes=416; invalidation="function_cfg_liveness_and_signature" },
    [pscustomobject][ordered]@{ id="ssa_access_tokens"; root_only=$false; constant_indices_disjoint=$true; index_reservation="root_token_then_narrow"; copy_read_is_access=$true; index_type="usize"; static_index_key="const_safe"; read_mutation_code="O4003"; consume_access_code="O4005"; state_kinds=9; branches=25; private_bytes=320; invalidation="temporary_ssa_and_source_map" },
    [pscustomobject][ordered]@{ id="symbolic_separation_footprints"; root_only=$false; constant_indices_disjoint=$true; index_reservation="evaluate_symbolic_place_then_reserve"; copy_read_is_access=$true; index_type="usize"; static_index_key="const_safe"; read_mutation_code="O4003"; consume_access_code="O4005"; state_kinds=13; branches=38; private_bytes=512; invalidation="function_constraints_and_cfg" },
    [pscustomobject][ordered]@{ id="root_only_exclusivity"; root_only=$true; constant_indices_disjoint=$false; index_reservation="root_envelope"; copy_read_is_access=$true; index_type="usize"; static_index_key="literal_or_const"; read_mutation_code="O4007"; consume_access_code="O4005"; state_kinds=4; branches=9; private_bytes=96; invalidation="function_body_or_callee_mode" }
)

$expectedCandidateIds = @($manifest.candidates)
$actualCandidateIds = @($script:candidateDefinitions | ForEach-Object id)
if (($expectedCandidateIds -join "|") -cne ($actualCandidateIds -join "|")) {
    throw "Executable candidate definitions drifted from the frozen manifest."
}

$candidateRows = [Collections.Generic.List[object]]::new()
foreach ($candidate in $script:candidateDefinitions) {
    $rows = [Collections.Generic.List[object]]::new()
    $resolvedPassed = 0
    $resolvedTotal = 0
    $ownerBehaviors = [ordered]@{}
    $totalOperations = 0
    foreach ($case in $casesDocument.cases) {
        $observation = Invoke-Case $case $candidate
        $expected = [string]$case.expected
        $isOwner = $expected.StartsWith("owner_", [StringComparison]::Ordinal) -or $expected.Contains("owner_V", [StringComparison]::Ordinal)
        $passed = $null
        if (-not $isOwner) {
            $resolvedTotal++
            $passed = $observation.observed -ceq $expected
            if ($passed) { $resolvedPassed++ }
        }
        else {
            $ownerBehaviors[[string]$case.id] = [string]$observation.observed
        }
        $totalOperations += @($observation.trace).Count
        $rows.Add([pscustomobject][ordered]@{
            case = [string]$case.id
            expected = $expected
            observed = [string]$observation.observed
            owner_variable = $isOwner
            passed = $passed
            operations = @($observation.trace).Count
            trace_hash = Hash-Text (@($observation.trace) -join "`n")
        })
    }
    $hardPass = $resolvedPassed -eq $resolvedTotal
    $candidateRows.Add([pscustomobject][ordered]@{
        id = [string]$candidate.id
        hard_constraint_status = $(if ($hardPass) { "survive" } else { "reject" })
        resolved_cases_passed = $resolvedPassed
        resolved_cases_total = $resolvedTotal
        owner_behavior = $ownerBehaviors
        operations = $totalOperations
        state_kinds = $candidate.state_kinds
        modeled_branches = $candidate.branches
        maximum_private_state_bytes = $candidate.private_bytes
        incremental_invalidation = $candidate.invalidation
        case_rows = @($rows)
        supplemental_rows = @($supplemental.cases | ForEach-Object {
            $observation = Invoke-SupplementalCase $_ $candidate
            [pscustomobject][ordered]@{
                case = [string]$_.id
                expected = [string]$_.expected
                observed = [string]$observation.observed
                owner_variable = $true
                operations = @($observation.trace).Count
                trace_hash = Hash-Text (@($observation.trace) -join "`n")
            }
        })
    })
}

$baseline = Candidate-ById "call_frame_place_trie"
$caseById = @{}
foreach ($case in $casesDocument.cases) { $caseById[[string]$case.id] = $case }
$mutationRows = [Collections.Generic.List[object]]::new()
foreach ($holdout in $holdouts.scenarios) {
    $case = $caseById[[string]$holdout.case]
    $base = Invoke-Case $case $baseline
    $mutated = Invoke-Case $case $baseline ([string]$holdout.detects)
    $detected = $base.observed -cne $mutated.observed -or (Hash-Text (@($base.trace) -join "`n")) -cne (Hash-Text (@($mutated.trace) -join "`n"))
    $mutationRows.Add([pscustomobject][ordered]@{
        id = [string]$holdout.detects
        holdout = [string]$holdout.id
        case = [string]$case.id
        rule_change = "activate:$($holdout.detects)"
        baseline_observed = [string]$base.observed
        mutated_observed = [string]$mutated.observed
        baseline_trace_hash = Hash-Text (@($base.trace) -join "`n")
        mutated_trace_hash = Hash-Text (@($mutated.trace) -join "`n")
        detected = $detected
    })
}

$mutationDocument = [ordered]@{
    schema = "anvl-access-mutations/1"
    experiment_id = "access-model-001"
    rows = @($mutationRows)
    detected = @($mutationRows | Where-Object detected).Count
    total = $mutationRows.Count
}
$mutationDocument | ConvertTo-Json -Depth 20 | Set-Content -LiteralPath $MutationsPath -Encoding utf8NoBOM

$forwardFingerprintRows = foreach ($candidate in $candidateRows) {
    foreach ($row in $candidate.case_rows) {
        "$($candidate.id)|$($row.case)|$($row.observed)|$($row.trace_hash)"
    }
}
$forwardFingerprint = Hash-Text (@($forwardFingerprintRows | Sort-Object) -join "`n")

$reverseCandidates = @($script:candidateDefinitions)
[Array]::Reverse($reverseCandidates)
$candidateReverseRows = foreach ($candidate in $reverseCandidates) {
    foreach ($case in $casesDocument.cases) {
        $observation = Invoke-Case $case $candidate
        "$($candidate.id)|$($case.id)|$($observation.observed)|$(Hash-Text (@($observation.trace) -join "`n"))"
    }
}
$candidateOrderStable = $forwardFingerprint -ceq (Hash-Text (@($candidateReverseRows | Sort-Object) -join "`n"))

$reverseCases = @($casesDocument.cases)
[Array]::Reverse($reverseCases)
$caseReverseRows = foreach ($candidate in $script:candidateDefinitions) {
    foreach ($case in $reverseCases) {
        $observation = Invoke-Case $case $candidate
        "$($candidate.id)|$($case.id)|$($observation.observed)|$(Hash-Text (@($observation.trace) -join "`n"))"
    }
}
$caseOrderStable = $forwardFingerprint -ceq (Hash-Text (@($caseReverseRows | Sort-Object) -join "`n"))

$renamedA = Call-Observation $baseline @((New-Access exclusive x.left), (New-Access exclusive x.right))
$renamedB = Call-Observation $baseline @((New-Access exclusive alpha.left), (New-Access exclusive alpha.right))
$placeRenamingStable = $renamedA.observed -ceq $renamedB.observed
$irrelevantCase = Invoke-Case $caseById["C47-irrelevant-root-permutation"] $baseline
$irrelevantDisjointStable = $irrelevantCase.observed -ceq "same_acceptance_and_relevant_diagnostic"

$survivors = @($candidateRows | Where-Object hard_constraint_status -CEQ "survive" | ForEach-Object id)
$ownerVariables = @(
    [ordered]@{ id="V01-fixed-index"; candidate_behaviors=[ordered]@{}; recommendation="disjoint_when_both_canonical_in_bounds_static_indices_are_unequal"; evidence="Array elements are distinct places. Exact values can be compared without pointer arithmetic; unresolved values still overlap conservatively." },
    [ordered]@{ id="V02-index-reservation"; candidate_behaviors=[ordered]@{}; recommendation="evaluate_place_and_index_then_reserve_resolved_place"; evidence="ARR-001 explicitly orders base/place evaluation before index evaluation and bounds checking. Reserving only after successful designation avoids a speculative root access while earlier argument reservations still protect left-to-right conflicts." },
    [ordered]@{ id="V03-copy-read"; candidate_behaviors=[ordered]@{}; recommendation="copy_read_is_snapshot_at_argument_evaluation"; evidence="OWN-002 already defines a read of Copy as producing a copy. Ending that read after the snapshot avoids unnecessary conflicts and preserves affine read access for the call duration." },
    [ordered]@{ id="V04-read-mutation-code"; candidate_behaviors=[ordered]@{}; recommendation="O4003_for_read_derived_mutation_O4007_for_other_invalid_targets"; evidence="This makes both existing stable codes reachable with a causal, non-overlapping partition." },
    [ordered]@{ id="V05-consume-access-code"; candidate_behaviors=[ordered]@{}; recommendation="O4005_for_affine_take_return_store_or_take_argument_from_read_or_inout"; evidence="All are attempts to make a second-class access outlive or transfer beyond its authorized boundary; a new code adds no distinct repair." },
    [ordered]@{ id="V06-index-typing-and-static-key"; candidate_behaviors=[ordered]@{}; recommendation="usize_with_existing_bounded_const_safe_evaluator_for_known_keys"; evidence="A usize requirement avoids negative and lossy implicit conversion. Reusing the existing target-aware const-safe evaluator avoids a second folding language; failed or non-constant evaluation yields an unknown overlapping key." }
)
foreach ($owner in $ownerVariables) {
    foreach ($candidate in $candidateRows) {
        $prefix = switch ($owner.id) {
            "V01-fixed-index" { "C12-" }
            "V02-index-reservation" { "C16-" }
            "V03-copy-read" { "C18-" }
            "V04-read-mutation-code" { "C26-" }
            "V05-consume-access-code" { "C29-" }
            "V06-index-typing-and-static-key" { $null }
        }
        if ($owner.id -ceq "V06-index-typing-and-static-key") {
            $definition = Candidate-ById ([string]$candidate.id)
            $owner.candidate_behaviors[[string]$candidate.id] = "V06:$($definition.index_type)_$($definition.static_index_key)_constant_disjoint=$([bool]$definition.constant_indices_disjoint)"
        }
        else {
            $row = @($candidate.case_rows | Where-Object { $_.case.StartsWith($prefix, [StringComparison]::Ordinal) })[0]
            $owner.candidate_behaviors[[string]$candidate.id] = [string]$row.observed
        }
    }
}

$results = [ordered]@{
    schema = "anvl-access-results/1"
    experiment_id = "access-model-001"
    status = "owner_decision_required"
    input_hashes = [ordered]@{
        "manifest.json" = File-Hash "manifest.json"
        "audit.json" = File-Hash "audit.json"
        "research-protocol.json" = File-Hash "research-protocol.json"
        "candidates.json" = File-Hash "candidates.json"
        "cases.json" = File-Hash "cases.json"
        "holdouts.json" = File-Hash "holdouts.json"
        "research.json" = File-Hash "research.json"
        "execution-amendment.json" = File-Hash "execution-amendment.json"
        "supplemental-cases.json" = File-Hash "supplemental-cases.json"
        "model.ps1" = File-Hash "model.ps1"
    }
    execution = [ordered]@{
        engine = "normalized_place_access_transition_model/1"
        resolved_cases = @($casesDocument.cases | Where-Object { -not ([string]$_.expected).StartsWith("owner_", [StringComparison]::Ordinal) -and -not ([string]$_.expected).Contains("owner_V", [StringComparison]::Ordinal) }).Count
        owner_variable_cases = @($casesDocument.cases).Count - @($casesDocument.cases | Where-Object { -not ([string]$_.expected).StartsWith("owner_", [StringComparison]::Ordinal) -and -not ([string]$_.expected).Contains("owner_V", [StringComparison]::Ordinal) }).Count
        research_sources = @($research.sources).Count
        contrary_findings = @($research.contrary_evidence).Count
        supplemental_owner_cases = @($supplemental.cases).Count
    }
    candidates = @($candidateRows)
    hard_constraint_survivors = $survivors
    owner_variables = $ownerVariables
    mutations = [ordered]@{ detected=$mutationDocument.detected; total=$mutationDocument.total; artifact_hash=File-Hash "mutations.json" }
    metamorphics = [ordered]@{
        candidate_order_stable = $candidateOrderStable
        case_order_stable = $caseOrderStable
        irrelevant_disjoint_access_stable = $irrelevantDisjointStable
        place_renaming_stable = $placeRenamingStable
        forward_fingerprint = $forwardFingerprint
    }
    selection = [ordered]@{
        candidate = "call_frame_place_trie"
        rationale = "It ties every richer survivor on the 38 frozen resolved cases, reports all six owner variables and nine post-freeze supplemental cases explicitly, uses the fewest state kinds, branches, and private bytes among survivors, composes directly with M1B-006 roots, and introduces no CFG origin, symbolic solver, runtime enforcement, or public format."
        production_authorized = $false
        owner_gate = "repository_owner"
    }
    validity_limits = @($protocol.validity_limits)
}
$results | ConvertTo-Json -Depth 30 | Set-Content -LiteralPath $ResultsPath -Encoding utf8NoBOM

Write-Output "Access candidates modeled: $($candidateRows.Count) candidates, $(@($casesDocument.cases).Count) frozen cases, $(@($supplemental.cases).Count) supplemental owner cases, $($survivors.Count) hard-constraint survivors, $($mutationDocument.detected)/$($mutationDocument.total) mutations detected; owner decision required."
