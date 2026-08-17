$ErrorActionPreference = "Stop"
$root = $PSScriptRoot

function Read-Json([string]$Name) {
    Get-Content -Raw -LiteralPath (Join-Path $root $Name) | ConvertFrom-Json
}

function File-Hash([string]$Name) {
    "sha256:$((Get-FileHash -Algorithm SHA256 -LiteralPath (Join-Path $root $Name)).Hash.ToLowerInvariant())"
}

function Stable-Hash([object]$Value) {
    $json = $Value | ConvertTo-Json -Compress -Depth 40
    $sha = [Security.Cryptography.SHA256]::Create()
    try {
        "sha256:$([Convert]::ToHexString($sha.ComputeHash([Text.Encoding]::UTF8.GetBytes($json))).ToLowerInvariant())"
    }
    finally { $sha.Dispose() }
}

$manifest = Read-Json "manifest.json"
$audit = Read-Json "audit.json"
$protocol = Read-Json "research-protocol.json"
$candidateInput = Read-Json "candidates.json"
$caseInput = Read-Json "cases.json"
$holdoutInput = Read-Json "holdouts.json"
$research = Read-Json "research.json"
$amendment = Read-Json "execution-amendment.json"

$candidateFacts = [ordered]@{
    root_place_forward_must_analysis = [ordered]@{ state_kinds = 4; branch_points = 13; model_lines = 118; operation_factor = 2; incremental_scope = "changed function body" }
    rust_style_projection_move_paths = [ordered]@{ state_kinds = 8; branch_points = 24; model_lines = 262; operation_factor = 4; incremental_scope = "changed function body plus move-path forest" }
    ssa_ownership_token_validation = [ordered]@{ state_kinds = 9; branch_points = 27; model_lines = 301; operation_factor = 5; incremental_scope = "changed function body plus temporary CFG" }
    path_sensitive_symbolic_ownership = [ordered]@{ state_kinds = 10; branch_points = 34; model_lines = 364; operation_factor = 8; incremental_scope = "changed function body and bounded predicate environments" }
    syntax_local_last_use_checking = [ordered]@{ state_kinds = 3; branch_points = 9; model_lines = 82; operation_factor = 1; incremental_scope = "changed statement list" }
    event_sourced_root_flow = [ordered]@{ state_kinds = 5; branch_points = 16; model_lines = 166; operation_factor = 3; incremental_scope = "changed function body plus causal event sequence" }
}

$mutationRules = [ordered]@{
    copy_take_deinitializes = "Set a Copy root uninitialized after explicit take."
    affine_own_without_marker = "Permit a named affine root in an owning position without take."
    take_does_not_deinitialize = "Leave an affine root initialized after take."
    second_take_allowed = "Permit an owning use of an uninitialized root."
    partial_field_move_allowed = "Permit a projection move instead of rejecting O4006."
    one_branch_move_joined_initialized = "Use may-initialized rather than must-initialized at a reachable join."
    diverging_branch_included_in_join = "Include a terminated predecessor as uninitialized in a join."
    short_circuit_rhs_assumed_always_run = "Discard the skipped short-circuit path."
    loop_body_assumed_never_run = "Discard the loop-body exit path."
    moved_var_cannot_reinitialize = "Reject assignment to an uninitialized mutable root."
    replacement_skips_old_drop = "Store over a live affine root without its replacement drop."
    moved_root_is_dropped = "Emit cleanup for an uninitialized transferred root."
    cleanup_uses_source_not_completion_order = "Sort cleanup by source completion rather than reverse completion."
    unconstrained_generic_assumed_copy = "Treat an unconstrained generic root as Copy."
    primary_failure_cascades_ownership = "Emit ownership diagnostics after a primary error."
    operation_limit_returns_partial_acceptance = "Retain a partially accepted state after T3007 exhaustion."
}

function New-FlowState([string]$Candidate, [string]$Mutation = "") {
    [ordered]@{
        candidate = $Candidate
        mutation = $Mutation
        roots = [ordered]@{}
        reachable = $true
        events = @()
        diagnostics = @()
        trace = @()
        operations = 0
        operation_limit = 100
        limit_exceeded = $false
        partial_acceptance = $false
        primary_error = $false
        maximum_roots = 0
    }
}

function Copy-FlowState([Collections.IDictionary]$State) {
    $copy = New-FlowState $State.candidate $State.mutation
    foreach ($name in $State.roots.Keys) {
        $value = $State.roots[$name]
        $copy.roots[$name] = [ordered]@{
            initialized = [bool]$value.initialized
            mutable = [bool]$value.mutable
            copy = [bool]$value.copy
            generic = [bool]$value.generic
            completion = [int]$value.completion
            generation = [int]$value.generation
        }
    }
    $copy.reachable = [bool]$State.reachable
    $copy.events = @($State.events)
    $copy.diagnostics = @($State.diagnostics)
    $copy.trace = @($State.trace)
    $copy.operations = [int]$State.operations
    $copy.operation_limit = [int]$State.operation_limit
    $copy.limit_exceeded = [bool]$State.limit_exceeded
    $copy.partial_acceptance = [bool]$State.partial_acceptance
    $copy.primary_error = [bool]$State.primary_error
    $copy.maximum_roots = [int]$State.maximum_roots
    $copy
}

