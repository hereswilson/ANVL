$ErrorActionPreference = "Stop"

function Text-Hash([string]$Text) {
    "sha256:$([Convert]::ToHexString([Security.Cryptography.SHA256]::HashData([Text.Encoding]::UTF8.GetBytes($Text))).ToLowerInvariant())"
}

$edgeFrom = [Collections.Generic.List[int]]::new()
$edgeTo = [Collections.Generic.List[int]]::new()
for ($from = 0; $from -lt 4; $from++) {
    for ($to = 0; $to -lt 4; $to++) {
        if ($from -ne $to) { $edgeFrom.Add($from); $edgeTo.Add($to) }
    }
}

function Get-ReachableBits([int]$Mask) {
    $reachable = 1
    $changed = $true
    while ($changed) {
        $changed = $false
        for ($i = 0; $i -lt $edgeFrom.Count; $i++) {
            if (($Mask -band (1 -shl $i)) -eq 0) { continue }
            $fromBit = 1 -shl $edgeFrom[$i]
            $toBit = 1 -shl $edgeTo[$i]
            if (($reachable -band $fromBit) -ne 0 -and ($reachable -band $toBit) -eq 0) {
                $reachable = $reachable -bor $toBit
                $changed = $true
            }
        }
    }
    $reachable
}

function Get-DominatorBits([int]$Mask, [int]$Reachable) {
    $dom = [int[]]::new(4)
    $dom[0] = 1
    for ($node = 1; $node -lt 4; $node++) {
        if (($Reachable -band (1 -shl $node)) -ne 0) { $dom[$node] = $Reachable }
    }
    $changed = $true
    while ($changed) {
        $changed = $false
        for ($node = 1; $node -lt 4; $node++) {
            if (($Reachable -band (1 -shl $node)) -eq 0) { continue }
            $incoming = [Collections.Generic.List[int]]::new()
            for ($i = 0; $i -lt $edgeFrom.Count; $i++) {
                if ($edgeTo[$i] -eq $node -and ($Mask -band (1 -shl $i)) -ne 0 -and ($Reachable -band (1 -shl $edgeFrom[$i])) -ne 0) {
                    $incoming.Add($edgeFrom[$i])
                }
            }
            $intersection = $Reachable
            foreach ($predecessor in $incoming) { $intersection = $intersection -band $dom[$predecessor] }
            $next = $intersection -bor (1 -shl $node)
            if ($next -ne $dom[$node]) { $dom[$node] = $next; $changed = $true }
        }
    }
    $dom
}

$signatures = [Collections.Generic.List[string]]::new()
$fullyReachable = 0
for ($mask = 0; $mask -lt 4096; $mask++) {
    $reachable = Get-ReachableBits $mask
    if ($reachable -eq 15) { $fullyReachable++ }
    $dom = Get-DominatorBits $mask $reachable
    $reachableNodes = [Collections.Generic.List[int]]::new()
    for ($node = 0; $node -lt 4; $node++) {
        if (($reachable -band (1 -shl $node)) -ne 0) { $reachableNodes.Add($node) }
    }
    $pairs = [Collections.Generic.List[string]]::new()
    foreach ($use in $reachableNodes) {
        foreach ($definition in $reachableNodes) {
            if (($dom[$use] -band (1 -shl $definition)) -ne 0) { $pairs.Add("$definition>$use") }
        }
    }
    # The main model records deterministic DFS RPO. Recompute it independently only for the shared signature order.
    $visited = [bool[]]::new(4)
    $post = [Collections.Generic.List[int]]::new()
    $visitStack = [Collections.Generic.List[object]]::new()
    $visitStack.Add([pscustomobject]@{ node=0; next=0 })
    $visited[0] = $true
    while ($visitStack.Count -gt 0) {
        $frame = $visitStack[$visitStack.Count - 1]
        $advanced = $false
        while ($frame.next -lt 4) {
            $successor = $frame.next
            $frame.next++
            if ($successor -eq $frame.node) { continue }
            $edgeIndex = 0
            for ($from = 0; $from -lt 4; $from++) {
                for ($to = 0; $to -lt 4; $to++) {
                    if ($from -eq $to) { continue }
                    if ($from -eq $frame.node -and $to -eq $successor) { break }
                    $edgeIndex++
                }
                if ($from -eq $frame.node -and $to -eq $successor) { break }
            }
            if (($mask -band (1 -shl $edgeIndex)) -ne 0 -and -not $visited[$successor]) {
                $visited[$successor] = $true
                $visitStack.Add([pscustomobject]@{ node=$successor; next=0 })
                $advanced = $true
                break
            }
        }
        if (-not $advanced -and $frame.next -ge 4) { $post.Add([int]$frame.node); $visitStack.RemoveAt($visitStack.Count - 1) }
    }
    $rpo = @($post)
    [array]::Reverse($rpo)
    $signatures.Add("$mask|$($rpo -join ',')|$($pairs -join ',')")
}

[ordered]@{
    schema = "anvl-core-ssa-independent-model-result/1"
    algorithm = "iterative_dominator_sets_over_reachable_graph"
    vertices = 4
    enumerated_graphs = 4096
    fully_reachable_graphs = $fullyReachable
    relation_hash = Text-Hash ($signatures -join "`n")
    independence = "Does not use reverse-postorder immediate-dominator intersection, producer caches, or model.ps1 functions; only the canonical edge enumeration and output signature are shared."
} | ConvertTo-Json -Depth 10 -Compress
