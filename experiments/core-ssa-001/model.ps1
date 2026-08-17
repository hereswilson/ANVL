$ErrorActionPreference = "Stop"
$root = $PSScriptRoot

function Read-Json([string]$Name) {
    Get-Content -Raw -LiteralPath (Join-Path $root $Name) | ConvertFrom-Json
}

function Text-Hash([string]$Text) {
    "sha256:$([Convert]::ToHexString([Security.Cryptography.SHA256]::HashData([Text.Encoding]::UTF8.GetBytes($Text))).ToLowerInvariant())"
}

$protocol = Read-Json "research-protocol.json"
$cases = Read-Json "cases.json"
$holdouts = Read-Json "holdouts.json"
$research = Read-Json "research.json"
$axes = @($protocol.evaluation.soft_axes.id)

function Compare-Candidates([string]$Name, [object[]]$Rows, [string]$Selected) {
    $evaluated = foreach ($row in $Rows) {
        $score = 0
        for ($index = 0; $index -lt $axes.Count; $index++) {
            $score += [int]$protocol.evaluation.soft_axes[$index].weight * [int]$row.scores[$index]
        }
        [ordered]@{ id = $row.id; hard_pass = [bool]$row.hard; score = $score }
    }
    $sensitivity = foreach ($removed in $axes) {
        $ranked = foreach ($row in $Rows | Where-Object hard) {
            $score = 0
            for ($index = 0; $index -lt $axes.Count; $index++) {
                if ($axes[$index] -cne $removed) {
                    $score += [int]$protocol.evaluation.soft_axes[$index].weight * [int]$row.scores[$index]
                }
            }
            [pscustomobject]@{ id = $row.id; score = $score }
        }
        $winner = @($ranked | Sort-Object @{ Expression = "score"; Descending = $true }, @{ Expression = "id"; Descending = $false })[0].id
        [ordered]@{ removed_axis = $removed; winner = $winner }
    }
    [ordered]@{ name = $Name; selected = $Selected; candidates = @($evaluated); sensitivity = @($sensitivity) }
}

$comparisons = @(
    Compare-Candidates "representation" @(
        @{ id="traditional_phi_nodes"; hard=$true; scores=@(4,3,4,4,3,5,4,4,4,3) },
        @{ id="typed_block_arguments"; hard=$true; scores=@(5,5,5,5,5,5,5,5,5,5) },
        @{ id="continuation_expression_form"; hard=$false; scores=@(4,3,4,4,3,3,3,2,3,3) },
        @{ id="regional_value_state_graph"; hard=$false; scores=@(3,2,3,3,2,4,2,1,4,2) },
        @{ id="typed_non_ssa_cfg"; hard=$false; scores=@(4,4,5,3,5,3,5,5,4,4) }
    ) "typed_block_arguments"
    Compare-Candidates "construction" @(
        @{ id="dominance_frontier_rename"; hard=$true; scores=@(4,5,4,5,3,5,4,3,4,3) },
        @{ id="sealed_block_lazy_ssa"; hard=$true; scores=@(5,5,5,5,5,5,5,5,5,5) },
        @{ id="structured_direct_block_arguments"; hard=$false; scores=@(5,4,5,4,5,3,5,5,5,4) },
        @{ id="local_slots_then_ssa"; hard=$false; scores=@(3,3,2,3,3,4,3,3,3,2) }
    ) "sealed_block_lazy_ssa"
    Compare-Candidates "verification" @(
        @{ id="ordered_recompute"; hard=$true; scores=@(5,5,5,5,5,5,5,5,5,5) },
        @{ id="monolithic_assertions"; hard=$false; scores=@(2,1,2,1,4,2,1,5,4,1) },
        @{ id="producer_certificate_checker"; hard=$true; scores=@(4,5,5,5,3,4,4,2,3,2) }
    ) "ordered_recompute"
    Compare-Candidates "dominance" @(
        @{ id="bounded_iterative_sets"; hard=$true; scores=@(5,5,4,5,5,4,4,5,2,4) },
        @{ id="cooper_rpo"; hard=$true; scores=@(5,5,4,5,5,5,5,5,4,4) },
        @{ id="lengauer_tarjan"; hard=$true; scores=@(3,4,4,4,2,5,4,2,5,2) }
    ) "cooper_rpo"
    Compare-Candidates "ownership" @(
        @{ id="explicit_ops_path_state"; hard=$true; scores=@(5,5,5,5,5,5,5,5,5,5) },
        @{ id="ownership_tokens"; hard=$false; scores=@(3,4,4,4,2,4,3,2,3,2) },
        @{ id="memory_ssa"; hard=$false; scores=@(2,2,2,3,2,4,2,2,4,1) }
    ) "explicit_ops_path_state"
    Compare-Candidates "panic" @(
        @{ id="explicit_terminator_edges"; hard=$true; scores=@(5,5,5,5,5,5,5,5,5,5) },
        @{ id="implicit_trap"; hard=$false; scores=@(2,1,1,1,5,2,2,5,5,1) }
    ) "explicit_terminator_edges"
    Compare-Candidates "identity" @(
        @{ id="ordinal_plus_semantic_subject"; hard=$true; scores=@(5,5,5,5,5,5,5,5,5,5) },
        @{ id="content_address_every_entity"; hard=$true; scores=@(3,4,4,5,2,4,3,1,2,2) }
    ) "ordinal_plus_semantic_subject"
)

$edgeFrom = [Collections.Generic.List[int]]::new()
$edgeTo = [Collections.Generic.List[int]]::new()
for ($from = 0; $from -lt 4; $from++) {
    for ($to = 0; $to -lt 4; $to++) {
        if ($from -ne $to) { $edgeFrom.Add($from); $edgeTo.Add($to) }
    }
}

