[CmdletBinding()]
param(
    [Parameter(Mandatory)]
    [string]$CorpusPath,

    [Parameter(Mandatory)]
    [string]$AuthorityGraphPath
)

$ErrorActionPreference = "Stop"
$corpusPath = (Resolve-Path -LiteralPath $CorpusPath).Path
$graphPath = (Resolve-Path -LiteralPath $AuthorityGraphPath).Path
$specRoot = Split-Path -Parent $graphPath

if (-not (Test-Json -LiteralPath $graphPath -SchemaFile (Join-Path $specRoot "schemas/spec-graph.schema.json"))) {
    throw "Authority graph failed schema validation."
}
if (-not (Test-Json -LiteralPath $corpusPath -SchemaFile (Join-Path $specRoot "schemas/oracle-corpus.schema.json"))) {
    throw "Oracle corpus failed schema validation."
}

$graph = Get-Content -Raw -LiteralPath $graphPath | ConvertFrom-Json
$corpus = Get-Content -Raw -LiteralPath $corpusPath | ConvertFrom-Json
$graphHash = "sha256:$((Get-FileHash -Algorithm SHA256 -LiteralPath $graphPath).Hash.ToLowerInvariant())"
if ($corpus.authority.specification_graph_hash -cne $graphHash -or
    $corpus.authority.rule_set_hash -cne $graph.rule_set_hash -or
    $corpus.authority.semantic_configuration_hash -cne $graph.semantic_configuration_hash) {
    throw "Oracle corpus authority does not match the supplied specification graph."
}

$ids = [Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)
$results = [Collections.Generic.List[object]]::new()
foreach ($case in $corpus.cases) {
    if (-not $ids.Add($case.id)) {
        throw "Duplicate oracle case id: $($case.id)"
    }

    $sum = [int]$case.lhs + [int]$case.rhs
    if ($sum -lt -128 -or $sum -gt 127) {
        $results.Add([ordered]@{ id = $case.id; outcome = "panic"; value = $null; panic_code = "Overflow" })
    }
    else {
        $results.Add([ordered]@{ id = $case.id; outcome = "value"; value = $sum; panic_code = $null })
    }
}

$output = [ordered]@{
    schema = "anvl-oracle-result/0.4.1"
    model = $corpus.model
    authority = [ordered]@{
        specification_graph_hash = $graphHash
        rule_set_hash = $graph.rule_set_hash
        semantic_configuration_hash = $graph.semantic_configuration_hash
    }
    results = $results
} | ConvertTo-Json -Compress -Depth 20

[Console]::OutputEncoding = [Text.UTF8Encoding]::new($false)
[Console]::Out.Write($output + "`n")
