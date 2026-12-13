$ErrorActionPreference = "Stop"
$repoRoot = Split-Path -Parent $PSScriptRoot
$model = Join-Path $repoRoot "semantics/independent/model.ps1"
$corpus = Join-Path $repoRoot "semantics/independent/fixtures/checked-i8-add-0052.json"
$expected = Join-Path $repoRoot "semantics/independent/fixtures/checked-i8-add.expected-0052.json"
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
# Decisions 0048–0052 leave the four literal i8 sums and overflow outcomes unchanged.
foreach ($pair in @(@($corpus, 'checked-i8-add-0049.json', 'cases'), @($expected, 'checked-i8-add.expected-0049.json', 'results'))) {
    $current = Get-Content -Raw $pair[0] | ConvertFrom-Json
    $prior = Get-Content -Raw (Join-Path $PSScriptRoot "../semantics/independent/fixtures/$($pair[1])") | ConvertFrom-Json
    $field = $pair[2]
    if (($current.$field | ConvertTo-Json -Depth 20 -Compress) -cne ($prior.$field | ConvertTo-Json -Depth 20 -Compress)) {
        throw 'Decision 0052 seed migration changed frozen inputs or outcomes.'
    }
}
$previousAuthority = (Get-Content -Raw (Join-Path $repoRoot 'semantics/independent/fixtures/checked-i8-add-0047.json') | ConvertFrom-Json).authority
foreach ($pair in @(@($corpus, 'checked-i8-add.json', 'cases'), @($expected, 'checked-i8-add.expected.json', 'results'), @($corpus, 'checked-i8-add-0046.json', 'cases'), @($expected, 'checked-i8-add.expected-0046.json', 'results'), @($corpus, 'checked-i8-add-0047.json', 'cases'), @($expected, 'checked-i8-add.expected-0047.json', 'results'))) {
    $current = Get-Content -Raw $pair[0] | ConvertFrom-Json
    $historical = Get-Content -Raw (Join-Path $repoRoot "semantics/independent/fixtures/$($pair[1])") | ConvertFrom-Json
    $field = $pair[2]
    if (($current.$field | ConvertTo-Json -Depth 20 -Compress) -cne ($historical.$field | ConvertTo-Json -Depth 20 -Compress)) {
        throw 'Decision 0049 seed migration changed frozen cases or literal arithmetic outcomes.'
    }
    if ($previousAuthority.rule_set_hash -cne $historical.authority.rule_set_hash -or
        $previousAuthority.semantic_configuration_hash -cne $historical.authority.semantic_configuration_hash) {
        throw 'Historical seed rule/configuration authority changed.'
    }
}
$historicalRevision = 'ec9216086f957bfa0d928dbeb66aa6242f1b96db'
& (Join-Path $repoRoot 'tools/immutable-revision-check.ps1') -Revision $historicalRevision
$oldRules = (& git -C $repoRoot show "$historicalRevision`:spec/rules.json") | ConvertFrom-Json
if ($LASTEXITCODE -ne 0) { throw 'Historical seed rules are unavailable.' }
$oldConfig = (& git -C $repoRoot show "$historicalRevision`:spec/semantic-config.json") | ConvertFrom-Json
if ($LASTEXITCODE -ne 0) { throw 'Historical seed configuration is unavailable.' }
$currentRules = Get-Content -Raw (Join-Path $repoRoot 'spec/rules.json') | ConvertFrom-Json
$currentConfig = Get-Content -Raw (Join-Path $repoRoot 'spec/semantic-config.json') | ConvertFrom-Json
foreach ($id in @('DYN-002', 'INT-001')) {
    $old = @($oldRules.rules | Where-Object id -CEQ $id)
    $now = @($currentRules.rules | Where-Object id -CEQ $id)
    if ($old.Count -ne 1 -or $now.Count -ne 1) { throw "Missing or duplicate seed rule: $id" }
    if ($id -ceq 'INT-001') {
        # Decisions 0051/0052 append release and conversion requirements. None of
        # the i8_add inputs uses a conversion. Pin the entire reviewed text as well.
        $text = $now[0].requirement_markdown
        $hash = [Convert]::ToHexString([Security.Cryptography.SHA256]::HashData([Text.Encoding]::UTF8.GetBytes($text))).ToLowerInvariant()
        if (-not $text.StartsWith($old[0].requirement_markdown, [StringComparison]::Ordinal) -or
            $hash -cne '2c86d6bfa5e5ba67f593925e5ca67a8e49c5d00f7434b0405f2ec65ab4401594') {
            throw "Seed rule changed and requires a new case-aware review: $id"
        }
    } elseif ($old[0].requirement_markdown -cne $now[0].requirement_markdown) {
        throw "Seed rule changed and requires a new case-aware review: $id"
    }
}
if ($oldConfig.core_source_semantics -cne '0.3.2' -or $currentConfig.core_source_semantics -cne '0.3.4' -or
    $currentConfig.integer_arithmetic -cne 'checked' -or
    (@($oldConfig.PSObject.Properties.Name | Sort-Object) -join '|') -cne (@($currentConfig.PSObject.Properties.Name | Sort-Object) -join '|')) {
    throw 'Seed configuration migration is outside the reviewed 0048/0049 boundary.'
}
foreach ($property in $oldConfig.PSObject.Properties | Where-Object Name -CNE 'core_source_semantics') {
    if (($property.Value | ConvertTo-Json -Depth 10 -Compress) -cne ($currentConfig.($property.Name) | ConvertTo-Json -Depth 10 -Compress)) {
        throw "Seed configuration meaning changed: $($property.Name)"
    }
}
$checks++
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
    foreach ($field in @('specification_graph_hash', 'rule_set_hash', 'semantic_configuration_hash')) {
        $stale = Get-Content -Raw -LiteralPath $corpus | ConvertFrom-Json
        $stale.authority.$field = "sha256:$('0' * 64)"
        [IO.File]::WriteAllText($temporary, ($stale | ConvertTo-Json -Depth 20), [Text.UTF8Encoding]::new($false))
        $rejected = Invoke-Model $temporary
        if ($rejected.ExitCode -eq 0 -or -not $rejected.Stderr.Contains('Oracle corpus authority does not match')) {
            throw "Independent model accepted stale authority: $field"
        }
        $checks++
    }
    $rejected = Invoke-Model (Join-Path $repoRoot 'semantics/independent/fixtures/checked-i8-add-0047.json')
    if ($rejected.ExitCode -eq 0 -or -not $rejected.Stderr.Contains('Oracle corpus authority does not match')) {
        throw 'Independent model silently accepted the historical 0047 authority as current.'
    }
    $checks++
}
finally {
    if (Test-Path -LiteralPath $temporary) {
        Remove-Item -LiteralPath $temporary
    }
}

Write-Host "Independent semantics skeleton verified: $((Get-Content -Raw -LiteralPath $corpus | ConvertFrom-Json).cases.Count) cases, $checks checks."
