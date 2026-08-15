$ErrorActionPreference = "Stop"
$experimentRoot = $PSScriptRoot
$manifestPath = Join-Path $experimentRoot "manifest.json"
$holdoutsPath = Join-Path $experimentRoot "holdouts.json"
$proxiesPath = Join-Path $experimentRoot "source-proxies.json"
$resultsPath = Join-Path $experimentRoot "results.json"

function Get-Sha256([byte[]]$Bytes) {
    $algorithm = [Security.Cryptography.SHA256]::Create()
    try {
        return [Convert]::ToHexString($algorithm.ComputeHash($Bytes)).ToLowerInvariant()
    }
    finally {
        $algorithm.Dispose()
    }
}

function Get-FileSha256([string]$Path) {
    return (Get-FileHash -LiteralPath $Path -Algorithm SHA256).Hash.ToLowerInvariant()
}

$proxies = Get-Content -Raw -LiteralPath $proxiesPath | ConvertFrom-Json
$results = Get-Content -Raw -LiteralPath $resultsPath | ConvertFrom-Json
$manifestHash = Get-FileSha256 $manifestPath
$holdoutsHash = Get-FileSha256 $holdoutsPath

if ($results.input_hashes.manifest -cne "sha256:$manifestHash") {
    throw "The recorded manifest hash is stale."
}
if ($results.input_hashes.holdouts -cne "sha256:$holdoutsHash") {
    throw "The recorded holdout hash is stale."
}

$rows = @(
    $proxies.cases | ForEach-Object {
        [ordered]@{
            scenario = $_.scenario
            candidate = $_.candidate
            utf8_bytes = [Text.Encoding]::UTF8.GetByteCount($_.source)
            tokens = [regex]::Matches($_.source, '[A-Za-z_][A-Za-z0-9_]*|::|->|[^\s]').Count
            origin_visible_sites = $_.origin_visible_at_use_site
            external_sites = $_.external_reference_sites
        }
    }
)

$actualJson = $rows | ConvertTo-Json -Compress -Depth 10
$expectedJson = $results.static_proxy.rows | ConvertTo-Json -Compress -Depth 10
if ($actualJson -cne $expectedJson) {
    throw "The recorded static proxy rows are stale."
}

$staticHash = Get-Sha256 ([Text.Encoding]::UTF8.GetBytes($actualJson))
if ($results.static_proxy.output_hash -cne "sha256:$staticHash") {
    throw "The recorded static proxy output hash is stale."
}

Write-Host "module-system-001 verified: manifest sha256:$manifestHash, holdouts sha256:$holdoutsHash, $($rows.Count) static rows sha256:$staticHash."
