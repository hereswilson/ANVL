param(
    [Parameter(Mandatory = $true)][int]$Minus,
    [Parameter(Mandatory = $true)][int]$Zero,
    [Parameter(Mandatory = $true)][int]$Plus
)

$ErrorActionPreference = "Stop"

if ($Minus -lt 0 -or $Zero -lt 0 -or $Plus -lt 0) {
    throw "Task-difference category counts must be nonnegative."
}
if ($Minus + $Zero + $Plus -ne 100) {
    throw "Task-difference category counts must sum to exactly 100."
}

function Add-Ways(
    [Collections.Generic.Dictionary[int, System.Numerics.BigInteger]]$Distribution,
    [int]$Sum,
    [System.Numerics.BigInteger]$Ways
) {
    if ($Distribution.ContainsKey($Sum)) { $Distribution[$Sum] += $Ways }
    else { $Distribution.Add($Sum, $Ways) }
}

$distribution = [Collections.Generic.Dictionary[int, System.Numerics.BigInteger]]::new()
$distribution.Add(0, [System.Numerics.BigInteger]::One)
foreach ($draw in 1..100) {
    $next = [Collections.Generic.Dictionary[int, System.Numerics.BigInteger]]::new()
    foreach ($entry in $distribution.GetEnumerator()) {
        if ($Minus -gt 0) { Add-Ways $next ($entry.Key - 1) ($entry.Value * $Minus) }
        if ($Zero -gt 0) { Add-Ways $next $entry.Key ($entry.Value * $Zero) }
        if ($Plus -gt 0) { Add-Ways $next ($entry.Key + 1) ($entry.Value * $Plus) }
    }
    $distribution = $next
}

$total = [System.Numerics.BigInteger]::Pow([System.Numerics.BigInteger]100, 100)
$cumulative = [System.Numerics.BigInteger]::Zero
$lower = $null
$upper = $null
foreach ($sum in @($distribution.Keys | Sort-Object)) {
    $cumulative += $distribution[$sum]
    if ($null -eq $lower -and $cumulative * 40 -ge $total) { $lower = $sum }
    if ($null -eq $upper -and $cumulative * 40 -ge $total * 39) { $upper = $sum }
}

function Decimal-Text([int]$Numerator) {
    ([decimal]$Numerator / 100).ToString("0.00", [Globalization.CultureInfo]::InvariantCulture)
}

$estimate = $Plus - $Minus
[ordered]@{
    schema = "anvl-exact-discrete-task-bootstrap/1"
    experiment_id = "agent-usability-001"
    empirical_counts = [ordered]@{ minus_one = $Minus; zero = $Zero; plus_one = $Plus }
    point_estimate = [ordered]@{ numerator = $estimate; denominator = 100; decimal = Decimal-Text $estimate }
    interval95 = [ordered]@{
        lower_numerator = $lower
        upper_numerator = $upper
        denominator = 100
        lower_decimal = Decimal-Text $lower
        upper_decimal = Decimal-Text $upper
        quantile_rule = "first cumulative mass at or above 1/40 and 39/40"
    }
    method = [ordered]@{
        id = "exact_discrete_task_bootstrap"
        draws_with_replacement = 100
        seed = "not_applicable_exact_enumeration"
        monte_carlo_replicates = 0
        reachable_sums = $distribution.Count
        arithmetic = "standard-library arbitrary-precision integers"
    }
    claim_boundary = "Fixed 100-task corpus robustness interval only; no task-, human-, model-, language-, product-, market-, or industry-population inference."
} | ConvertTo-Json -Depth 8 -Compress
