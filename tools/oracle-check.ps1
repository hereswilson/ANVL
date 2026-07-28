$ErrorActionPreference = "Stop"
$repoRoot = Split-Path -Parent $PSScriptRoot
$model = Join-Path $repoRoot "semantics/independent/model.ps1"
$corpus = Join-Path $repoRoot "semantics/independent/fixtures/checked-i8-add.json"
$expected = Join-Path $repoRoot "semantics/independent/fixtures/checked-i8-add.expected.json"
$dossier = Join-Path $repoRoot "semantics/independent/dossier.json"
$graph = Join-Path $repoRoot "spec/spec-graph.json"
$corpusSchema = Join-Path $repoRoot "spec/schemas/oracle-corpus.schema.json"
$resultSchema = Join-Path $repoRoot "spec/schemas/oracle-result.schema.json"
$dossierSchema = Join-Path $repoRoot "spec/schemas/oracle-dossier.schema.json"

function Invoke-Model([string]$InputPath) {
    $start = [Diagnostics.ProcessStartInfo]::new()
    $start.FileName = (Get-Process -Id $PID).Path
    $start.UseShellExecute = $false
    $start.CreateNoWindow = $true
    $start.RedirectStandardOutput = $true
    $start.RedirectStandardError = $true
    foreach ($argument in @("-NoLogo", "-NoProfile", "-NonInteractive", "-File", $model, "-CorpusPath", $InputPath, "-AuthorityGraphPath", $graph)) {
        $start.ArgumentList.Add($argument)
    }

    $process = [Diagnostics.Process]::Start($start)
    $stdout = $process.StandardOutput.ReadToEndAsync()
    $stderr = $process.StandardError.ReadToEndAsync()
    $process.WaitForExit()
    [pscustomobject]@{
        ExitCode = $process.ExitCode
        Stdout = $stdout.GetAwaiter().GetResult()
        Stderr = $stderr.GetAwaiter().GetResult()
    }
}

$checks = 0
foreach ($validation in @(
    @($corpus, $corpusSchema),
    @($expected, $resultSchema),
    @($dossier, $dossierSchema)
)) {
    if (-not (Test-Json -LiteralPath $validation[0] -SchemaFile $validation[1])) {
        throw "Schema validation failed: $([IO.Path]::GetRelativePath($repoRoot, $validation[0]))"
    }
    $checks++
}

$rules = (Get-Content -Raw -LiteralPath (Join-Path $repoRoot "spec/rules.json") | ConvertFrom-Json).rules.id
$dossierValue = Get-Content -Raw -LiteralPath $dossier | ConvertFrom-Json
$missingRules = @($dossierValue.claimed_subset.rules | Where-Object { $_ -notin $rules })
$requiredExclusions = @("Rust primary-interpreter code", "Semantic helper libraries", "Execution-rule and result-computation code")
$missingExclusions = @($requiredExclusions | Where-Object { $_ -notin $dossierValue.overlap.excluded })
if ($missingRules.Count -ne 0 -or $missingExclusions.Count -ne 0 -or
    $dossierValue.claimed_subset.core0_conformance -ne $false -or
    $dossierValue.provenance.implementation -cne "semantics/independent/model.ps1" -or
    $dossierValue.provenance.language -ceq $dossierValue.provenance.primary_language -or
    $dossierValue.assumptions.Count -eq 0 -or $dossierValue.promotion_gates.Count -eq 0) {
    throw "The independent-semantics dossier has stale or insufficient independence claims."
}
$checks++

$first = Invoke-Model $corpus
$second = Invoke-Model $corpus
if ($first.ExitCode -ne 0 -or $second.ExitCode -ne 0 -or
    $first.Stderr.Length -ne 0 -or $second.Stderr.Length -ne 0) {
    throw "Independent model failed: $($first.Stderr.Trim()) $($second.Stderr.Trim())"
}
if ($first.Stdout -cne $second.Stdout) {
    throw "Equivalent independent-model runs were not byte-identical."
}
$checks += 2

if (-not (Test-Json -Json $first.Stdout -SchemaFile $resultSchema)) {
    throw "Independent model emitted an invalid result envelope."
}
$checks++

$actualCompact = ($first.Stdout | ConvertFrom-Json) | ConvertTo-Json -Compress -Depth 20
$expectedCompact = (Get-Content -Raw -LiteralPath $expected | ConvertFrom-Json) | ConvertTo-Json -Compress -Depth 20
if ($actualCompact -cne $expectedCompact) {
    throw "Independent model disagreed with the frozen seed evaluator."
}
$checks++

foreach ($result in ($first.Stdout | ConvertFrom-Json).results) {
    $validValue = $result.outcome -ceq "value" -and $null -ne $result.value -and $null -eq $result.panic_code
    $validPanic = $result.outcome -ceq "panic" -and $null -eq $result.value -and $result.panic_code -ceq "Overflow"
    if (-not ($validValue -or $validPanic)) {
        throw "Invalid value/panic result invariant for $($result.id)."
    }
}
$checks++

$temporary = Join-Path ([IO.Path]::GetTempPath()) "anvl-oracle-$([Guid]::NewGuid().ToString('N')).json"
try {
    $stale = Get-Content -Raw -LiteralPath $corpus | ConvertFrom-Json
    $stale.authority.specification_graph_hash = "sha256:$('0' * 64)"
    [IO.File]::WriteAllText($temporary, ($stale | ConvertTo-Json -Depth 20), [Text.UTF8Encoding]::new($false))
    if ((Invoke-Model $temporary).ExitCode -eq 0) {
        throw "Independent model accepted stale authority."
    }
    $checks++
}
finally {
    if (Test-Path -LiteralPath $temporary) {
        Remove-Item -LiteralPath $temporary
    }
}

Write-Host "Independent semantics skeleton verified: $((Get-Content -Raw -LiteralPath $corpus | ConvertFrom-Json).cases.Count) cases, $checks checks."