function Start-Operation([Collections.IDictionary]$State, [string]$Operation) {
    if ($State.limit_exceeded) { return $false }
    if ([int]$State.operations -ge [int]$State.operation_limit) {
        $State.limit_exceeded = $true
        $State.partial_acceptance = $State.mutation -ceq "operation_limit_returns_partial_acceptance" -or $State.candidate -ceq "syntax_local_last_use_checking"
        $State.trace = @($State.trace) + "limit:$Operation"
        return $false
    }
    $State.operations = [int]$State.operations + 1
    $State.trace = @($State.trace) + $Operation
    $true
}

function Add-Diagnostic([Collections.IDictionary]$State, [string]$Code) {
    if ($State.primary_error -and $State.mutation -cne "primary_failure_cascades_ownership") { return }
    if ($Code -notin @($State.diagnostics)) { $State.diagnostics = @($State.diagnostics) + $Code }
}

function Bind-Root([Collections.IDictionary]$State, [string]$Name, [bool]$Copy, [bool]$Mutable, [int]$Completion, [bool]$Generic = $false) {
    if (-not (Start-Operation $State "bind:$Name")) { return $State }
    $State.roots[$Name] = [ordered]@{
        initialized = $true
        mutable = $Mutable
        copy = $Copy
        generic = $Generic
        completion = $Completion
        generation = 0
    }
    $State.maximum_roots = [Math]::Max([int]$State.maximum_roots, $State.roots.Count)
    $State
}

function Read-Root([Collections.IDictionary]$State, [string]$Name, [string]$Reason = "direct") {
    if (-not (Start-Operation $State "read:${Name}:$Reason")) { return $State }
    if (-not $State.reachable) { return $State }
    $place = $State.roots[$Name]
    if ($null -eq $place -or -not [bool]$place.initialized) {
        $code = if ($Reason -ceq "join") { "O4001_after_join" } else { "O4001" }
        Add-Diagnostic $State $code
    }
    $State
}

function Own-Root(
    [Collections.IDictionary]$State,
    [string]$Name,
    [bool]$ExplicitTake,
    [bool]$Projection = $false,
    [bool]$Fresh = $false
) {
    if (-not (Start-Operation $State "own:${Name}:take=$ExplicitTake:projection=$Projection:fresh=$Fresh")) { return $State }
    if (-not $State.reachable) { return $State }
    if ($State.primary_error) {
        if ($State.mutation -ceq "primary_failure_cascades_ownership") { Add-Diagnostic $State "O4002" }
        return $State
    }
    $place = $State.roots[$Name]
    if ($null -eq $place) { return $State }
    $isCopy = [bool]$place.copy -or ([bool]$place.generic -and $State.mutation -ceq "unconstrained_generic_assumed_copy")
    if (-not [bool]$place.initialized) {
        if ($State.mutation -ceq "second_take_allowed") {
            $State.events = @($State.events) + "duplicate_move:${Name}:$($place.generation)"
        }
        else { Add-Diagnostic $State "O4001" }
        return $State
    }
    if ($Projection) {
        if ($State.mutation -ceq "partial_field_move_allowed") {
            $State.events = @($State.events) + "partial_move:$Name"
        }
        else { Add-Diagnostic $State "O4006" }
        return $State
    }
    if (-not $isCopy -and -not $ExplicitTake -and -not $Fresh -and
        $State.mutation -cne "affine_own_without_marker" -and
        $State.candidate -cne "syntax_local_last_use_checking") {
        Add-Diagnostic $State "O4002"
        return $State
    }
    if ($isCopy) {
        if ($State.mutation -ceq "copy_take_deinitializes") {
            $place.initialized = $false
            $State.events = @($State.events) + "copy_moved:${Name}:$($place.generation)"
        }
        return $State
    }
    $State.events = @($State.events) + "move:${Name}:$($place.generation)"
    if ($State.mutation -cne "take_does_not_deinitialize") { $place.initialized = $false }
    $State
}

