$ErrorActionPreference = "Stop"
$repoRoot = Split-Path -Parent $PSScriptRoot
$manifest = Join-Path $repoRoot "Cargo.toml"
$graph = Join-Path $repoRoot "spec/spec-graph.json"

$null = & cargo metadata --manifest-path $manifest --no-deps --format-version 1
if ($LASTEXITCODE -ne 0) {
    exit $LASTEXITCODE
}

if (-not (Test-Path -LiteralPath $graph -PathType Leaf)) {
    [Console]::Error.WriteLine("M0-000 invalid: missing spec/spec-graph.json and its authority bundle.")
    exit 2
}

& (Join-Path $repoRoot "tools/specgen.ps1") -Verify
if ($LASTEXITCODE -ne 0) {
    exit $LASTEXITCODE
}

$records = @(
    @("tasks/M0-000.json", "spec/schemas/task.schema.json"),
    @("evidence/agent/M0-000.json", "spec/schemas/evidence.schema.json")
)
foreach ($record in $records) {
    if (-not (Test-Json -LiteralPath (Join-Path $repoRoot $record[0]) -SchemaFile (Join-Path $repoRoot $record[1]))) {
        [Console]::Error.WriteLine("Schema validation failed: $($record[0])")
        exit 4
    }
}

Write-Host "Task and evidence records verified."
exit 0
