$ErrorActionPreference = "Stop"
$repoRoot = Split-Path -Parent $PSScriptRoot
$index = Get-Content -Raw -LiteralPath (Join-Path $repoRoot "conformance/cases/index.json") | ConvertFrom-Json
$schemaPath = Join-Path $repoRoot "spec/schemas/type-conformance-case.schema.json"
$executableName = if ($IsWindows) { "anvl-type-inspect.exe" } else { "anvl-type-inspect" }
$executablePath = Join-Path $repoRoot "target/debug/$executableName"

& cargo build --quiet --manifest-path (Join-Path $repoRoot "Cargo.toml") -p anvl-type --bin anvl-type-inspect
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

$cases = @($index.cases | Where-Object { $_.id.StartsWith("type.", [StringComparison]::Ordinal) })
if ($cases.Count -eq 0) { throw "Type conformance corpus is empty." }
foreach ($entry in $cases) {
    $casePath = Join-Path $repoRoot $entry.path
    if (-not (Test-Json -LiteralPath $casePath -SchemaFile $schemaPath)) {
        throw "Type conformance schema validation failed: $($entry.path)"
    }
    $case = Get-Content -Raw -LiteralPath $casePath | ConvertFrom-Json
    if ($case.id -cne $entry.id) { throw "Type conformance identity mismatch: $($entry.id)" }
    $arguments = [Collections.Generic.List[string]]::new()
    foreach ($pair in @(
        @("package-id-hex", $case.package_id_hex),
        @("module-path", $case.module_path),
        @("source-hex", $case.source_hex),
        @("target-pointer-width", $case.target_pointer_width),
        @("mode", $case.mode)
    )) {
        $arguments.Add("--$($pair[0])")
        $arguments.Add([string]$pair[1])
    }
    foreach ($limitName in @("max_type_depth", "max_operations", "max_inference_variables", "max_evidence", "max_diagnostics", "max_explanation_operations", "max_response_bytes")) {
        $arguments.Add("--$($limitName.Replace('_', '-'))")
        $arguments.Add([string]$case.limits.$limitName)
    }
    if ($null -ne $case.limits.PSObject.Properties["pattern_limits"]) {
        foreach ($limitName in @("max_pattern_depth", "max_specialization_steps", "max_live_matrix_cells", "max_witness_nodes", "max_witnesses_per_match")) {
            $arguments.Add("--$($limitName.Replace('_', '-'))")
            $arguments.Add([string]$case.limits.pattern_limits.$limitName)
        }
    }
    if ($null -ne $case.expected.PSObject.Properties["constants"]) {
        $arguments.Add("--include-constants")
        $arguments.Add("true")
    }
    $first = (& $executablePath @arguments) -join "`n"
    if ($LASTEXITCODE -ne 0) { throw "Type conformance execution failed: $($entry.id)" }
    $second = (& $executablePath @arguments) -join "`n"
    if ($LASTEXITCODE -ne 0 -or $first -cne $second) {
        throw "Type conformance output is not deterministic: $($entry.id)"
    }
    $actual = ($first | ConvertFrom-Json) | ConvertTo-Json -Depth 30 -Compress
    $expected = $case.expected | ConvertTo-Json -Depth 30 -Compress
    if ($actual -cne $expected) { throw "Type conformance mismatch: $($entry.id)" }
}

Write-Host "Type conformance verified: $($cases.Count) cases."
