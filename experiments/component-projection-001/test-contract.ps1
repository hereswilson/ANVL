$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest
$repoRoot = Split-Path -Parent (Split-Path -Parent $PSScriptRoot)
. (Join-Path $repoRoot 'tools/portable-contract.ps1')
$componentChecker = Join-Path $repoRoot 'tools/component-contract.ps1'
if (Test-Path -LiteralPath $componentChecker) { . $componentChecker }

# Synthetic metadata only: these bytes are not executable Component evidence.
function Bytes([string]$Text) { ,([Text.Encoding]::UTF8.GetBytes($Text)) }
function Digest([byte[]]$Value) { 'sha256:' + [Convert]::ToHexString([Security.Cryptography.SHA256]::HashData($Value)).ToLowerInvariant() }
function Encode($Value) { Bytes (ConvertTo-Json -InputObject $Value -Depth 40 -Compress) }
$expectedGraph = Digest ([IO.File]::ReadAllBytes((Join-Path $repoRoot 'spec/spec-graph.json')))
$authority = Get-Content -Raw -LiteralPath (Join-Path $repoRoot 'spec/spec-graph.json') | ConvertFrom-Json
$expectedConfig = $authority.semantic_configuration_hash
$capability = 'anvl:test/trace@0.1.0'
$import = 'anvl:test/trace@0.1.0#echo'
$adapterId = 'anvl-component-adapter/0.1'
$enforcement = @('independent-validation', 'structural-limits', 'fuel', 'deadline', 'cancellation', 'revocation', 'trap-containment')
$ceilings = [ordered]@{
    component_bytes = 1048576; core_functions = 256; function_locals = 4096
    function_operators = 100000; control_depth = 64; operand_stack = 4096
    memory_pages = 2; core_instances = 4; tables = 0; handles = 0
    fuel = 1000000; deadline_ms = 1000; host_requests = 128; host_trace_bytes = 16384
}
function Fixture {
    $blobs = [ordered]@{}
    foreach ($role in @('source', 'semantic_graph', 'core_ssa', 'interface', 'dependency_lock', 'compiler_configuration', 'environment', 'debug', 'provenance', 'producer', 'semantic_core', 'wit', 'adapter')) {
        $blobs[$role] = Bytes "synthetic-metadata-test:$role"
    }
    $blobs.target = Encode ([ordered]@{
        schema = 'anvl-m2-component-target/0.1'; name = 'wasm32-component-sync-experimental'
        architecture = 'wasm32'; pointer_width = 32; endianness = 'little'; operating_system = 'none'
        environment = 'freestanding'; object_format = 'wasm-component'; core_version = '1.0'
        optional_features = @(); atomic_widths = @(); calling_convention = $adapterId; portability_tier = 'experimental'
    })
    $blobs.profile = Encode ([ordered]@{
        schema = 'anvl-m2-component-profile/0.1'; name = 'core0-component-scalar-test'
        edition = 'core0-2026'; projection = 'component'; capabilities = @($capability); imports = @($import)
        optional_features = @(); limits = $ceilings; required_enforcement = $enforcement
        component_adapter = $adapterId; wasi = $null; guest_memory_growth = $false; reentrant = $false; asynchronous = $false
    })
    $blobs.adapter_configuration = Encode ([ordered]@{
        schema = 'anvl-m2-component-adapter/0.1'; name = $adapterId
        canonical_abi_revision = '7c676115e93cd7d54c1732d95c54c6a3de7c5ae0'; canonical_abi_subset = 'synchronous-scalars-records-results/0.1'
        digest_word_order = 'little-endian-u64'; updates = 'parameter-order-on-normal-and-anvl-panic'
        wasm_tools = @{ version = '1.258.0'; sha256 = 'sha256:c04da4981b66aa92f56d71a5f033f86265273b42f27724fb5a3c3638306fe991' }
        wasmtime = @{ version = '48.0.1'; windows_sha256 = 'sha256:330d446f804341e3c3614c871b928ddb2813a37c37f78039ad10de87c16138c4'; linux_sha256 = 'sha256:5a61e28214e31c2a52154103407bae5265a36732b3af502609e5ffe19f249463' }
        wasi = $null
    })
    $blobs.payload = Bytes 'not executable wasm'
    $bindings = [ordered]@{}
    foreach ($role in $blobs.Keys) { $bindings[$role] = @{ sha256 = Digest $blobs[$role]; bytes = $blobs[$role].Length } }
    @{
        blobs = $blobs
        manifest = [ordered]@{
            schema = 'anvl-m2-component-artifact/0.1'; edition = 'core0-2026'; projection = 'component'
            specification_graph_hash = $expectedGraph; semantic_configuration_hash = $expectedConfig
            target = 'wasm32-component-sync-experimental'; profile = 'core0-component-scalar-test'; pointer_width = 32
            producer = @{ name = 'anvl-stage0'; version = '0.4.1' }; component_adapter = $adapterId
            capabilities = @($capability); imports = @($import); optional_features = @(); bindings = $bindings
            # Declared counts, not independently verified counts. The validator must later recompute them.
            resources = [ordered]@{ component_bytes = $blobs.payload.Length; core_functions = 3; function_locals = 2; function_operators = 16; control_depth = 2; operand_stack = 3; memory_pages = 1; core_instances = 2; tables = 0; handles = 0 }
            predecessor = $null; rollback = $null
        }
    }
}
function Bind($Fixture, [string]$Role, [byte[]]$Value) {
    $Fixture.blobs[$Role] = $Value
    $Fixture.manifest.bindings[$Role] = @{ sha256 = Digest $Value; bytes = $Value.Length }
}
function Edit($Fixture, [string]$Role, [scriptblock]$Mutation) {
    $value = [Text.Encoding]::UTF8.GetString($Fixture.blobs[$Role]) | ConvertFrom-Json -AsHashtable
    & $Mutation $value
    Bind $Fixture $Role (Encode $value)
}
function Check($Fixture, [byte[]]$Envelope = (Encode $Fixture.manifest)) {
    Test-AnvlComponentContract -Envelope $Envelope -Inputs $Fixture.blobs -ExpectedGraphHash $expectedGraph -ExpectedConfigurationHash $expectedConfig
}
$script:passed = 0
function Accept([string]$Name, [scriptblock]$Mutation = {}) {
    $fixture = Fixture
    & $Mutation $fixture
    $result = Check $fixture
    if ($result.execution_authorized -ne $false -or $result.resource_counts_verified -ne $false -or
        $result.status -cne 'metadata-bindings-valid' -or $result.artifact_hash -cne (Digest (Encode $fixture.manifest))) {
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
    } catch {
        if ($_.Exception.Message -notmatch $Reason) { throw "Wrong rejection for ${Name}: $_" }
        $script:passed++
        return
    }
    throw "Accepted negative control: $Name"
}

