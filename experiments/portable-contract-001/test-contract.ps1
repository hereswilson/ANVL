$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest
$repoRoot = Split-Path -Parent (Split-Path -Parent $PSScriptRoot)
$checker = Join-Path $repoRoot 'tools/portable-contract.ps1'
if (-not (Test-Path -LiteralPath $checker -PathType Leaf)) {
    throw 'RED: the M2 portable metadata contract checker does not exist.'
}
. $checker

# Synthetic records deliberately do not assert SSA verification or Wasm validity.
function Bytes([string]$Text) { ,([Text.Encoding]::UTF8.GetBytes($Text)) }
function Digest([byte[]]$Bytes) { 'sha256:' + [Convert]::ToHexString([Security.Cryptography.SHA256]::HashData($Bytes)).ToLowerInvariant() }
function Encode($Value) { Bytes (ConvertTo-Json -InputObject $Value -Depth 40 -Compress) }
$authority = Get-Content -Raw -LiteralPath (Join-Path $repoRoot 'spec/spec-graph.json') | ConvertFrom-Json
$expectedGraph = Digest ([IO.File]::ReadAllBytes((Join-Path $repoRoot 'spec/spec-graph.json')))
$expectedConfig = $authority.semantic_configuration_hash
function Fixture {
    $blobs = [ordered]@{}
    foreach ($role in @('source', 'semantic_graph', 'core_ssa', 'interface', 'dependency_lock', 'compiler_configuration', 'environment', 'debug', 'provenance', 'producer')) {
        $blobs[$role] = Bytes "synthetic-metadata-test:$role"
    }
    $blobs.target = [IO.File]::ReadAllBytes((Join-Path $repoRoot 'examples/m2-core.target.json'))
    $blobs.profile = [IO.File]::ReadAllBytes((Join-Path $repoRoot 'examples/m2-core.profile.json'))
    $blobs.payload = [byte[]]@(0, 97, 115, 109, 1, 0, 0, 0)
    $bindings = [ordered]@{}
    foreach ($role in $blobs.Keys) { $bindings[$role] = @{ sha256 = Digest $blobs[$role]; bytes = $blobs[$role].Length } }
    @{
        blobs = $blobs
        manifest = @{
            schema = 'anvl-m2-artifact/0.1'; edition = 'core0-2026'; projection = 'restricted-core'
            specification_graph_hash = $expectedGraph; semantic_configuration_hash = $expectedConfig
            target = 'wasm32-core1-experimental'; profile = 'core0-wasm-no-capabilities'; pointer_width = 32
            producer = @{ name = 'anvl-stage0'; version = '0.4.1' }
            capabilities = @(); imports = @(); optional_features = @(); bindings = $bindings
            predecessor = $null; rollback = $null
        }
    }
}
function Bind($Fixture, [string]$Role, [byte[]]$Value) {
    $Fixture.blobs[$Role] = $Value
    $Fixture.manifest.bindings[$Role] = @{ sha256 = Digest $Value; bytes = $Value.Length }
}
function Check($Fixture, [byte[]]$Envelope = (Encode $Fixture.manifest)) {
    Test-AnvlPortableContract -Envelope $Envelope -Inputs $Fixture.blobs -ExpectedGraphHash $expectedGraph -ExpectedConfigurationHash $expectedConfig
}
$script:passed = 0
function Accept([string]$Name, [scriptblock]$Mutation = {}) {
    $fixture = Fixture
    & $Mutation $fixture
    $result = Check $fixture
    if ($result.execution_authorized -ne $false -or $result.status -cne 'metadata-bindings-valid' -or $result.artifact_hash -cne (Digest (Encode $fixture.manifest))) {
        throw "Invalid metadata-only result: $Name"
    }
    $script:passed++
}
function Reject([string]$Name, [scriptblock]$Mutation, [string]$Reason) {
    $fixture = Fixture
    $override = & $Mutation $fixture
    try {
        if ($null -eq $override) { $null = Check $fixture }
        else { $null = Check $fixture ([byte[]]$override) }
    }
    catch {
        if ($_.Exception.Message -notmatch $Reason) { throw "Wrong rejection for ${Name}: $_" }
        $script:passed++
        return
    }
    throw "Accepted negative control: $Name"
}
function EditProfile($Fixture, [scriptblock]$Edit) {
    $profile = [Text.Encoding]::UTF8.GetString($Fixture.blobs.profile) | ConvertFrom-Json -AsHashtable
    & $Edit $profile
    Bind $Fixture 'profile' (Encode $profile)
}