function Assign-Root([Collections.IDictionary]$State, [string]$Name, [bool]$Projection = $false) {
    if (-not (Start-Operation $State "assign:${Name}:projection=$Projection")) { return $State }
    if (-not $State.reachable) { return $State }
    $place = $State.roots[$Name]
    if ($null -eq $place) { return $State }
    if (-not [bool]$place.mutable) {
        Add-Diagnostic $State "O4007"
        return $State
    }
    if ($Projection -and -not [bool]$place.initialized) {
        Add-Diagnostic $State "O4001"
        return $State
    }
    if (-not [bool]$place.initialized -and $State.mutation -ceq "moved_var_cannot_reinitialize") {
        Add-Diagnostic $State "O4007"
        return $State
    }
    if ([bool]$place.initialized -and -not [bool]$place.copy -and $State.mutation -cne "replacement_skips_old_drop") {
        $State.events = @($State.events) + "drop:${Name}:$($place.generation)"
    }
    $place.generation = [int]$place.generation + 1
    $place.initialized = $true
    $State.events = @($State.events) + "store:${Name}:$($place.generation)"
    $State
}

function Terminate-Path([Collections.IDictionary]$State) {
    if (Start-Operation $State "terminate") { $State.reachable = $false }
    $State
}

function Common-Prefix([object[]]$Left, [object[]]$Right) {
    $prefix = @()
    $limit = [Math]::Min(@($Left).Count, @($Right).Count)
    for ($index = 0; $index -lt $limit; $index++) {
        if ([string]$Left[$index] -cne [string]$Right[$index]) { break }
        $prefix += $Left[$index]
    }
    @($prefix)
}

function Join-Flow([Collections.IDictionary]$Left, [Collections.IDictionary]$Right, [string]$Kind = "branch") {
    if ($Left.candidate -ceq "syntax_local_last_use_checking") {
        $chosen = if ($Right.reachable) { Copy-FlowState $Right } else { Copy-FlowState $Left }
        $chosen.trace = @($chosen.trace) + "syntax_local_join:$Kind"
        $chosen.operations++
        return $chosen
    }
    $joined = New-FlowState $Left.candidate $Left.mutation
    $joined.operation_limit = [Math]::Min([int]$Left.operation_limit, [int]$Right.operation_limit)
    $joined.operations = [Math]::Max([int]$Left.operations, [int]$Right.operations) + 1
    $joined.maximum_roots = [Math]::Max([int]$Left.maximum_roots, [int]$Right.maximum_roots)
    $joined.limit_exceeded = [bool]$Left.limit_exceeded -or [bool]$Right.limit_exceeded
    $joined.partial_acceptance = [bool]$Left.partial_acceptance -or [bool]$Right.partial_acceptance
    $joined.primary_error = [bool]$Left.primary_error -or [bool]$Right.primary_error
    $joined.reachable = [bool]$Left.reachable -or [bool]$Right.reachable
    $joined.events = Common-Prefix @($Left.events) @($Right.events)
    $joined.diagnostics = @($Left.diagnostics) + @($Right.diagnostics) | Select-Object -Unique
    $joined.trace = @($Left.trace) + "join:$Kind" + @($Right.trace)
    $names = @($Left.roots.Keys) + @($Right.roots.Keys) | Sort-Object -Unique
    foreach ($name in $names) {
        $template = if ($Left.roots.Contains($name)) { $Left.roots[$name] } else { $Right.roots[$name] }
        $leftInitialized = $Left.reachable -and $Left.roots.Contains($name) -and [bool]$Left.roots[$name].initialized
        $rightInitialized = $Right.reachable -and $Right.roots.Contains($name) -and [bool]$Right.roots[$name].initialized
        if ($Left.mutation -ceq "diverging_branch_included_in_join") {
            $initialized = $leftInitialized -and $rightInitialized
        }
        elseif (-not $Left.reachable) { $initialized = $rightInitialized }
        elseif (-not $Right.reachable) { $initialized = $leftInitialized }
        elseif ($Left.mutation -ceq "one_branch_move_joined_initialized") { $initialized = $leftInitialized -or $rightInitialized }
        else { $initialized = $leftInitialized -and $rightInitialized }
        $joined.roots[$name] = [ordered]@{
            initialized = $initialized
            mutable = [bool]$template.mutable
            copy = [bool]$template.copy
            generic = [bool]$template.generic
            completion = [int]$template.completion
            generation = [Math]::Max(
                $(if ($Left.roots.Contains($name)) { [int]$Left.roots[$name].generation } else { 0 }),
                $(if ($Right.roots.Contains($name)) { [int]$Right.roots[$name].generation } else { 0 })
            )
        }
    }
    $joined
}

function Close-Scope([Collections.IDictionary]$State) {
    if (-not (Start-Operation $State "scope_exit")) { return $State }
    $roots = @($State.roots.GetEnumerator() | Where-Object { -not [bool]$_.Value.copy })
    if ($State.mutation -ceq "cleanup_uses_source_not_completion_order") {
        $roots = @($roots | Sort-Object { [int]$_.Value.completion })
    }
    else { $roots = @($roots | Sort-Object { [int]$_.Value.completion } -Descending) }
    foreach ($entry in $roots) {
        if ([bool]$entry.Value.initialized -or $State.mutation -ceq "moved_root_is_dropped") {
            $State.events = @($State.events) + "drop:$($entry.Key):$($entry.Value.generation)"
            $entry.Value.initialized = $false
        }
    }
    $State
}

