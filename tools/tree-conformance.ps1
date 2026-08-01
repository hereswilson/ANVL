$ErrorActionPreference = "Stop"
$repoRoot = Split-Path -Parent $PSScriptRoot
$index = Get-Content -Raw -LiteralPath (Join-Path $repoRoot "conformance/cases/index.json") | ConvertFrom-Json
$schemaPath = Join-Path $repoRoot "spec/schemas/tree-conformance-case.schema.json"
$executableName = if ($IsWindows) { "anvl-tree-inspect.exe" } else { "anvl-tree-inspect" }
$executablePath = Join-Path $repoRoot "target/debug/$executableName"

& cargo build --quiet --manifest-path (Join-Path $repoRoot "Cargo.toml") -p anvl-syntax --bin anvl-tree-inspect
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

$treeCases = @($index.cases | Where-Object { $_.id.StartsWith("tree.", [StringComparison]::Ordinal) })
if ($treeCases.Count -eq 0) { throw "Tree conformance corpus is empty." }

foreach ($entry in $treeCases) {
    $casePath = Join-Path $repoRoot $entry.path
    if (-not (Test-Json -LiteralPath $casePath -SchemaFile $schemaPath)) {
        throw "Tree conformance schema validation failed: $($entry.path)"
    }
    $case = Get-Content -Raw -LiteralPath $casePath | ConvertFrom-Json
    if ($case.id -cne $entry.id) { throw "Tree conformance identity mismatch: $($entry.id)" }

    $arguments = @("--scenario", [string]$case.scenario)
    foreach ($program in $case.input.programs) {
        $expectedError = if ($null -eq $program.expected_error) { "" } else { [string]$program.expected_error }
        $arguments += @(
            "--program", [string]$program.id,
            [string]$program.limits.max_text_bytes,
            [string]$program.limits.max_elements,
            [string]$program.limits.max_open_node_depth,
            $expectedError
        )
        foreach ($event in $program.events) {
            $encoded = switch ([string]$event.op) {
                "start" { "start|$($event.kind)" }
                "leaf" { "leaf|$($event.kind)|$($event.name)|$($event.text_hex)" }
                "lexical" { "lexical|$($event.kind)|$($event.name)|$($event.source_hex)|$($event.start)|$($event.end)" }
                "finish_node" { "finish_node" }
                "finish_tree" { "finish_tree" }
                default { throw "Unknown tree event: $($event.op)" }
            }
            $arguments += @("--event", $encoded)
        }
        $arguments += "--end-program"
    }
    foreach ($edit in $case.input.token_edits) {
        $arguments += @("--token-edit", "$($edit.source_tree)|$($edit.path)|$($edit.kind)|$($edit.name)|$($edit.text_hex)|$($edit.result_tree)")
    }
    foreach ($edit in $case.input.node_edits) {
        $arguments += @("--node-edit", "$($edit.source_tree)|$($edit.path)|$($edit.replacement_tree)|$($edit.result_tree)")
    }
    if ($null -ne $case.input.report_tree) {
        $arguments += @("--report", [string]$case.input.report_tree)
    }
    foreach ($assertion in $case.input.assertions) {
        $encodedAssertion = @(
            $assertion.name,
            $assertion.predicate,
            $assertion.left_tree,
            $assertion.left_path,
            $assertion.right_tree,
            $assertion.right_path,
            $assertion.text_hex,
            $assertion.other_text_hex
        ) -join "|"
        $arguments += @("--assert", $encodedAssertion)
    }

    $first = (& $executablePath @arguments) -join "`n"
    if ($LASTEXITCODE -ne 0) { throw "Tree conformance execution failed: $($entry.id)" }
    $second = (& $executablePath @arguments) -join "`n"
    if ($LASTEXITCODE -ne 0 -or $first -cne $second) {
        throw "Tree conformance output is not deterministic: $($entry.id)"
    }
    $actual = $first | ConvertFrom-Json
    if ($actual.scenario -cne $case.scenario) { throw "Tree scenario mismatch: $($entry.id)" }
    $actual.PSObject.Properties.Remove("scenario")

    foreach ($check in $actual.checks) {
        if (-not $check.passed) { throw "Tree conformance check failed: $($entry.id)/$($check.name)" }
    }
    $cursor = 0
    $reconstructed = ""
    foreach ($leaf in $actual.leaves) {
        if ($leaf.start -ne $cursor -or $leaf.end -lt $leaf.start) {
            throw "Tree leaves are not ordered and contiguous: $($entry.id)"
        }
        $zeroWidthAllowed = ($leaf.kind -ceq "missing") -or
            ($leaf.kind -ceq "token" -and $leaf.name -ceq "eof")
        if (($leaf.end -eq $leaf.start) -ne $zeroWidthAllowed) {
            throw "Tree zero-width leaf policy failed: $($entry.id)/$($leaf.path)"
        }
        $cursor = $leaf.end
        $reconstructed += $leaf.text_hex
    }
    if ($reconstructed -cne $actual.text_hex -or $cursor -ne [int]($actual.text_hex.Length / 2)) {
        throw "Tree reconstruction failed: $($entry.id)"
    }

    $actualJson = $actual | ConvertTo-Json -Compress -Depth 10
    $expectedJson = $case.expected | ConvertTo-Json -Compress -Depth 10
    if ($actualJson -cne $expectedJson) { throw "Tree conformance output mismatch: $($entry.id)" }
}

Write-Host "Tree conformance verified: $($treeCases.Count) cases."
