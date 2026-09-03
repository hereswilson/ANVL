$ErrorActionPreference = 'Stop'
$repoRoot = Split-Path -Parent (Split-Path -Parent $PSScriptRoot)
$testPath = Join-Path $PSScriptRoot 'test-contract.ps1'
if ((Get-FileHash -Algorithm SHA256 -LiteralPath $testPath).Hash.ToLowerInvariant() -cne '6b9282b33b2da373c9a9fe07e850b26b1b025ce949458ab2c462c19a366a7d10') {
    throw 'M2-001 fail-first corpus changed; retain its evidence and add a versioned test extension.'
}
. (Join-Path $PSScriptRoot 'test-identities.ps1')

# Schema-only is an actual comparison control, not a substitute for byte bindings.
foreach ($mutation in @('digest', 'pointer')) {
    $fixture = Fixture
    if ($mutation -ceq 'digest') { $fixture.manifest.bindings.source.sha256 = Digest (Bytes 'forged') }
    else { $fixture.manifest.pointer_width = 64 }
    $json = [Text.Encoding]::UTF8.GetString((Encode $fixture.manifest))
    if (-not (Test-Json -Json $json -SchemaFile (Join-Path $repoRoot 'spec/schemas/m2-artifact.schema.json'))) {
        throw "Schema-only comparison control is malformed: $mutation"
    }
    $rejected = $false
    try { $null = Check $fixture } catch { $rejected = $true }
    if (-not $rejected) { throw "Full checker failed comparison control: $mutation" }
}
$fixture = Fixture
$original = Check $fixture
$json = [Text.Encoding]::UTF8.GetString((Encode $fixture.manifest))
$spaced = Check $fixture (Bytes (" `n" + $json))
if ($original.artifact_hash -ceq $spaced.artifact_hash -or $spaced.execution_authorized) {
    throw 'Exact-byte artifact identity was replaced by semantic JSON identity.'
}
$reversed = [ordered]@{}
$keys = [string[]]@($fixture.blobs.Keys)
[array]::Reverse($keys)
foreach ($key in $keys) { $reversed[$key] = $fixture.blobs[$key] }
$fixture.blobs = $reversed
if ((Check $fixture).artifact_hash -cne $original.artifact_hash) { throw 'Input-map iteration order affected identity.' }
Write-Host 'Portable contract comparison verified: 4 schema-only and byte-identity controls.'
