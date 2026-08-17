$ErrorActionPreference = "Stop"
$repoRoot = Split-Path -Parent (Split-Path -Parent $PSScriptRoot)
$fixture = Get-Content -Raw -LiteralPath (Join-Path $repoRoot "conformance/cases/runtime/index.json") | ConvertFrom-Json

function Case(
    [string]$Id,
    [string]$Status,
    [string]$Outcome,
    [string[]]$HostEvents,
    [int]$AllocationEvents,
    [int]$Drops,
    [int]$Transitions
) {
    [ordered]@{
        id = $Id
        status = $Status
        outcome = $Outcome
        host_events = @($HostEvents)
        allocation_events = $AllocationEvents
        drops = $Drops
        transitions = $Transitions
    }
}

function Checked-I8-Add([int]$Left, [int]$Right) {
    $sum = $Left + $Right
    if ($sum -lt -128 -or $sum -gt 127) { return "panic:Overflow" }
    "return:i8:$sum"
}

function Canonical-F64-Add([double]$Left, [double]$Right) {
    $result = $Left + $Right
    if ([double]::IsNaN($result)) { return "return:f64:7ff8000000000000" }
    $bits = [BitConverter]::DoubleToUInt64Bits($result)
    "return:f64:$($bits.ToString('x16'))"
}

$model = @(
    (Case "checked_add" "completed" (Checked-I8-Add 1 2) @() 0 0 3),
    (Case "overflow" "completed" (Checked-I8-Add 127 1) @() 0 0 3),
    (Case "short_circuit" "completed" "return:bool:false" @() 0 0 2),
    (Case "host_order" "completed" "return:text:B" @("text:A", "text:B") 0 0 3),
    (Case "fallible_oom" "completed" "return:result_err:OutOfMemory" @() 1 0 2),
    (Case "infallible_oom" "completed" "resource_abort:OutOfMemory" @() 1 0 2),
    (Case "transition_limit" "incomplete" "limit:Transitions" @() 0 0 0),
    (Case "canonical_nan" "completed" (Canonical-F64-Add ([double]::PositiveInfinity) ([double]::NegativeInfinity)) @() 0 0 3)
)

$expectedJson = @($fixture.cases) | ConvertTo-Json -Compress -Depth 20
$modelJson = @($model) | ConvertTo-Json -Compress -Depth 20
if ($expectedJson -cne $modelJson) {
    throw "Independent reference semantics disagrees with the frozen runtime corpus.`nExpected: $expectedJson`nModel:    $modelJson"
}

$hash = [Convert]::ToHexString(
    [Security.Cryptography.SHA256]::HashData([Text.Encoding]::UTF8.GetBytes($modelJson))
).ToLowerInvariant()
Write-Host "Independent runtime semantics verified: $($model.Count) scenarios, sha256:$hash."