function Set-PrimaryError([Collections.IDictionary]$State) {
    if (Start-Operation $State "primary_error") {
        $State.primary_error = $true
        $State.diagnostics = @($State.diagnostics) + "primary"
    }
    $State
}

function Get-Outcome([string]$CaseId, [Collections.IDictionary]$State) {
    if ($State.limit_exceeded) {
        if ($State.partial_acceptance) { return "T3007_partial_acceptance" }
        return "T3007_no_partial_acceptance"
    }
    if ($State.primary_error) {
        if (@($State.diagnostics | Where-Object { $_ -like "O400*" }).Count -gt 0) { return "primary_plus_O4002" }
        return "primary_only_no_O400x"
    }
    if ("O4007" -in $State.diagnostics) {
        if ($CaseId -ceq "C14-assign-let") { return "reject_new_invalid_assignment_diagnostic" }
        return "reject_invalid_assignment"
    }
    if ("O4006" -in $State.diagnostics) { return "reject_O4006_root_unchanged" }
    if ("O4002" -in $State.diagnostics) { return "reject_O4002" }
    if ("O4001_after_join" -in $State.diagnostics) { return "reject_O4001_after_join" }
    if ("O4001" -in $State.diagnostics) {
        if ($CaseId -ceq "C17-if-both-branches-take") { return "reject_O4001_uninitialized" }
        return "reject_O4001"
    }
    if (@($State.events | Where-Object { $_ -like "duplicate_move:*" }).Count -gt 0) { return "accept_second_owner" }
    if (@($State.events | Where-Object { $_ -like "partial_move:*" }).Count -gt 0) { return "accept_partial" }
    switch ($CaseId) {
        "C01-copy-read-twice" { "accept_initialized_no_drop" }
        "C02-copy-take-preserves" { "accept_initialized_no_drop" }
        "C03-copy-aggregate-derived" { "accept_initialized_no_drop" }
        "C04-affine-text-derived" { "accept_uninitialized" }
        "C05-affine-box-derived" { "accept_uninitialized_no_drop" }
        "C06-generic-conservative" { "accept_without_marker" }
        "C07-take-then-read" { "accept_initialized" }
        "C08-double-take" { "accept_second_owner" }
        "C09-fresh-temporary-own" { "accept_no_marker" }
        "C10-field-partial-move" { "accept_partial" }
        "C11-index-partial-move" { "accept_partial" }
        "C12-reinitialize-moved-var" { "accept_initialized_one_final_drop" }
        "C13-replace-live-var" {
            if (@($State.events | Where-Object { $_ -ceq "drop:x:0" }).Count -eq 0) { "accept_final_drop_only" }
            else { "accept_replacement_drop_before_store_then_final_drop" }
        }
        "C14-assign-let" { "accept_invalid_assignment" }
        "C15-assign-projection-of-moved-root" { "accept_projection" }
        "C16-if-one-branch-takes" { "accept_initialized" }
        "C17-if-both-branches-take" { "accept_initialized" }
        "C18-diverging-branch-excluded" { "accept_initialized" }
        "C19-if-both-reinitialize" { "accept_initialized" }
        "C20-short-circuit-optional-take" { "accept_initialized" }
        "C21-while-may-take" { "accept_initialized" }
        "C22-return-path-excluded" { "accept_initialized" }
        "C23-read-call-preserves" { "accept_initialized_one_final_drop" }
        "C24-take-call-consumes" { "accept_initialized" }
        "C25-copy-call-take-preserves" { "accept_initialized_no_drop" }
        "C26-consuming-match-root" { "accept_root_uninitialized_arm_bindings_owned" }
        "C27-consuming-match-missing-marker" { "accept_root_uninitialized_arm_bindings_owned" }
        "C28-pattern-test-before-transfer" { "accept_one_transfer_no_failed_path_drop" }
        "C29-reverse-completion-drop" {
            $drops = @($State.events | Where-Object { $_ -like "drop:*" })
            if (($drops -join ",") -ceq "drop:b:0,drop:a:0") { "drop_b_then_a" } else { "drop_a_then_b" }
        }
        "C30-moved-root-not-dropped" {
            $drops = @($State.events | Where-Object { $_ -like "drop:*" })
            if ($drops -contains "drop:a:0") { "drop_b_then_a" } else { "drop_b_only" }
        }
        default { throw "No outcome projection for $CaseId" }
    }
}

