$ErrorActionPreference = "Stop"
$repoRoot = Split-Path -Parent $PSScriptRoot
$index = Get-Content -Raw -LiteralPath (Join-Path $repoRoot "conformance/cases/index.json") | ConvertFrom-Json
$schemaPath = Join-Path $repoRoot "spec/schemas/parser-conformance-case.schema.json"
$executableName = if ($IsWindows) { "anvl-parse-inspect.exe" } else { "anvl-parse-inspect" }
$executablePath = Join-Path $repoRoot "target/debug/$executableName"

& cargo build --quiet --manifest-path (Join-Path $repoRoot "Cargo.toml") -p anvl-syntax --bin anvl-parse-inspect
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

$parserCases = @($index.cases | Where-Object { $_.id.StartsWith("parser.", [StringComparison]::Ordinal) })
if ($parserCases.Count -eq 0) { throw "Parser conformance corpus is empty." }
foreach ($entry in $parserCases) {
    $casePath = Join-Path $repoRoot $entry.path
    if (-not (Test-Json -LiteralPath $casePath -SchemaFile $schemaPath)) {
        throw "Parser conformance schema validation failed: $($entry.path)"
    }
    $case = Get-Content -Raw -LiteralPath $casePath | ConvertFrom-Json
    if ($case.id -cne $entry.id) { throw "Parser conformance identity mismatch: $($entry.id)" }

    $limits = $case.limits
    $arguments = @(
        "--hex", [string]$case.input_hex,
        "--max-source-bytes", [string]$limits.max_source_bytes,
        "--max-operations", [string]$limits.max_operations,
        "--max-nodes", [string]$limits.max_nodes,
        "--max-depth", [string]$limits.max_depth,
        "--max-tree-elements", [string]$limits.max_tree_elements,
        "--max-tree-depth", [string]$limits.max_tree_depth
    )
    $first = (& $executablePath @arguments) -join "`n"
    if ($LASTEXITCODE -ne 0) { throw "Parser conformance execution failed: $($entry.id)" }
    $second = (& $executablePath @arguments) -join "`n"
    if ($LASTEXITCODE -ne 0 -or $first -cne $second) {
        throw "Parser conformance output is not deterministic: $($entry.id)"
    }
    $actual = $first | ConvertFrom-Json
    $expected = $case.expected
    if ($actual.bytes_hex -cne $case.input_hex -or $actual.root_text_hex -cne $case.input_hex -or
        $actual.complete -ne $expected.complete -or $actual.recovered -ne $expected.recovered -or
        $actual.build_accepted -ne $expected.build_accepted) {
        throw "Parser conformance status or losslessness mismatch: $($entry.id)"
    }
    if (($actual.diagnostics | ConvertTo-Json -Compress -Depth 5) -cne
        ($expected.diagnostics | ConvertTo-Json -Compress -Depth 5)) {
        throw "Parser conformance diagnostic mismatch: $($entry.id)"
    }
    foreach ($kind in $expected.required_nodes) {
        if ($kind -cnotin $actual.nodes) { throw "Parser conformance missing node ${kind}: $($entry.id)" }
    }
    foreach ($kind in $expected.forbidden_nodes) {
        if ($kind -cin $actual.nodes) { throw "Parser conformance forbidden node ${kind}: $($entry.id)" }
    }
    foreach ($leaf in $expected.required_leaves) {
        $count = @($actual.leaves | Where-Object {
            $_.kind -ceq $leaf.kind -and $_.name -ceq $leaf.name -and $_.text_hex -ceq $leaf.text_hex
        }).Count
        if ($count -ne $leaf.count) { throw "Parser conformance leaf count mismatch: $($entry.id)" }
    }
    if ($expected.operators.Count -gt 0 -and
        ($actual.operators | ConvertTo-Json -Compress -Depth 5) -cne
        ($expected.operators | ConvertTo-Json -Compress -Depth 5)) {
        throw "Parser conformance precedence mismatch: $($entry.id)"
    }
}

Write-Host "Parser conformance verified: $($parserCases.Count) cases."
