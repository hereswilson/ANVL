$ErrorActionPreference = "Stop"
$repoRoot = Split-Path -Parent $PSScriptRoot
$schema = Join-Path $repoRoot "spec/schemas/semantic-graph.schema.json"
$temporary = Join-Path ([IO.Path]::GetTempPath()) "anvl-semantic-$([Guid]::NewGuid().ToString('N')).json"

try {
    $json = & cargo run --quiet --manifest-path (Join-Path $repoRoot "Cargo.toml") -p anvl-semantic --bin anvl-semantic-inspect
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
    [IO.File]::WriteAllText($temporary, ($json | Out-String).Trim() + "`n", [Text.UTF8Encoding]::new($false))
    if (-not (Test-Json -LiteralPath $temporary -SchemaFile $schema)) {
        throw "Representative semantic graph does not satisfy the generated fail-closed schema."
    }
    $representative = Get-Content -Raw -LiteralPath $temporary | ConvertFrom-Json
    $expected = & (Join-Path $repoRoot "semantics/independent/semantic-identity-v2-model.ps1") | ConvertFrom-Json
    if ($representative.nodes[0].content_hash.digest -cne $expected.node -or
        $representative.definitions[0].component.digest -cne $expected.component -or
        $representative.definitions[0].subject.digest -cne $expected.definition) {
        throw "Rust semantic identity disagrees with the independent v2 vector (historical v1 checked separately)."
    }

    foreach ($slot in @("subject", "component")) {
        foreach ($domain in @("definition-v1", "recursive-component-v1", "node-v1", "unknown-v3")) {
            $downgrade = $representative | ConvertTo-Json -Depth 100 | ConvertFrom-Json
            $downgrade.definitions[0].$slot.domain = $domain
            if (Test-Json -Json ($downgrade | ConvertTo-Json -Depth 100 -Compress) -SchemaFile $schema -ErrorAction SilentlyContinue) {
                throw "Current graph accepted invalid $slot domain $domain."
            }
        }
    }
    $digestSchema = Join-Path $repoRoot "spec/schemas/semantic-digest.schema.json"
    foreach ($domain in @("definition-v1", "recursive-component-v1", "definition-v2", "recursive-component-v2")) {
        $descriptor = $representative.definitions[0].subject | ConvertTo-Json | ConvertFrom-Json
        $descriptor.domain = $domain
        if (-not (Test-Json -Json ($descriptor | ConvertTo-Json -Compress) -SchemaFile $digestSchema)) {
            throw "Generic digest decoder rejected recognized domain $domain."
        }
    }

    $mutated = Get-Content -Raw -LiteralPath $temporary | ConvertFrom-Json
    $mutated | Add-Member -NotePropertyName "unknown_authority" -NotePropertyValue $true
    [IO.File]::WriteAllText($temporary, ($mutated | ConvertTo-Json -Depth 100 -Compress) + "`n", [Text.UTF8Encoding]::new($false))
    if (Test-Json -LiteralPath $temporary -SchemaFile $schema -ErrorAction SilentlyContinue) {
        throw "Semantic graph schema accepted an unknown authority field."
    }

    $interfaceSchema = Join-Path $repoRoot "spec/schemas/semantic-interface.schema.json"
    $interfaceJson = & cargo run --quiet --manifest-path (Join-Path $repoRoot "Cargo.toml") -p anvl-semantic --bin anvl-semantic-interface-inspect
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
    [IO.File]::WriteAllText($temporary, ($interfaceJson | Out-String).Trim() + "`n", [Text.UTF8Encoding]::new($false))
    if (-not (Test-Json -LiteralPath $temporary -SchemaFile $interfaceSchema)) {
        throw "Representative source interface does not satisfy the generated fail-closed schema."
    }
    $mutatedInterface = Get-Content -Raw -LiteralPath $temporary | ConvertFrom-Json
    $mutatedInterface.entries[0] | Add-Member -NotePropertyName "implementation" -NotePropertyValue "private"
    [IO.File]::WriteAllText($temporary, ($mutatedInterface | ConvertTo-Json -Depth 100 -Compress) + "`n", [Text.UTF8Encoding]::new($false))
    if (Test-Json -LiteralPath $temporary -SchemaFile $interfaceSchema -ErrorAction SilentlyContinue) {
        throw "Semantic interface schema accepted a private or unknown field."
    }
    Write-Host "Semantic graph and interface schemas verified; unknown-field mutations rejected."
}
finally {
    if (Test-Path -LiteralPath $temporary) {
        [IO.File]::Delete($temporary)
    }
}
