$ErrorActionPreference = "Stop"
$root = $PSScriptRoot
$candidates = Get-Content -Raw -LiteralPath (Join-Path $root "candidates.json") | ConvertFrom-Json
$protocol = Get-Content -Raw -LiteralPath (Join-Path $root "research-protocol.json") | ConvertFrom-Json
$cases = Get-Content -Raw -LiteralPath (Join-Path $root "cases.json") | ConvertFrom-Json
$holdouts = Get-Content -Raw -LiteralPath (Join-Path $root "holdouts.json") | ConvertFrom-Json

$weights = @{}
foreach ($axis in $protocol.evaluation.soft_axes) { $weights[[string]$axis.id] = [int]$axis.weight }

function Score($candidate, $override, [int]$conservativeBonus) {
    if (@($candidate.hard_failures).Count -gt 0) { return $null }
    $score = 0
    foreach ($property in $candidate.scores.PSObject.Properties) {
        $weight = if ($override.ContainsKey($property.Name)) { [int]$override[$property.Name] } else { [int]$weights[$property.Name] }
        $score += [int]$property.Value * $weight
    }
    if ($candidate.id -ceq "feature_specific_structural_commands") { $score += $conservativeBonus }
    $score
}

function Rank($override, [int]$conservativeBonus) {
    @($candidates.candidates | ForEach-Object {
        $score = Score $_ $override $conservativeBonus
        [pscustomobject]@{ id = $_.id; hard_pass = ($null -ne $score); score = $score }
    } | Sort-Object @{Expression={if ($null -eq $_.score) {[int]::MinValue} else {$_.score}};Descending=$true}, id)
}

$baseline = Rank @{} 0
$selected = @($baseline | Where-Object hard_pass)[0]
$axisChanges = 0
foreach ($axis in $protocol.evaluation.soft_axes) {
    $ranked = Rank @{$axis.id = 0} 0
    if (@($ranked | Where-Object hard_pass)[0].id -cne $selected.id) { $axisChanges++ }
}
$complexity = Rank @{implementation_simplicity = 8} 0
$conservative = Rank @{} 5

[ordered]@{
    schema = "anvl-semantic-transaction-model-output/1"
    frozen_cases = @($cases.cases).Count
    frozen_mutations = @($holdouts.mutations).Count
    candidates = $baseline
    hard_pass_designs = @($baseline | Where-Object hard_pass).Count
    selected = $selected.id
    selected_score = $selected.score
    single_axis_winner_changes = $axisChanges
    doubled_complexity_winner = @($complexity | Where-Object hard_pass)[0].id
    conservative_bonus_winner = @($conservative | Where-Object hard_pass)[0].id
    mutation_links_nonempty = (@($holdouts.mutations | Where-Object { [string]::IsNullOrWhiteSpace($_.detector) }).Count -eq 0)
} | ConvertTo-Json -Depth 8 -Compress
