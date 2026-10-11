$ErrorActionPreference = "Stop"
# Preserve and check the frozen v1 model first; reuse its independent framing,
# not Rust output. Decision 0047 appends empty shape for this non-nominal const.
. (Join-Path $PSScriptRoot "semantic-identity-model.ps1") | Out-Null
$memberV2 = Join-Bytes @($member, (Field 0x59 ([byte[]]@())))
$componentV2 = Hash (Join-Bytes @(
    (Header "recursive-component-v2"),
    (Field 0x58 (Join-Bytes @((U32 1), (Field 0 $memberV2))))
))
$definitionV2 = Hash (Join-Bytes @(
    (Header "definition-v2"),
    (Field 0x60 (Descriptor "recursive-component-v2" $componentV2)),
    (Field 0x61 (U32 0)),
    (Field 0x62 (Bytes $symbol))
))
$actualV2 = [ordered]@{
    schema = "anvl-independent-semantic-identity/2"
    node = $node
    component = $componentV2
    definition = $definitionV2
}
$expectedV2 = Get-Content -Raw -LiteralPath (Join-Path $PSScriptRoot "fixtures/semantic-identity-v2.expected.json") | ConvertFrom-Json
foreach ($name in @("schema", "node", "component", "definition")) {
    if ($actualV2[$name] -cne $expectedV2.$name) { throw "Independent v2 semantic identity mismatch: $name" }
}
$actualV2 | ConvertTo-Json -Compress
