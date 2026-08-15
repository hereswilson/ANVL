$ErrorActionPreference = "Stop"
$repoRoot = Split-Path -Parent $PSScriptRoot
$index = Get-Content -Raw -LiteralPath (Join-Path $repoRoot "conformance/cases/index.json") | ConvertFrom-Json
$schemaPath = Join-Path $repoRoot "spec/schemas/resolver-conformance-case.schema.json"
$executableName = if ($IsWindows) { "anvl-resolve-inspect.exe" } else { "anvl-resolve-inspect" }
$executablePath = Join-Path $repoRoot "target/debug/$executableName"

& cargo build --quiet --manifest-path (Join-Path $repoRoot "Cargo.toml") -p anvl-resolve --bin anvl-resolve-inspect
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

$cases = @($index.cases | Where-Object { $_.id.StartsWith("resolver.", [StringComparison]::Ordinal) })
if ($cases.Count -eq 0) { throw "Resolver conformance corpus is empty." }
foreach ($entry in $cases) {
    $casePath = Join-Path $repoRoot $entry.path
    if (-not (Test-Json -LiteralPath $casePath -SchemaFile $schemaPath)) {
        throw "Resolver conformance schema validation failed: $($entry.path)"
    }
    $case = Get-Content -Raw -LiteralPath $casePath | ConvertFrom-Json
    if ($case.id -cne $entry.id) { throw "Resolver conformance identity mismatch: $($entry.id)" }
    $arguments = [Collections.Generic.List[string]]::new()
    foreach ($module in $case.modules) {
        $arguments.Add("--module")
        $arguments.Add("$($module.package_id_hex),$($module.module_path),$($module.source_hex)")
    }
    foreach ($limitName in @("max_modules", "max_declarations", "max_imports", "max_operations", "max_diagnostics", "max_input_bytes")) {
        $arguments.Add("--$($limitName.Replace('_', '-'))")
        $arguments.Add([string]$case.limits.$limitName)
    }
    $first = (& $executablePath @arguments) -join "`n"
    if ($LASTEXITCODE -ne 0) { throw "Resolver conformance execution failed: $($entry.id)" }
    $second = (& $executablePath @arguments) -join "`n"
    if ($LASTEXITCODE -ne 0 -or $first -cne $second) {
        throw "Resolver conformance output is not deterministic: $($entry.id)"
    }
    $actual = ($first | ConvertFrom-Json) | ConvertTo-Json -Depth 20 -Compress
    $expected = $case.expected | ConvertTo-Json -Depth 20 -Compress
    if ($actual -cne $expected) { throw "Resolver conformance mismatch: $($entry.id)" }
}

Write-Host "Resolver conformance verified: $($cases.Count) cases."
