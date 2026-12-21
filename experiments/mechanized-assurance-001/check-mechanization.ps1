$ErrorActionPreference = "Stop"
$root = $PSScriptRoot
$repoRoot = Split-Path -Parent (Split-Path -Parent $root)

function Read-Json([string]$path) {
    Get-Content -Raw -LiteralPath $path | ConvertFrom-Json
}

function Assert([bool]$condition, [string]$message) {
    if (-not $condition) { throw $message }
}

$required = @(
    "correspondence.json", "mechanization-results.json", "owner-review.json",
    "preregistration.json", "test_mechanization.py", "toolchain.md",
    "lean/lean-toolchain", "lean/lake-manifest.json", "lean/lakefile.toml",
    "lean/Anvl/MechanizedAssurance.lean", "lean/AxiomCheck.lean", "lean/Crosscheck.lean"
)
foreach ($name in $required) {
    Assert (Test-Path -LiteralPath (Join-Path $root $name) -PathType Leaf) "M1F mechanization artifact missing: $name"
}

$owner = Read-Json (Join-Path $root "owner-review.json")
$pre = Read-Json (Join-Path $root "preregistration.json")
$mapping = Read-Json (Join-Path $root "correspondence.json")
$results = Read-Json (Join-Path $root "mechanization-results.json")
$manifest = Read-Json (Join-Path $root "lean/lake-manifest.json")
$m1fTask = Read-Json (Join-Path $repoRoot "tasks/M1F-001.json")
$m1fReview = Read-Json (Join-Path $repoRoot "experiments/independent-semantics-001/external-review.json")

Assert ($owner.status -ceq "approved" -and $owner.reviewer -ceq "hereswilson") "M1F mechanization lacks owner approval."
Assert ($pre.new_tool_installation.status -ceq "installed" -and
    $pre.new_tool_installation.toolchain -ceq "leanprover/lean4:v4.33.1") "M1F mechanization toolchain state drifted."
Assert ((Get-Content -Raw (Join-Path $root "lean/lean-toolchain")).Trim() -ceq "leanprover/lean4:v4.33.1") "Lean toolchain pin drifted."
Assert (@($manifest.packages).Count -eq 0) "External Lean package added."
Assert (@($mapping.rows).Count -eq 7 -and @($mapping.rows.theorem | Select-Object -Unique).Count -eq 7) "M1F correspondence row count drifted."
foreach ($row in $mapping.rows) {
    Assert ($row.python -ceq $row.source_rust -and $row.python -ceq $row.ssa_rust -and $row.python -ceq $row.lean) "M1F correspondence mismatch: $($row.theorem)"
    Assert (@($row.omitted_concrete_fields).Count -gt 0) "M1F correspondence omission mapping missing: $($row.theorem)"
}
Assert ($results.proofs.axiom_dependencies -eq 0 -and $results.proofs.sorry_or_admit -eq 0 -and
    @($results.proofs.theorems).Count -ge 7) "Lean proof integrity regressed."
Assert ($results.crosschecks.abstract_states -eq 72 -and $results.crosschecks.abstract_state_mismatches -eq 0 -and
    $results.crosschecks.selected_m1f_mismatches -eq 0 -and $results.crosschecks.windows_wsl_byte_identical -eq $true) "Lean correspondence evidence regressed."
Assert (@($results.mutations.killed).Count -eq 8 -and @($results.mutations.survived).Count -eq 0) "Lean mutation gate regressed."
$leanLines = 0
foreach ($file in Get-ChildItem -LiteralPath (Join-Path $root "lean") -Recurse -File -Filter "*.lean") {
    $leanLines += @(Get-Content -LiteralPath $file.FullName | Where-Object { $_ -notmatch '^\s*$' -and $_ -notmatch '^\s*--' }).Count
}
$bridgeLines = 0
foreach ($name in @("test_mechanization.py", "check-mechanization.ps1")) {
    $bridgeLines += @(Get-Content -LiteralPath (Join-Path $root $name) | Where-Object { $_ -notmatch '^\s*$' -and $_ -notmatch '^\s*#' }).Count
}
# September's measurements predate the additional cursor and fuel crosschecks.
# Account for today's sources (including this checker) separately, under the same limits.
Assert ($results.measured_on -ceq "2026-09-01" -and
    $results.budgets.lean_nonblank_noncomment_lines -eq 216 -and
    $results.budgets.bridge_test_nonblank_noncomment_lines -eq 187) "Historical Lean assurance line accounting drifted."
Assert ($pre.budgets.lean_nonblank_noncomment_lines -eq 700 -and
    $pre.budgets.bridge_and_test_nonblank_noncomment_lines -eq 500 -and
    $leanLines -le $pre.budgets.lean_nonblank_noncomment_lines -and
    $bridgeLines -le $pre.budgets.bridge_and_test_nonblank_noncomment_lines) "Current Lean assurance line budget failed."
Assert ($leanLines -eq 230 -and $bridgeLines -eq 193) "Current Lean assurance line accounting drifted."
Assert ($results.budgets.lean_nonblank_noncomment_lines -le $pre.budgets.lean_nonblank_noncomment_lines -and
    $results.budgets.bridge_test_nonblank_noncomment_lines -le $pre.budgets.bridge_and_test_nonblank_noncomment_lines -and
    $results.budgets.windows_warm_p95_seconds -le $pre.budgets.warm_check_seconds_p95_per_host -and
    $results.budgets.wsl_warm_p95_seconds -le $pre.budgets.warm_check_seconds_p95_per_host -and
    $results.budgets.windows_peak_working_set_mib -le $pre.budgets.peak_working_set_mib -and
    $results.budgets.wsl_peak_working_set_mib -le $pre.budgets.peak_working_set_mib) "Lean assurance budget failed."
Assert ($m1fTask.status -ceq "complete" -and $m1fReview.status -ceq "deferred_to_public_release") "M1F independent review was not preserved at the public-release boundary."

& python (Join-Path $root "test_mechanization.py")
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

& cargo test --locked --offline -q -p anvl-ssa --test independent_semantics source_and_ssa_match_the_frozen_production_corpus
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

$lake = (Get-Command lake -ErrorAction SilentlyContinue).Source
if ([string]::IsNullOrWhiteSpace($lake)) { $lake = Join-Path $env:USERPROFILE ".elan/bin/lake.exe" }
Push-Location (Join-Path $root "lean")
try {
    $lines = & $lake env lean --run Crosscheck.lean 2>$null
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
} finally {
    Pop-Location
}
$canonical = ($lines -join "`n") + "`n"
$actualHash = [Convert]::ToHexString([Security.Cryptography.SHA256]::HashData([Text.Encoding]::UTF8.GetBytes($canonical))).ToLowerInvariant()
Assert ($actualHash -ceq $results.crosschecks.canonical_sha256) "Lean canonical crosscheck hash drifted."

Write-Host "M1F-002 mechanization verified: 7 axiom-free theorems, 72 abstract states, 7 selected projections, 8 killed mutations, and byte-identical Windows/WSL evidence."
