$ErrorActionPreference = "Stop"
$root = $PSScriptRoot
$analyzer = Join-Path $root "exact-bootstrap.ps1"

function Assert([bool]$Condition, [string]$Message) {
    if (-not $Condition) { throw $Message }
}

function Analyze([int]$Minus, [int]$Zero, [int]$Plus) {
    (& $analyzer -Minus $Minus -Zero $Zero -Plus $Plus | Out-String).Replace("`r`n", "`n")
}

Assert (Test-Path -LiteralPath $analyzer -PathType Leaf) "Exact discrete task-bootstrap analyzer is missing."

$allPlusText = Analyze 0 0 100
$allPlus = $allPlusText | ConvertFrom-Json
Assert ($allPlus.point_estimate.numerator -eq 100 -and $allPlus.interval95.lower_numerator -eq 100 -and $allPlus.interval95.upper_numerator -eq 100) "All-positive distribution is not exactly one."
Assert ($allPlusText -ceq (Analyze 0 0 100)) "Identical inputs did not produce byte-identical analysis."

$allMinus = Analyze 100 0 0 | ConvertFrom-Json
Assert ($allMinus.point_estimate.numerator -eq -100 -and $allMinus.interval95.lower_numerator -eq -100 -and $allMinus.interval95.upper_numerator -eq -100) "All-negative distribution is not exactly minus one."

$allZero = Analyze 0 100 0 | ConvertFrom-Json
Assert ($allZero.point_estimate.numerator -eq 0 -and $allZero.interval95.lower_numerator -eq 0 -and $allZero.interval95.upper_numerator -eq 0) "All-zero distribution is not exactly zero."

$symmetric = Analyze 20 60 20 | ConvertFrom-Json
Assert ($symmetric.point_estimate.numerator -eq 0 -and $symmetric.interval95.lower_numerator -eq -$symmetric.interval95.upper_numerator -and $symmetric.interval95.lower_numerator -lt 0) "Symmetric empirical distribution did not produce a symmetric interval."
Assert ($symmetric.method.seed -ceq "not_applicable_exact_enumeration" -and $symmetric.method.monte_carlo_replicates -eq 0 -and $symmetric.method.reachable_sums -eq 201) "Analyzer introduced sampling or omitted its exact boundary."

$rejected = $false
try { & $analyzer -Minus 1 -Zero 1 -Plus 1 *> $null } catch { $rejected = $_.Exception.Message -match "sum to exactly 100" }
Assert $rejected "Analyzer accepted a non-100-task distribution."

$rejected = $false
try { & $analyzer -Minus -1 -Zero 101 -Plus 0 *> $null } catch { $rejected = $_.Exception.Message -match "nonnegative" }
Assert $rejected "Analyzer accepted a negative category count."

Write-Host "M1E-004 exact bootstrap tests passed: exact endpoints, symmetry, deterministic replay, seed-free execution, and invalid-input rejection."
