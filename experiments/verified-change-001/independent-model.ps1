$ErrorActionPreference = "Stop"

function Test-Apply(
    [bool]$Authority,
    [bool]$Base,
    [bool]$ProposalLink,
    [bool]$ValidationComplete,
    [bool]$Obligations,
    [bool]$IndependentApproval,
    [bool]$GrantCoversDelta,
    [bool]$ApprovalLink,
    [bool]$OutputAbsent,
    [bool]$ReplayInputs
) {
    $Authority -and $Base -and $ProposalLink -and $ValidationComplete -and $Obligations -and
        $IndependentApproval -and $GrantCoversDelta -and $ApprovalLink -and $OutputAbsent -and $ReplayInputs
}

$stateDisagreements = 0
$accepted = 0
$scenarios = 0
for ($mode = 0; $mode -lt 2; $mode++) {
    for ($mask = 0; $mask -lt 1024; $mask++) {
        $values = 0..9 | ForEach-Object { ($mask -band (1 -shl $_)) -ne 0 }
        $actual = Test-Apply @values
        $expected = $mask -eq 1023
        if ($actual -ne $expected) { $stateDisagreements++ }
        if ($actual) { $accepted++ }
        $scenarios++
    }
}

$edges = @(
    [pscustomobject]@{ from="source:io"; to="runtime:file_read" },
    [pscustomobject]@{ from="task:test"; to="tool:anvl_interpreter" },
    [pscustomobject]@{ from="tool:anvl_interpreter"; to="source:io" },
    [pscustomobject]@{ from="dependency:generator"; to="tool:build_script" },
    [pscustomobject]@{ from="tool:build_script"; to="host:process_exec" },
    [pscustomobject]@{ from="tool:build_script"; to="host:network" },
    [pscustomobject]@{ from="deploy:web"; to="credential:production" }
)

function Get-Closure([object[]]$OrderedEdges, [string[]]$Roots) {
    $seen = [Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)
    $pending = [Collections.Generic.Queue[string]]::new()
    foreach ($root in $Roots) { if ($seen.Add($root)) { $pending.Enqueue($root) } }
    while ($pending.Count -gt 0) {
        $current = $pending.Dequeue()
        foreach ($edge in $OrderedEdges) {
            if ($edge.from -ceq $current -and $seen.Add([string]$edge.to)) { $pending.Enqueue([string]$edge.to) }
        }
    }
    @($seen | Sort-Object)
}

$expectedClosure = @("host:network","host:process_exec","runtime:file_read","source:io","task:test","tool:anvl_interpreter","tool:build_script","dependency:generator") | Sort-Object
$closureDisagreements = 0
$closureReplays = 0
for ($iteration = 0; $iteration -lt 256; $iteration++) {
    $ordered = for ($offset = 0; $offset -lt $edges.Count; $offset++) {
        $edges[($offset + $iteration) % $edges.Count]
    }
    if (($iteration -band 1) -ne 0) { [array]::Reverse($ordered) }
    $actual = Get-Closure $ordered @("task:test", "dependency:generator")
    if (($actual -join "`n") -cne ($expectedClosure -join "`n")) { $closureDisagreements++ }
    $closureReplays++
}

$mutations = @(
    @{ id="stale_authority"; accepted=(Test-Apply $false $true $true $true $true $true $true $true $true $true) },
    @{ id="stale_base"; accepted=(Test-Apply $true $false $true $true $true $true $true $true $true $true) },
    @{ id="proposal_substitution"; accepted=(Test-Apply $true $true $false $true $true $true $true $true $true $true) },
    @{ id="incomplete_validation"; accepted=(Test-Apply $true $true $true $false $true $true $true $true $true $true) },
    @{ id="open_obligation"; accepted=(Test-Apply $true $true $true $true $false $true $true $true $true $true) },
    @{ id="self_approval"; accepted=(Test-Apply $true $true $true $true $true $false $true $true $true $true) },
    @{ id="underdeclared_capability"; accepted=(Test-Apply $true $true $true $true $true $true $false $true $true $true) },
    @{ id="approval_substitution"; accepted=(Test-Apply $true $true $true $true $true $true $true $false $true $true) },
    @{ id="overwrite_generation"; accepted=(Test-Apply $true $true $true $true $true $true $true $true $false $true) },
    @{ id="hidden_replay_input"; accepted=(Test-Apply $true $true $true $true $true $true $true $true $true $false) }
)

[ordered]@{
    schema = "anvl-verified-change-independent-result/1"
    state_scenarios = $scenarios
    accepted_state_scenarios = $accepted
    state_disagreements = $stateDisagreements
    capability_replays = $closureReplays
    capability_disagreements = $closureDisagreements
    closure = $expectedClosure
    mutation_counterexamples = @($mutations | ForEach-Object { [ordered]@{ id=$_.id; detected=(-not $_.accepted) } })
} | ConvertTo-Json -Depth 10 -Compress
