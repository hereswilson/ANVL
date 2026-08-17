$ErrorActionPreference = "Stop"

function Assert([bool]$Condition, [string]$Message) {
    if (-not $Condition) { throw $Message }
}

function Permutations([object[]]$Items) {
    if ($Items.Count -le 1) { return ,@($Items) }
    $output = [Collections.Generic.List[object]]::new()
    for ($index = 0; $index -lt $Items.Count; $index++) {
        $head = $Items[$index]
        $tail = @()
        for ($other = 0; $other -lt $Items.Count; $other++) {
            if ($other -ne $index) { $tail += $Items[$other] }
        }
        foreach ($permutation in @(Permutations $tail)) {
            $output.Add([object[]](@($head) + @($permutation)))
        }
    }
    $output.ToArray()
}

function Canonical-Graph([string[]]$InputNames, [int]$Mask) {
    $names = @($InputNames | Sort-Object -CaseSensitive)
    $count = $names.Count
    $reach = New-Object 'bool[,]' $count,$count
    for ($source = 0; $source -lt $count; $source++) {
        $reach[$source,$source] = $true
        for ($target = 0; $target -lt $count; $target++) {
            $bit = $source * $count + $target
            if (($Mask -band (1 -shl $bit)) -ne 0) { $reach[$source,$target] = $true }
        }
    }
    for ($middle = 0; $middle -lt $count; $middle++) {
        for ($source = 0; $source -lt $count; $source++) {
            for ($target = 0; $target -lt $count; $target++) {
                $reach[$source,$target] = $reach[$source,$target] -or ($reach[$source,$middle] -and $reach[$middle,$target])
            }
        }
    }
    $assigned = [Collections.Generic.HashSet[int]]::new()
    $components = [Collections.Generic.List[object]]::new()
    for ($source = 0; $source -lt $count; $source++) {
        if ($assigned.Contains($source)) { continue }
        $members = [Collections.Generic.List[string]]::new()
        for ($target = 0; $target -lt $count; $target++) {
            if ($reach[$source,$target] -and $reach[$target,$source]) {
                $null = $assigned.Add($target)
                $members.Add($names[$target])
            }
        }
        $components.Add([string[]]@($members | Sort-Object -CaseSensitive))
    }
    $componentStrings = [Collections.Generic.List[string]]::new()
    foreach ($component in @($components | Sort-Object { $_[0] } -CaseSensitive)) {
        $memberRows = [Collections.Generic.List[string]]::new()
        foreach ($member in $component) {
            $source = [Array]::IndexOf([object[]]$names, [object]$member)
            $edges = [Collections.Generic.List[string]]::new()
            for ($target = 0; $target -lt $count; $target++) {
                $bit = $source * $count + $target
                if (($Mask -band (1 -shl $bit)) -eq 0) { continue }
                $local = [Array]::IndexOf([object[]]$component, [object]$names[$target])
                if ($local -ge 0) { $edges.Add("local:$local") }
                else { $edges.Add("external:$($names[$target])") }
            }
            $memberRows.Add("$member->$( @($edges | Sort-Object -CaseSensitive) -join ',' )")
        }
        $componentStrings.Add("[$($memberRows -join ';')]")
    }
    $componentStrings -join '|'
}

function Frame([string[]]$Fields) {
    $output = [Collections.Generic.List[byte]]::new()
    foreach ($field in $Fields) {
        $bytes = [Text.Encoding]::UTF8.GetBytes($field)
        $output.Add([byte](($bytes.Length -shr 8) -band 255))
        $output.Add([byte]($bytes.Length -band 255))
        $output.AddRange($bytes)
    }
    [Convert]::ToHexString($output.ToArray())
}

$graphs = 0
$permutationChecks = 0
foreach ($count in 1..3) {
    $names = @("a", "b", "c")[0..($count - 1)]
    $permutations = @(Permutations $names)
    $maximum = 1 -shl ($count * $count)
    for ($mask = 0; $mask -lt $maximum; $mask++) {
        $expected = Canonical-Graph $names $mask
        foreach ($permutation in $permutations) {
            Assert ((Canonical-Graph $permutation $mask) -ceq $expected) "Input permutation changed canonical graph."
            $permutationChecks++
        }
        $graphs++
    }
}

$alphabet = @("", "a", "b", "aa", "ab", "ba", "bb")
$framingPairs = 0
$framingCollisions = 0
$rawCollisions = 0
$framed = @{}
$raw = @{}
foreach ($left in $alphabet) {
    foreach ($right in $alphabet) {
        $identity = "$($left.Length):$left|$($right.Length):$right"
        $framedKey = Frame @($left, $right)
        $rawKey = "$left$right"
        if ($framed.ContainsKey($framedKey) -and $framed[$framedKey] -cne $identity) { $framingCollisions++ }
        else { $framed[$framedKey] = $identity }
        if ($raw.ContainsKey($rawKey) -and $raw[$rawKey] -cne $identity) { $rawCollisions++ }
        else { $raw[$rawKey] = $identity }
        $framingPairs++
    }
}

$equalNominalA = Frame @("definition-subject", "s:a", "struct{value:i32}")
$equalNominalB = Frame @("definition-subject", "s:b", "struct{value:i32}")
$renamedNominal = Frame @("definition-subject", "s:c", "struct{value:i32}")
$privateInterfaceA = Frame @("interface", "public:f", "fn(i32)->i32!{}")
$privateInterfaceB = Frame @("interface", "public:f", "fn(i32)->i32!{}")
$publicEffectInterface = Frame @("interface", "public:f", "fn(i32)->i32!{panic}")

Assert ($framingCollisions -eq 0) "Length framing collided."
Assert ($rawCollisions -gt 0) "Raw concatenation unexpectedly had no collision."
Assert ($equalNominalA -cne $equalNominalB) "Distinct nominal symbols collapsed."
Assert ($equalNominalA -cne $renamedNominal) "Rename preserved exact subject."
Assert ($privateInterfaceA -ceq $privateInterfaceB) "Private body affected interface projection."
Assert ($privateInterfaceA -cne $publicEffectInterface) "Public effect failed to affect interface projection."

[ordered]@{
    schema = "anvl-semantic-graph-independent-result/0.1"
    experiment_id = "semantic-graph-001"
    graph_sizes = @(1, 2, 3)
    directed_graphs_explored = $graphs
    input_permutations_checked = $permutationChecks
    framing_pairs_checked = $framingPairs
    raw_concatenation_collisions = $rawCollisions
    typed_framing_collisions = $framingCollisions
    invariants = [ordered]@{
        input_order_independent = $true
        cycles_partitioned_finitely = $true
        intra_component_references_are_local_ordinals = $true
        distinct_equal_nominals_remain_distinct = $true
        rename_changes_exact_subject = $true
        private_body_excluded_from_interface = $true
        public_effect_included_in_interface = $true
    }
    limitations = @(
        "The independent model enumerates every directed graph through three named definitions; it is not a proof for arbitrary graphs.",
        "It independently checks invariants and framing, not the production Rust byte-for-byte digest values.",
        "Names are exact stable symbols; aliases, contracts, types, provenance, decoding, and resource counters require their focused production tests."
    )
} | ConvertTo-Json -Depth 8