Accept 'minimal metadata'
Accept 'metadata is not byte validation' { param($f) Bind $f 'payload' (Bytes 'not even Wasm') }
Accept 'metadata is not provenance authentication' { param($f) Bind $f 'provenance' (Bytes 'untrusted assertion') }
Accept 'explicit predecessor/rollback identities, no update authority' {
    param($f) $f.manifest.predecessor = Digest (Bytes 'prior'); $f.manifest.rollback = Digest (Bytes 'rollback')
}
Reject 'unsupported envelope version' { param($f) $f.manifest.schema = 'anvl-m2-artifact/99' } 'schema'
Reject 'unknown field' { param($f) $f.manifest.safe_to_execute = $true } 'schema'
Reject 'missing source' { param($f) $f.manifest.bindings.Remove('source') } 'schema'
Reject 'unknown content role' { param($f) $f.blobs.extra = Bytes 'extra' } 'input roles'
Reject 'missing content' { param($f) $f.blobs.Remove('source') } 'input roles'
Reject 'tampered source' { param($f) $f.blobs.source = Bytes 'tampered' } 'binding'
Reject 'truncated payload' { param($f) $f.blobs.payload = [byte[]]@(0) } 'binding'
Reject 'forged size' { param($f) $f.manifest.bindings.payload.bytes++ } 'binding'
Reject 'upper-case digest' { param($f) $f.manifest.bindings.source.sha256 = $f.manifest.bindings.source.sha256.ToUpperInvariant() } 'schema'
Reject 'stale graph' { param($f) $f.manifest.specification_graph_hash = Digest (Bytes 'stale') } 'authority'
Reject 'stale configuration' { param($f) $f.manifest.semantic_configuration_hash = Digest (Bytes 'stale') } 'authority'
Reject '64-bit lowering' { param($f) $f.manifest.pointer_width = 64 } 'target pointer width'
Reject 'ambient capability' { param($f) $f.manifest.capabilities = @('filesystem') } 'schema'
Reject 'ambient import' { param($f) $f.manifest.imports = @('wasi:cli/run') } 'schema'
Reject 'SIMD extension' { param($f) $f.manifest.optional_features = @('simd') } 'schema'
Reject 'component not implemented' { param($f) $f.manifest.projection = 'component' } 'schema'
Reject 'unrecognized target name' { param($f) $f.manifest.target = 'different' } 'descriptor identity'
Reject 'unrecognized profile name' { param($f) $f.manifest.profile = 'different' } 'descriptor identity'
Reject 'floating producer' { param($f) $f.manifest.producer.version = 'latest' } 'schema'
Reject 'producer version range' { param($f) $f.manifest.producer.version = '^0.4.1' } 'schema'
Reject 'unpaired lineage' { param($f) $f.manifest.predecessor = Digest (Bytes 'prior') } 'lineage'
Reject 'invalid target' { param($f) Bind $f 'target' (Bytes '{"schema":"invalid"}') } 'schema'
Reject '64-bit target' {
    param($f) $t = [Text.Encoding]::UTF8.GetString($f.blobs.target) | ConvertFrom-Json -AsHashtable
    $t.pointer_width = 64; Bind $f 'target' (Encode $t)
} 'schema'
foreach ($field in @('module_bytes', 'fuel', 'deadline_ms', 'instances')) {
    Reject "zero $field" { param($f) EditProfile $f { param($p) $p.limits[$field] = 0 } } 'schema'
}
Reject 'missing memory bound' { param($f) EditProfile $f { param($p) $null = $p.limits.Remove('memory_pages') } } 'schema'
Reject 'missing cancellation enforcement' { param($f) EditProfile $f { param($p) $p.required_enforcement = @('fuel') } } 'schema'
Reject 'payload exceeds profile bound' { param($f) EditProfile $f { param($p) $p.limits.module_bytes = 1 } } 'module byte limit'
Reject 'oversize input' { param($f) Bind $f 'source' ([byte[]]::new(4194305)) } 'input byte limit'
Reject 'aggregate input limit' {
    param($f) foreach ($r in @('source', 'semantic_graph', 'core_ssa', 'interface', 'debug')) { Bind $f $r ([byte[]]::new(4194304)) }
} 'total input byte limit'
Reject 'oversize envelope' { param($f) ,(Bytes (' ' * 65537)) } 'metadata byte limit'
Reject 'duplicate key' { param($f) ,(Bytes '{"schema":"x","schema":"y"}') } 'duplicate'
Reject 'escaped duplicate key' { param($f) ,(Bytes '{"schema":"x","\u0073chema":"y"}') } 'duplicate'
Reject 'nested duplicate key' { param($f) ,(Bytes '{"x":{"a":1,"a":2}}') } 'duplicate'
Reject 'invalid UTF-8' { param($f) ,([byte[]]@(0xff)) } 'UTF-8'
Reject 'BOM' { param($f) ,([byte[]](@(239, 187, 191) + (Encode $f.manifest))) } 'BOM'
Reject 'unpaired surrogate' { param($f) ,(Bytes '{"x":"\uD800"}') } 'JSON'
Reject 'trailing comma' { param($f) ,(Bytes '{"x":1,}') } 'JSON'
Reject 'comment' { param($f) ,(Bytes '{/* nope */"x":1}') } 'JSON'
Reject 'deep metadata' { param($f) ,(Bytes (('[' * 33) + '0' + (']' * 33))) } 'JSON'
Reject 'malformed bound target' { param($f) Bind $f 'target' (Bytes '{"name":"x","name":"y"}') } 'duplicate'
Reject 'oversize bound profile' { param($f) Bind $f 'profile' (Bytes (' ' * 65537)) } 'metadata byte limit'

$fixture = Fixture
$before = Digest (Encode $fixture.manifest)
$first = Check $fixture
$second = Check $fixture
if (($first | ConvertTo-Json -Compress) -cne ($second | ConvertTo-Json -Compress) -or $before -cne (Digest (Encode $fixture.manifest))) {
    throw 'Nondeterministic replay or mutated caller input.'
}
$script:passed++
Write-Host "Portable contract verified: $script:passed cases; metadata integrity only; execution unauthorized."
