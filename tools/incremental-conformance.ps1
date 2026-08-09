$ErrorActionPreference = "Stop"
$repoRoot = Split-Path -Parent $PSScriptRoot
$index = Get-Content -Raw -LiteralPath (Join-Path $repoRoot "conformance/cases/index.json") | ConvertFrom-Json
$schemaPath = Join-Path $repoRoot "spec/schemas/incremental-conformance-case.schema.json"
$executableName = if ($IsWindows) { "anvl-reparse-inspect.exe" } else { "anvl-reparse-inspect" }
$executablePath = Join-Path $repoRoot "target/debug/$executableName"

& cargo build --quiet --manifest-path (Join-Path $repoRoot "Cargo.toml") -p anvl-syntax --bin anvl-reparse-inspect
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

$cases = @($index.cases | Where-Object { $_.id.StartsWith("incremental.", [StringComparison]::Ordinal) })
if ($cases.Count -eq 0) { throw "Incremental conformance corpus is empty." }
foreach ($entry in $cases) {
    $casePath = Join-Path $repoRoot $entry.path
    if (-not (Test-Json -LiteralPath $casePath -SchemaFile $schemaPath)) {
        throw "Incremental conformance schema validation failed: $($entry.path)"
    }
    $case = Get-Content -Raw -LiteralPath $casePath | ConvertFrom-Json
    if ($case.id -cne $entry.id) { throw "Incremental conformance identity mismatch: $($entry.id)" }
    $limits = $case.limits
    $arguments = @(
        "--old-hex", [string]$case.old_input_hex,
        "--start", [string]$case.edit.start,
        "--end", [string]$case.edit.end,
        "--replacement-hex", [string]$case.edit.replacement_hex,
        "--max-source-bytes", [string]$limits.max_source_bytes,
        "--max-operations", [string]$limits.max_operations,
        "--max-nodes", [string]$limits.max_nodes,
        "--max-depth", [string]$limits.max_depth,
        "--max-tree-elements", [string]$limits.max_tree_elements,
        "--max-tree-depth", [string]$limits.max_tree_depth
    )
    $first = (& $executablePath @arguments) -join "`n"
    if ($LASTEXITCODE -ne 0) { throw "Incremental conformance execution failed: $($entry.id)" }
    $second = (& $executablePath @arguments) -join "`n"
    if ($LASTEXITCODE -ne 0 -or $first -cne $second) {
        throw "Incremental conformance output is not deterministic: $($entry.id)"
    }
    $actual = $first | ConvertFrom-Json
    $expected = $case.expected
    if ($actual.outcome -cne $expected.outcome -or
        $actual.new_input_hex -cne $expected.new_input_hex -or
        $actual.clean_equivalent -ne $expected.clean_equivalent -or
        $actual.complete -ne $expected.complete -or
        $actual.recovered -ne $expected.recovered -or
        $actual.build_accepted -ne $expected.build_accepted) {
        throw "Incremental conformance status mismatch: $($entry.id)"
    }
    if ($expected.outcome -ceq "reparsed" -and
        ($actual.min_reused_nodes -lt $expected.min_reused_nodes -or
         $actual.min_reused_bytes -lt $expected.min_reused_bytes)) {
        throw "Incremental conformance reuse mismatch: $($entry.id)"
    }
}

Write-Host "Incremental conformance verified: $($cases.Count) cases."