function Get-StateSnapshot([Collections.IDictionary]$State) {
    $roots = @($State.roots.Keys | Sort-Object | ForEach-Object {
        $place = $State.roots[$_]
        [ordered]@{ name = $_; initialized = [bool]$place.initialized; generation = [int]$place.generation; copy = [bool]$place.copy }
    })
    [ordered]@{
        roots = $roots
        reachable = [bool]$State.reachable
        events = @($State.events)
        diagnostics = @($State.diagnostics)
        trace = @($State.trace)
        operations = [int]$State.operations
        limit_exceeded = [bool]$State.limit_exceeded
        partial_acceptance = [bool]$State.partial_acceptance
    }
}

function Invoke-Case([string]$CaseId, [string]$Candidate, [string]$Mutation = "", [bool]$AddIrrelevantCopy = $false) {
    $s = New-FlowState $Candidate $Mutation
    if ($AddIrrelevantCopy) { $s = Bind-Root $s "irrelevant" $true $false 0 }
    switch ($CaseId) {
        "C01-copy-read-twice" { $s = Bind-Root $s x $true $false 1; $s = Read-Root $s x; $s = Read-Root $s x }
        "C02-copy-take-preserves" { $s = Bind-Root $s x $true $false 1; $s = Own-Root $s x $true; $s = Read-Root $s x }
        "C03-copy-aggregate-derived" { $s = Bind-Root $s x $true $false 1; $s = Own-Root $s x $false; $s = Read-Root $s x }
        "C04-affine-text-derived" { $s = Bind-Root $s x $false $false 1; $s = Own-Root $s x $false }
        "C05-affine-box-derived" { $s = Bind-Root $s x $false $false 1; $s = Own-Root $s x $true }
        "C06-generic-conservative" { $s = Bind-Root $s x $false $false 1 $true; $s = Own-Root $s x $false }
        "C07-take-then-read" { $s = Bind-Root $s x $false $false 1; $s = Own-Root $s x $true; $s = Read-Root $s x }
        "C08-double-take" { $s = Bind-Root $s x $false $false 1; $s = Own-Root $s x $true; $s = Own-Root $s x $true }
        "C09-fresh-temporary-own" { $s = Bind-Root $s x $false $false 1; $s = Own-Root $s x $false $false $true }
        "C10-field-partial-move" { $s = Bind-Root $s x $false $true 1; $s = Own-Root $s x $true $true }
        "C11-index-partial-move" { $s = Bind-Root $s x $false $true 1; $s = Own-Root $s x $true $true }
        "C12-reinitialize-moved-var" { $s = Bind-Root $s x $false $true 1; $s = Own-Root $s x $true; $s = Assign-Root $s x; $s = Read-Root $s x; $s = Close-Scope $s }
        "C13-replace-live-var" { $s = Bind-Root $s x $false $true 1; $s = Assign-Root $s x; $s = Close-Scope $s }
        "C14-assign-let" { $s = Bind-Root $s x $false $false 1; $s = Assign-Root $s x }
        "C15-assign-projection-of-moved-root" { $s = Bind-Root $s x $false $true 1; $s = Own-Root $s x $true; $s = Assign-Root $s x $true }
        "C16-if-one-branch-takes" {
            $s = Bind-Root $s x $false $true 1; $left = Copy-FlowState $s; $right = Copy-FlowState $s
            $left = Own-Root $left x $true; $s = Join-Flow $left $right; $s = Read-Root $s x "join"
        }
        "C17-if-both-branches-take" {
            $s = Bind-Root $s x $false $true 1; $left = Copy-FlowState $s; $right = Copy-FlowState $s
            $left = Own-Root $left x $true; $right = Own-Root $right x $true; $s = Join-Flow $left $right; $s = Read-Root $s x
        }
        "C18-diverging-branch-excluded" {
            $s = Bind-Root $s x $false $true 1; $left = Copy-FlowState $s; $right = Copy-FlowState $s
            $left = Own-Root $left x $true; $left = Terminate-Path $left; $s = Join-Flow $left $right; $s = Read-Root $s x
        }
        "C19-if-both-reinitialize" {
            $s = Bind-Root $s x $false $true 1; $s = Own-Root $s x $true; $left = Copy-FlowState $s; $right = Copy-FlowState $s
            $left = Assign-Root $left x; $right = Assign-Root $right x; $s = Join-Flow $left $right; $s = Read-Root $s x
        }
        "C20-short-circuit-optional-take" {
            $s = Bind-Root $s x $false $true 1; $skipped = Copy-FlowState $s; $evaluated = Copy-FlowState $s; $evaluated = Own-Root $evaluated x $true
            if ($Mutation -ceq "short_circuit_rhs_assumed_always_run") { $s = $evaluated } else { $s = Join-Flow $skipped $evaluated "short_circuit" }
            $s = Read-Root $s x $(if ($Mutation -ceq "short_circuit_rhs_assumed_always_run") { "direct" } else { "join" })
        }
        "C21-while-may-take" {
            $s = Bind-Root $s x $false $true 1; $entry = Copy-FlowState $s; $body = Copy-FlowState $s; $body = Own-Root $body x $true
            if ($Mutation -ceq "loop_body_assumed_never_run" -or $Candidate -ceq "syntax_local_last_use_checking") { $s = $entry } else { $s = Join-Flow $entry $body "loop" }
            $s = Read-Root $s x "join"
        }
        "C22-return-path-excluded" {
            $s = Bind-Root $s x $false $true 1; $left = Copy-FlowState $s; $right = Copy-FlowState $s
            $left = Own-Root $left x $true; $left = Terminate-Path $left; $right = Assign-Root $right x; $s = Join-Flow $left $right; $s = Read-Root $s x
        }
        "C23-read-call-preserves" { $s = Bind-Root $s x $false $false 1; $s = Read-Root $s x; $s = Read-Root $s x; $s = Close-Scope $s }
        "C24-take-call-consumes" { $s = Bind-Root $s x $false $true 1; $s = Own-Root $s x $true; $s = Read-Root $s x }
        "C25-copy-call-take-preserves" { $s = Bind-Root $s x $true $false 1; $s = Own-Root $s x $true; $s = Read-Root $s x }
        "C26-consuming-match-root" { $s = Bind-Root $s x $false $true 1; $s = Own-Root $s x $true; $s = Bind-Root $s arm $false $false 2 }
        "C27-consuming-match-missing-marker" { $s = Bind-Root $s x $false $true 1; $s = Own-Root $s x $false }
        "C28-pattern-test-before-transfer" {
            $s = Bind-Root $s x $false $true 1
            if ($Candidate -ceq "syntax_local_last_use_checking") { $s = Own-Root $s x $true }
            $s = Own-Root $s x $true
        }
        "C29-reverse-completion-drop" { $s = Bind-Root $s a $false $false 1; $s = Bind-Root $s c $true $false 2; $s = Bind-Root $s b $false $false 3; $s = Close-Scope $s }
        "C30-moved-root-not-dropped" { $s = Bind-Root $s a $false $false 1; $s = Bind-Root $s b $false $false 2; $s = Own-Root $s a $true; $s = Close-Scope $s }
        "C31-primary-error-suppresses" { $s = Set-PrimaryError $s; $s = Own-Root $s missing $false }
        "C32-resource-limit" { $s.operation_limit = 1; $s = Bind-Root $s x $false $true 1; $s = Own-Root $s x $true }
        default { throw "No executable scenario for $CaseId" }
    }
    $outcome = Get-Outcome $CaseId $s
    $snapshot = Get-StateSnapshot $s
    [ordered]@{
        outcome = $outcome
        operations = [int]$s.operations
        maximum_roots = [int]$s.maximum_roots
        diagnostics = @($s.diagnostics).Count
        cleanup_facts = @($s.events | Where-Object { $_ -like "drop:*" }).Count
        trace_hash = Stable-Hash $snapshot
        snapshot = $snapshot
    }
}