Accept 'bound Component metadata is not execution permission or structural validation'
Accept 'no-host profile' {
    param($f) $f.manifest.capabilities = @(); $f.manifest.imports = @()
    Edit $f 'profile' { param($p) $p.capabilities = @(); $p.imports = @(); $p.limits.host_requests = 0; $p.limits.host_trace_bytes = 0 }
}
Accept 'explicit lineage is not update authorization' { param($f) $f.manifest.predecessor = Digest (Bytes 'previous'); $f.manifest.rollback = Digest (Bytes 'rollback') }
Accept 'all recorded structural counts at approved ceilings' {
    param($f) foreach ($key in @($f.manifest.resources.Keys)) { $f.manifest.resources[$key] = $ceilings[$key] }
    Bind $f 'payload' ([byte[]]::new($ceilings.component_bytes))
}
Reject 'old envelope remains distinct' { param($f) $f.manifest.schema = 'anvl-m2-artifact/0.1' } 'schema'
Reject 'unsupported adapter version' { param($f) $f.manifest.component_adapter = 'anvl-component-adapter/0.2' } 'schema'
Reject 'ambient capability' { param($f) $f.manifest.capabilities = @('filesystem') } 'schema'
Reject 'ambient WASI import' { param($f) $f.manifest.imports = @('wasi:cli/run') } 'schema'
Reject 'duplicate capability' { param($f) $f.manifest.capabilities = @($capability, $capability) } 'schema'
Reject 'additional feature' { param($f) $f.manifest.optional_features = @('simd') } 'schema'
Reject 'unknown execution claim' { param($f) $f.manifest.safe_to_execute = $true } 'schema'
Reject 'missing Core binding' { param($f) $f.manifest.bindings.Remove('semantic_core') } 'schema'
Reject 'missing WIT bytes' { param($f) $f.blobs.Remove('wit') } 'input roles'
Reject 'unknown input role' { param($f) $f.blobs.extra = Bytes 'extra' } 'input roles'
Reject 'case-sensitive roles' { param($f) $f.blobs.WIT = $f.blobs.wit; $f.blobs.Remove('wit'); $f.blobs.Add('WIT', (Bytes 'changed')) } 'input roles'
foreach ($role in @('semantic_core', 'wit', 'adapter', 'adapter_configuration', 'payload', 'producer', 'dependency_lock')) {
    Reject "stale $role" { param($f) $f.blobs[$role] = Bytes 'changed' } 'binding'
}
Reject 'stale graph' { param($f) $f.manifest.specification_graph_hash = Digest (Bytes 'stale') } 'authority'
Reject 'stale configuration' { param($f) $f.manifest.semantic_configuration_hash = Digest (Bytes 'stale') } 'authority'
Reject 'forged byte count' { param($f) $f.manifest.bindings.wit.bytes++ } 'binding'
Reject 'malformed digest' { param($f) $f.manifest.bindings.wit.sha256 = $f.manifest.bindings.wit.sha256.ToUpperInvariant() } 'schema'
Reject 'unknown target identity' { param($f) $f.manifest.target = 'other' } 'identity'
Reject 'unknown profile identity' { param($f) $f.manifest.profile = 'other' } 'identity'
Reject '64-bit target' { param($f) Edit $f 'target' { param($t) $t.pointer_width = 64 } } 'schema'
Reject '64-bit artifact' { param($f) $f.manifest.pointer_width = 64 } 'schema'
Reject 'profile mismatched capability' { param($f) Edit $f 'profile' { param($p) $p.capabilities = @() } } 'capabilit'
Reject 'profile mismatched import' { param($f) Edit $f 'profile' { param($p) $p.imports = @() } } 'import'
Reject 'import without matching capability' {
    param($f) $f.manifest.capabilities = @(); Edit $f 'profile' { param($p) $p.capabilities = @() }
} 'capabilit'
Reject 'capability without its import' {
    param($f) $f.manifest.imports = @(); Edit $f 'profile' { param($p) $p.imports = @() }
} 'capabilit'
Reject 'host imports with no request budget' { param($f) Edit $f 'profile' { param($p) $p.limits.host_requests = 0 } } 'host budget'
Reject 'host imports with no trace budget' { param($f) Edit $f 'profile' { param($p) $p.limits.host_trace_bytes = 0 } } 'host budget'
foreach ($field in @($ceilings.Keys)) {
    Reject "over ceiling $field" { param($f) Edit $f 'profile' { param($p) $p.limits[$field] = $ceilings[$field] + 1 } } 'schema'
    Reject "missing ceiling $field" { param($f) Edit $f 'profile' { param($p) $null = $p.limits.Remove($field) } } 'schema'
}
foreach ($field in @('component_bytes', 'core_functions', 'function_locals', 'function_operators', 'control_depth', 'operand_stack', 'memory_pages', 'core_instances')) {
    Reject "counts exceed smaller $field bound" { param($f) Edit $f 'profile' { param($p) $p.limits[$field] = $f.manifest.resources[$field] - 1 } } 'resource limit'
    Reject "missing recorded $field count" { param($f) $f.manifest.resources.Remove($field) } 'schema'
}
Reject 'recorded Component bytes mismatch' { param($f) $f.manifest.resources.component_bytes++ } 'byte count'
Reject 'claimed nested table' { param($f) $f.manifest.resources.tables = 1 } 'schema'
Reject 'claimed resource handle' { param($f) $f.manifest.resources.handles = 1 } 'schema'
Reject 'guest memory growth' { param($f) Edit $f 'profile' { param($p) $p.guest_memory_growth = $true } } 'schema'
Reject 'reentry' { param($f) Edit $f 'profile' { param($p) $p.reentrant = $true } } 'schema'
Reject 'async' { param($f) Edit $f 'profile' { param($p) $p.asynchronous = $true } } 'schema'
Reject 'WASI package' { param($f) Edit $f 'profile' { param($p) $p.wasi = 'preview2' } } 'schema'
Reject 'missing required enforcement' { param($f) Edit $f 'profile' { param($p) $p.required_enforcement = @('fuel') } } 'schema'
Reject 'floating tool version' { param($f) Edit $f 'adapter_configuration' { param($a) $a.wasm_tools.version = 'latest' } } 'schema'
Reject 'wrong encoder binary' { param($f) Edit $f 'adapter_configuration' { param($a) $a.wasm_tools.sha256 = Digest (Bytes 'other') } } 'schema'
Reject 'wrong runtime version' { param($f) Edit $f 'adapter_configuration' { param($a) $a.wasmtime.version = '49.0.0' } } 'schema'
Reject 'wrong canonical subset' { param($f) Edit $f 'adapter_configuration' { param($a) $a.canonical_abi_subset = 'all' } } 'schema'
Reject 'wrong copyback order' { param($f) Edit $f 'adapter_configuration' { param($a) $a.updates = 'success-only' } } 'schema'
Reject 'wrong digest word order' { param($f) Edit $f 'adapter_configuration' { param($a) $a.digest_word_order = 'big-endian' } } 'schema'
Reject 'unpaired lineage' { param($f) $f.manifest.predecessor = Digest (Bytes 'prior') } 'lineage'
Reject 'oversize local input' { param($f) Bind $f 'wit' ([byte[]]::new(4194305)) } 'input byte limit'
Reject 'aggregate input bound' { param($f) foreach ($r in @('source', 'semantic_graph', 'core_ssa', 'interface', 'debug')) { Bind $f $r ([byte[]]::new(4194304)) } } 'total input byte limit'
Reject 'oversize envelope' { param($f) ,(Bytes (' ' * 65537)) } 'metadata byte limit'
Reject 'duplicate member' { param($f) ,(Bytes '{"schema":"a","schema":"b"}') } 'duplicate'
Reject 'escaped duplicate member' { param($f) ,(Bytes '{"schema":"a","\u0073chema":"b"}') } 'duplicate'
Reject 'nested duplicate member' { param($f) Bind $f 'adapter_configuration' (Bytes '{"a":{"b":1,"b":2}}') } 'duplicate'
Reject 'invalid UTF8' { param($f) ,([byte[]]@(0xff)) } 'UTF-8'
Reject 'BOM' { param($f) ,([byte[]](@(239, 187, 191) + (Encode $f.manifest))) } 'BOM'
Reject 'unpaired UTF16 surrogate' { param($f) ,(Bytes '{"x":"\uD800"}') } 'JSON'
Reject 'overdeep metadata' { param($f) ,(Bytes (('[' * 33) + '0' + (']' * 33))) } 'JSON'
$fixture = Fixture
$before = Digest (Encode $fixture.manifest)
$first = Check $fixture
$second = Check $fixture
if ((Encode $first | Join-String -Separator ',') -cne (Encode $second | Join-String -Separator ',') -or $before -cne (Digest (Encode $fixture.manifest))) { throw 'Non-deterministic or mutating metadata checker.' }
$script:passed++
# This exact new manifest must still be rejected by the unchanged restricted contract.
try { $null = Test-AnvlPortableContract -Envelope (Encode $fixture.manifest) -Inputs $fixture.blobs -ExpectedGraphHash $expectedGraph -ExpectedConfigurationHash $expectedConfig }
catch { if ($_.Exception.Message -notmatch 'schema') { throw }; $script:passed++; Write-Output "PASS: $script:passed Component metadata cases; no execution or structural-validation claim."; exit 0 }
throw 'Old restricted contract accepted a Component artifact.'
