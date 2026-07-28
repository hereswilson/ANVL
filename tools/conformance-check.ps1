$ErrorActionPreference = "Stop"
$repoRoot = Split-Path -Parent $PSScriptRoot
$graphPath = Join-Path $repoRoot "spec/spec-graph.json"
$rulesPath = Join-Path $repoRoot "spec/rules.json"
$obligationsPath = Join-Path $repoRoot "spec/rule-obligations.json"
$caseIndexPath = Join-Path $repoRoot "conformance/cases/index.json"
$implementationPath = Join-Path $repoRoot "conformance/implementations/stage0.json"
$caseSchema = Join-Path $repoRoot "spec/schemas/conformance-case-index.schema.json"
$implementationSchema = Join-Path $repoRoot "spec/schemas/conformance-implementation.schema.json"

if (-not (Test-Json -LiteralPath $caseIndexPath -SchemaFile $caseSchema) -or
    -not (Test-Json -LiteralPath $implementationPath -SchemaFile $implementationSchema)) {
    throw "Conformance manifest schema validation failed."
}

$graph = Get-Content -Raw -LiteralPath $graphPath | ConvertFrom-Json
$rules = (Get-Content -Raw -LiteralPath $rulesPath | ConvertFrom-Json).rules
$obligations = (Get-Content -Raw -LiteralPath $obligationsPath | ConvertFrom-Json).obligations
$caseIndex = Get-Content -Raw -LiteralPath $caseIndexPath | ConvertFrom-Json
$implementation = Get-Content -Raw -LiteralPath $implementationPath | ConvertFrom-Json
$graphHash = "sha256:$((Get-FileHash -Algorithm SHA256 -LiteralPath $graphPath).Hash.ToLowerInvariant())"

foreach ($record in @($caseIndex, $implementation)) {
    if ($record.authority.specification_graph_hash -cne $graphHash -or
        $record.authority.rule_set_hash -cne $graph.rule_set_hash -or
        $record.authority.semantic_configuration_hash -cne $graph.semantic_configuration_hash) {
        throw "Conformance record authority does not match the specification graph."
    }
}

$ruleIds = [Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)
$rules.id | ForEach-Object { $null = $ruleIds.Add($_) }
$obligationById = @{}
foreach ($obligation in $obligations) {
    $obligationById[$obligation.id] = $obligation
}

$caseById = @{}
$caseRoot = [IO.Path]::GetFullPath((Join-Path $repoRoot "conformance/cases")) + [IO.Path]::DirectorySeparatorChar
foreach ($case in $caseIndex.cases) {
    if ($caseById.ContainsKey($case.id)) {
        throw "Duplicate conformance case id: $($case.id)"
    }
    $casePath = [IO.Path]::GetFullPath((Join-Path $repoRoot $case.path))
    if (-not $casePath.StartsWith($caseRoot, [StringComparison]::OrdinalIgnoreCase) -or
        -not (Test-Path -LiteralPath $casePath -PathType Leaf)) {
        throw "Missing or out-of-root conformance case: $($case.path)"
    }
    foreach ($ruleId in $case.rules) {
        if (-not $ruleIds.Contains($ruleId)) {
            throw "Conformance case $($case.id) names unknown rule $ruleId."
        }
    }
    $caseById[$case.id] = $case
}

$claimed = [Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)
foreach ($claim in $implementation.claims) {
    if (-not $obligationById.ContainsKey($claim.obligation_id) -or -not $claimed.Add($claim.obligation_id)) {
        throw "Unknown or duplicate obligation claim: $($claim.obligation_id)"
    }
    $ruleId = $obligationById[$claim.obligation_id].rule_id
    foreach ($caseId in $claim.case_ids) {
        if (-not $caseById.ContainsKey($caseId) -or $ruleId -notin $caseById[$caseId].rules) {
            throw "Claim $($claim.obligation_id) has missing or unrelated case $caseId."
        }
    }
}

Write-Host "Stage-0 conformance manifest verified: $($claimed.Count)/$($obligations.Count) obligation claims, $($caseById.Count) cases."