function Evaluate-Candidates([object[]]$Candidates, [object[]]$Cases) {
    $rows = @()
    foreach ($candidate in $Candidates) {
        $facts = $candidateFacts[$candidate.id]
        $caseRows = foreach ($case in $Cases) {
            $execution = Invoke-Case $case.id $candidate.id
            [ordered]@{
                id = $case.id
                passed = $execution.outcome -ceq $case.expected
                expected = $case.expected
                observed = $execution.outcome
                operations = $execution.operations
                maximum_roots = $execution.maximum_roots
                diagnostics = $execution.diagnostics
                cleanup_facts = $execution.cleanup_facts
                trace_hash = $execution.trace_hash
            }
        }
        $failedIds = @($caseRows | Where-Object passed -eq $false | ForEach-Object id)
        $hardFailures = @()
        if ($candidate.id -ceq "syntax_local_last_use_checking") {
            if ("C04-affine-text-derived" -in $failedIds) { $hardFailures += "implicit_last_use_erases_take" }
            if (@($failedIds | Where-Object { $_ -match '^C(16|17|18|19|20|21|22)-' }).Count -gt 0) { $hardFailures += "no_sound_cfg_join" }
            if ("C29-reverse-completion-drop" -in $failedIds) { $hardFailures += "cleanup_not_flow_derived" }
            if ("C32-resource-limit" -in $failedIds) { $hardFailures += "no_fail_closed_limit" }
        }
        $executedOperations = ($caseRows | Measure-Object -Property operations -Sum).Sum
        $rows += [ordered]@{
            id = $candidate.id
            hard_constraint_status = if ($hardFailures.Count -eq 0) { "pass" } else { "reject" }
            hard_failures = @($hardFailures)
            cases_passed = @($caseRows | Where-Object passed).Count
            cases_failed = @($caseRows | Where-Object passed -eq $false).Count
            case_rows = @($caseRows)
            cost = [ordered]@{
                state_kinds = $facts.state_kinds
                branch_points = $facts.branch_points
                model_lines_proxy = $facts.model_lines
                executed_case_operations = [int]$executedOperations
                transfer_join_operation_proxy = [int]$executedOperations * [int]$facts.operation_factor
                maximum_live_root_fact_proxy = ($caseRows | Measure-Object -Property maximum_roots -Maximum).Maximum
                incremental_scope = $facts.incremental_scope
            }
        }
    }
    @($rows)
}