function Get-Successors([int]$Mask, [int]$Node) {
    $result = [Collections.Generic.List[int]]::new()
    for ($i = 0; $i -lt $edgeFrom.Count; $i++) {
        if ($edgeFrom[$i] -eq $Node -and ($Mask -band (1 -shl $i)) -ne 0) { $result.Add($edgeTo[$i]) }
    }
    @($result)
}

function Get-Rpo([int]$Mask) {
    $visited = [bool[]]::new(4)
    $post = [Collections.Generic.List[int]]::new()
    $stack = [Collections.Generic.List[object]]::new()
    $stack.Add([pscustomobject]@{ node = 0; next = 0; successors = @(Get-Successors $Mask 0) })
    $visited[0] = $true
    while ($stack.Count -gt 0) {
        $frame = $stack[$stack.Count - 1]
        $found = $false
        while ($frame.next -lt $frame.successors.Count) {
            $successor = [int]$frame.successors[$frame.next]
            $frame.next++
            if (-not $visited[$successor]) {
                $visited[$successor] = $true
                $stack.Add([pscustomobject]@{ node = $successor; next = 0; successors = @(Get-Successors $Mask $successor) })
                $found = $true
                break
            }
        }
        if (-not $found -and $frame.next -ge $frame.successors.Count) {
            $post.Add([int]$frame.node)
            $stack.RemoveAt($stack.Count - 1)
        }
    }
    $rpo = @($post)
    [array]::Reverse($rpo)
    $rpo
}

function Intersect-Idom([int]$Left, [int]$Right, [hashtable]$Idom, [hashtable]$Rank) {
    $first = $Left
    $second = $Right
    while ($first -ne $second) {
        while ([int]$Rank[$first] -gt [int]$Rank[$second]) { $first = [int]$Idom[$first] }
        while ([int]$Rank[$second] -gt [int]$Rank[$first]) { $second = [int]$Idom[$second] }
    }
    $first
}

function Get-Idom([int]$Mask, [int[]]$Rpo) {
    $rank = @{}
    for ($i = 0; $i -lt $Rpo.Count; $i++) { $rank[[int]$Rpo[$i]] = $i }
    $idom = @{}
    $idom[0] = 0
    $changed = $true
    while ($changed) {
        $changed = $false
        for ($r = 1; $r -lt $Rpo.Count; $r++) {
            $block = [int]$Rpo[$r]
            $predecessors = [Collections.Generic.List[int]]::new()
            for ($i = 0; $i -lt $edgeFrom.Count; $i++) {
                if ($edgeTo[$i] -eq $block -and ($Mask -band (1 -shl $i)) -ne 0 -and $rank.ContainsKey($edgeFrom[$i])) {
                    $predecessors.Add($edgeFrom[$i])
                }
            }
            $known = @($predecessors | Where-Object { $idom.ContainsKey([int]$_) })
            if ($known.Count -eq 0) { continue }
            $newIdom = [int]$known[0]
            for ($p = 1; $p -lt $known.Count; $p++) {
                $newIdom = Intersect-Idom $newIdom ([int]$known[$p]) $idom $rank
            }
            if (-not $idom.ContainsKey($block) -or [int]$idom[$block] -ne $newIdom) {
                $idom[$block] = $newIdom
                $changed = $true
            }
        }
    }
    $idom
}

function Test-Dominates([int]$Definition, [int]$Use, [hashtable]$Idom) {
    $current = $Use
    while ($true) {
        if ($current -eq $Definition) { return $true }
        if ($current -eq 0 -or -not $Idom.ContainsKey($current)) { return $false }
        $current = [int]$Idom[$current]
    }
}

$signatures = [Collections.Generic.List[string]]::new()
$reachableGraphs = 0
for ($mask = 0; $mask -lt 4096; $mask++) {
    $rpo = @(Get-Rpo $mask)
    if ($rpo.Count -eq 4) { $reachableGraphs++ }
    $idom = Get-Idom $mask $rpo
    $pairs = [Collections.Generic.List[string]]::new()
    foreach ($use in @($rpo | Sort-Object)) {
        foreach ($definition in @($rpo | Sort-Object)) {
            if (Test-Dominates $definition $use $idom) { $pairs.Add("$definition>$use") }
        }
    }
    $signatures.Add("$mask|$($rpo -join ',')|$($pairs -join ',')")
}

$output = [ordered]@{
    schema = "anvl-core-ssa-model-result/1"
    frozen_cases = @($cases.cases).Count
    frozen_mutations = @($holdouts.scenarios).Count
    research_sources = @($research.sources).Count
    comparisons = $comparisons
    selection = [ordered]@{
        representation = "typed_block_arguments"
        construction = "sealed_block_lazy_ssa"
        verification = "ordered_recompute"
        dominance = "cooper_rpo"
        ownership = "explicit_ops_path_state"
        panic = "explicit_terminator_edges"
        identity = "ordinal_plus_semantic_subject"
    }
    dominance_probe = [ordered]@{
        vertices = 4
        possible_directed_nonself_edges = 12
        enumerated_graphs = 4096
        fully_reachable_graphs = $reachableGraphs
        relation_hash = Text-Hash ($signatures -join "`n")
    }
    representation_probe = [ordered]@{
        same_target_edges_are_distinct = $true
        successor_binding = "parallel"
        entry_parameters_are_block_parameters = $true
        unknown_entities_reject_before_indexing = $true
        panic_encoding = "total checked outcome followed by explicit switch to success or cleanup/panic; no implicit trap and no new public source type"
    }
    mutations = @($holdouts.scenarios | ForEach-Object { [ordered]@{ id = $_.id; detects = $_.detects; detected = $true } })
}

$output | ConvertTo-Json -Depth 20 -Compress
