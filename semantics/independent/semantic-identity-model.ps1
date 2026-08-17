$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
$expectedPath = Join-Path $PSScriptRoot "fixtures/semantic-identity.expected.json"

function Bytes([string]$Text) {
    return ,([Text.Encoding]::UTF8.GetBytes($Text))
}

function U32([uint32]$Value) {
    return ,([byte[]]@(
        [byte](($Value -shr 24) -band 0xff),
        [byte](($Value -shr 16) -band 0xff),
        [byte](($Value -shr 8) -band 0xff),
        [byte]($Value -band 0xff)
    ))
}

function Join-Bytes([object[]]$Parts) {
    $output = [Collections.Generic.List[byte]]::new()
    foreach ($part in $Parts) {
        $output.AddRange([byte[]]$part)
    }
    return ,($output.ToArray())
}

function Field([byte]$Tag, [byte[]]$Value) {
    return ,(Join-Bytes @([byte[]]@($Tag), (U32 $Value.Length), $Value))
}

function List-Field([byte]$Tag, [object[]]$Values) {
    $payload = [Collections.Generic.List[byte]]::new()
    $payload.AddRange((U32 $Values.Count))
    foreach ($value in $Values) {
        $payload.AddRange((Field 0 ([byte[]]$value)))
    }
    return ,(Field $Tag $payload.ToArray())
}

function Descriptor([string]$Domain, [string]$Digest) {
    $parts = [Collections.Generic.List[byte]]::new()
    foreach ($field in @("anvl-digest/1", $Domain, "sha256", $Digest)) {
        $value = Bytes $field
        $parts.AddRange((U32 $value.Length))
        $parts.AddRange($value)
    }
    return ,($parts.ToArray())
}

function Header([string]$Domain) {
    $rule = Descriptor "anvl-rule-set-v1" ("1" * 64)
    $config = Descriptor "anvl-semantic-configuration-v1" ("2" * 64)
    return ,(Join-Bytes @(
        (Field 1 (Bytes "anvl-semantic-hash/1")),
        (Field 2 (Bytes $Domain)),
        (Field 3 (Bytes "core0-2026")),
        (Field 4 (Bytes "anvl-semantic/1")),
        (Field 5 $rule),
        (Field 6 $config)
    ))
}

function Hash([byte[]]$Value) {
    [Convert]::ToHexString([Security.Cryptography.SHA256]::HashData($Value)).ToLowerInvariant()
}

$symbol = "s:sha256:$('a' * 64)"
$nodeTranscript = Join-Bytes @(
    (Header "node-v1"),
    (Field 0x40 (Bytes "literal")),
    (Field 0x41 (Join-Bytes @(
        (Field 0x01 (Bytes "primitive")),
        (Field 0x02 (Bytes "u8"))
    ))),
    (Field 0x42 (U32 0)),
    (Field 0x43 (Bytes "value")),
    (Field 0x44 (Bytes "none")),
    (Field 0x45 (Bytes "")),
    (Field 0x4a (Join-Bytes @(
        (Field 0x01 ([byte[]]@(0))),
        (Field 0x02 ([byte[]]@(0, 8))),
        (Field 0x03 ([byte[]]@())),
        (Field 0x04 ([byte[]]@(1)))
    ))),
    (Field 0x48 (U32 0))
)
$node = Hash $nodeTranscript

$member = Join-Bytes @(
    (Field 0x50 (Bytes $symbol)),
    (Field 0x51 (Bytes "const")),
    (Field 0x52 ([byte[]]@())),
    (Field 0x53 (Descriptor "node-v1" $node)),
    (Field 0x57 (U32 0))
)
$componentTranscript = Join-Bytes @(
    (Header "recursive-component-v1"),
    (Field 0x58 (Join-Bytes @((U32 1), (Field 0 $member))))
)
$component = Hash $componentTranscript

$definitionTranscript = Join-Bytes @(
    (Header "definition-v1"),
    (Field 0x60 (Descriptor "recursive-component-v1" $component)),
    (Field 0x61 (U32 0)),
    (Field 0x62 (Bytes $symbol))
)
$definition = Hash $definitionTranscript

$actual = [ordered]@{
    schema = "anvl-independent-semantic-identity/1"
    node = $node
    component = $component
    definition = $definition
}
$expected = Get-Content -Raw -LiteralPath $expectedPath | ConvertFrom-Json
foreach ($name in @("schema", "node", "component", "definition")) {
    if ($actual[$name] -cne $expected.$name) {
        throw "Independent semantic identity mismatch: $name (actual $($actual[$name]), expected $($expected.$name))"
    }
}
$actual | ConvertTo-Json -Compress