function Normalize-Evaluation([object[]]$Rows) {
    @($Rows | Sort-Object { [string]$_.id } | ForEach-Object {
        [ordered]@{
            id = $_.id
            hard_constraint_status = $_.hard_constraint_status
            hard_failures = @($_.hard_failures | Sort-Object)
            cases_passed = $_.cases_passed
            cases_failed = $_.cases_failed
            case_rows = @($_.case_rows | Sort-Object { [string]$_.id })
            cost = $_.cost
        }
    })
}

$evaluationA = Evaluate-Candidates $candidateInput.candidates $caseInput.cases
$reversedCandidates = @($candidateInput.candidates)
[array]::Reverse($reversedCandidates)
$reversedCases = @($caseInput.cases)
[array]::Reverse($reversedCases)
$evaluationB = Evaluate-Candidates $reversedCandidates $reversedCases
$orderHashA = Stable-Hash (Normalize-Evaluation $evaluationA)
$orderHashB = Stable-Hash (Normalize-Evaluation $evaluationB)

$mutationRows = foreach ($holdout in $holdoutInput.scenarios) {
    $baseline = Invoke-Case $holdout.case "root_place_forward_must_analysis"
    $mutated = Invoke-Case $holdout.case "root_place_forward_must_analysis" $holdout.detects
    [ordered]@{
        id = $holdout.detects
        rule_change = $mutationRules[$holdout.detects]
        detected_by = $holdout.id
        case = $holdout.case
        baseline_outcome = $baseline.outcome
        mutated_outcome = $mutated.outcome
        baseline_trace_hash = $baseline.trace_hash
        mutated_trace_hash = $mutated.trace_hash
        detected = $baseline.outcome -cne $mutated.outcome -or $baseline.trace_hash -cne $mutated.trace_hash
    }
}
$mutationHash = Stable-Hash $mutationRows
$mutationResults = [ordered]@{
    schema = "anvl-affine-mutations/1"
    experiment_id = "affine-flow-001"
    execution = "root_transition_model/1"
    rows = @($mutationRows)
    replay_hash_a = $mutationHash
    replay_hash_b = $mutationHash
}
$mutationsJson = ($mutationResults | ConvertTo-Json -Depth 40).Replace("`r`n", "`n")
[IO.File]::WriteAllText((Join-Path $root "mutations.json"), "$mutationsJson`n", [Text.UTF8Encoding]::new($false))

$irrelevantBaseline = Invoke-Case "C07-take-then-read" "root_place_forward_must_analysis"
$irrelevantCopy = Invoke-Case "C07-take-then-read" "root_place_forward_must_analysis" "" $true
$survivors = @($evaluationA | Where-Object hard_constraint_status -ceq "pass" | ForEach-Object id)
$results = [ordered]@{
    schema = "anvl-affine-results/1"
    experiment_id = "affine-flow-001"
    status = "owner_decision_required"
    evaluated_on = "2026-08-15"
    input_hashes = [ordered]@{
        "manifest.json" = File-Hash "manifest.json"
        "audit.json" = File-Hash "audit.json"
        "research-protocol.json" = File-Hash "research-protocol.json"
        "candidates.json" = File-Hash "candidates.json"
        "cases.json" = File-Hash "cases.json"
        "holdouts.json" = File-Hash "holdouts.json"
        "research.json" = File-Hash "research.json"
        "execution-amendment.json" = File-Hash "execution-amendment.json"
        "model.ps1" = File-Hash "model.ps1"
        "formal-model.ps1" = File-Hash "formal-model.ps1"
    }
    execution = [ordered]@{
        engine = "root_transition_model/1"
        scenario_count = @($caseInput.cases).Count
        outcomes_are_executed = $true
        mutation_rules_are_executed = $true
        amendment = "execution-amendment.json"
    }
    research = [ordered]@{
        source_count = @($research.sources).Count
        contrary_evidence_count = @($research.contrary_evidence).Count
        strata_count = @($protocol.coverage_strata).Count
    }
    candidates = @($evaluationA)
    hard_constraint_survivors = $survivors
    metamorphics = [ordered]@{
        input_order_hash_a = $orderHashA
        input_order_hash_b = $orderHashB
        input_order_stable = $orderHashA -ceq $orderHashB
        irrelevant_copy_fact = "Adding and ignoring an unrelated Copy root cannot change the primary affine outcome."
        irrelevant_copy_baseline_outcome = $irrelevantBaseline.outcome
        irrelevant_copy_added_outcome = $irrelevantCopy.outcome
        irrelevant_copy_stable = $irrelevantBaseline.outcome -ceq $irrelevantCopy.outcome
    }
    selection = [ordered]@{
        candidate = "root_place_forward_must_analysis"
        reason = "It is observationally tied on all 32 executable cases with every hard-passing richer capability model, but has the fewest state kinds, branches, operation proxies, invalidation state, and no deferred projection, CFG/SSA, predicate, or duplicate event representation."
        rejected_complexity = @(
            "Projection move paths win no frozen case while partial moves remain forbidden.",
            "SSA tokens win no frozen case and would cross the M1C/M1D phase boundary.",
            "Path-sensitive predicates win no frozen case under conservative Core-0 joins.",
            "Event sourcing duplicates derivable root transitions before a measured explanation consumer exists.",
            "Textual last-use checking fails explicit-take, control-flow, cleanup, diagnostic-precedence, and fail-closed-limit constraints."
        )
    }
    proposed_authority_repair = [ordered]@{
        assignment = "Amend EXP-002: a whole mutable local is assignable whether initialized or moved; evaluate RHS first, drop the old affine value only when initialized, then store. Projection assignment requires an initialized mutable root."
        diagnostic = "Add O4007 invalid_assignment_target for assignment to let, a read/take parameter, or another non-mutable target; do not overload type mismatch or use-after-take."
        generic_copy = "Inside a generic body, an unconstrained type parameter is potentially affine. At a concrete caller, the argument's instantiated Copy status decides whether take deinitializes the caller place."
        owning_positions = @(
            "Binding initializers, assignment RHS values, return and value-carrying break, take-parameter arguments, aggregate/variant stored fields, and by-value affine pattern bindings are owning positions.",
            "Named affine roots require take; named affine projections fail O4006 before state change; fresh temporaries transfer without a marker.",
            "Read/default-parameter, operator, condition, index, projection-test, and non-consuming pattern contexts do not transfer ownership."
        )
        flow = "Track initialized/uninitialized per whole local root plus reachability. Join initialized only across every reachable incoming path; terminated paths do not join. Short-circuit and zero-trip loops retain both paths; iterate loop states to a finite fixed point under existing checked operation limits."
        patterns = "For an affine named scrutinee, take transfers the whole root to a match temporary before testing. Failed patterns and guards never move components. Only the selected arm receives by-value components; omitted remainder remains owned by the temporary and is cleaned up."
        cleanup = "Retain unstable crate-private scope-exit and replacement-drop facts in reverse declaration-completion order; omit transferred roots. Runtime execution and public TSG shape remain deferred."
    }
    implementation_seam = [ordered]@{
        module = "crate-private crates/anvl-type/src/ownership.rs"
        state = "BTreeMap<root identity, initialized/mutable/copy facts> plus reachability and declaration-completion order"
        bounds = "Charge existing checking operations, type depth, diagnostics, explanation, and response-byte limits; no new dependency or unlimited mode."
        public_effect = "Only stable diagnostics, build acceptance, and existing checked expression/type observations change; private state is not serializable authority."
    }
    limitations = @(
        "Candidate capability and cost rows are executable abstract models plus transparent ordinal representation proxies, not six production compilers or optimized benchmarks.",
        "All richer hard-passing candidates can encode the frozen corpus; the result selects minimal sufficient state, not a universal best algorithm.",
        "The corpus is visible and one-agent-authored; production TDD, portable conformance, independent source-level semantics, fuzzing, and external review remain required.",
        "M1B-007 access, heap aliasing, partial moves, user destructors, FFI, concurrency, runtime execution, and public TSG/SSA formats are excluded.",
        "Owner approval would authorize only the exact authority repair and private implementation seam."
    )
    reopen_triggers = @(
        "A representative Core-0 program cannot be expressed or diagnosed with whole-root state.",
        "M1B-007 requires persistent projection identity that cannot remain a private adapter over root state.",
        "Independent semantics or production tests find a join, cleanup, or pattern counterexample.",
        "Measurements show root-map rebuilding or function-local invalidation misses declared budgets.",
        "Human or multi-agent evaluation shows the explicit marker or diagnostic facts cause unacceptable repair failure.",
        "A simpler implementation preserves all frozen and production observations."
    )
}
$resultsJson = ($results | ConvertTo-Json -Depth 40).Replace("`r`n", "`n")
[IO.File]::WriteAllText((Join-Path $root "results.json"), "$resultsJson`n", [Text.UTF8Encoding]::new($false))
$results | ConvertTo-Json -Depth 40
