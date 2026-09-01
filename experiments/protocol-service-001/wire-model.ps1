$ErrorActionPreference = "Stop"

function Json-Bytes([Collections.IDictionary]$value) {
    $json = $value | ConvertTo-Json -Compress -Depth 20
    [Text.Encoding]::UTF8.GetByteCount($json)
}

function Lsp-Frame-Bytes([int]$bodyBytes) {
    $header = "Content-Length: $bodyBytes`r`n`r`n"
    [Text.Encoding]::ASCII.GetByteCount($header) + $bodyBytes
}

function Request([string]$method, [Collections.IDictionary]$params, [int]$id) {
    [ordered]@{ jsonrpc="2.0"; id=$id; method=$method; params=$params }
}

$authority = "sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
$content = "sha256:bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"
$document = "anvl-memory://workspace/main.anvl"
$limits = [ordered]@{ max_nodes=512; max_bytes=65536; max_work=100000 }
$designs = [ordered]@{}

$lspBodies = [Collections.Generic.List[int]]::new()
$lspInitialize = [ordered]@{
    processId=$null
    capabilities=[ordered]@{}
    initializationOptions=[ordered]@{ anvlProtocol="0.3.2" }
}
$lspBodies.Add((Json-Bytes (Request "initialize" $lspInitialize 1)))
$didOpen = [ordered]@{
    jsonrpc="2.0"
    method="textDocument/didOpen"
    params=[ordered]@{
        textDocument=[ordered]@{ uri=$document; languageId="anvl"; version=1; text="fn main() -> i32 { 0 }" }
    }
}
$lspBodies.Add((Json-Bytes $didOpen))
for ($id = 2; $id -le 9; $id++) {
    $params = [ordered]@{ textDocument=[ordered]@{ uri=$document; version=1 }; limits=$limits }
    $lspBodies.Add((Json-Bytes (Request "anvl/analyze" $params $id)))
}
$designs.lsp_only = [ordered]@{ bodies=$lspBodies; framing="lsp"; handshakes=1; repeated_authority_fields=0; hidden_authority_facts=5; explicit_snapshot_hashes=0 }

$statefulBodies = [Collections.Generic.List[int]]::new()
$statefulInitialize = [ordered]@{ protocol="0.3.2"; authority=$authority; limits=$limits }
$statefulBodies.Add((Json-Bytes (Request "anvl/initialize" $statefulInitialize 1)))
$statefulOpen = [ordered]@{ session="s1"; document=$document; version=1; content="fn main() -> i32 { 0 }"; content_hash=$content }
$statefulBodies.Add((Json-Bytes (Request "anvl/document/open" $statefulOpen 2)))
for ($id = 3; $id -le 10; $id++) {
    $params = [ordered]@{ session="s1"; document=$document; version=1; limits=$limits }
    $statefulBodies.Add((Json-Bytes (Request "anvl/analyze" $params $id)))
}
$designs.stateful_anvl = [ordered]@{ bodies=$statefulBodies; framing="lsp"; handshakes=1; repeated_authority_fields=0; hidden_authority_facts=3; explicit_snapshot_hashes=1 }

$layeredBodies = [Collections.Generic.List[int]]::new()
$layeredInitialize = [ordered]@{
    processId=$null
    capabilities=[ordered]@{}
    initializationOptions=[ordered]@{
        anvl=[ordered]@{ protocol="0.3.2"; authority=$authority; limits=$limits }
    }
}
$layeredBodies.Add((Json-Bytes (Request "initialize" $layeredInitialize 1)))
$layeredBodies.Add((Json-Bytes $didOpen))
for ($id = 2; $id -le 9; $id++) {
    $params = [ordered]@{
        context=[ordered]@{ protocol="0.3.2"; authority=$authority }
        snapshot=[ordered]@{ document=$document; version=1; content_hash=$content }
        limits=$limits
    }
    $layeredBodies.Add((Json-Bytes (Request "anvl/analyze" $params $id)))
}
$designs.layered_snapshot = [ordered]@{ bodies=$layeredBodies; framing="lsp"; handshakes=1; repeated_authority_fields=8; hidden_authority_facts=0; explicit_snapshot_hashes=8 }

$mcpBodies = [Collections.Generic.List[int]]::new()
for ($id = 1; $id -le 10; $id++) {
    $arguments = if ($id -eq 1) {
        [ordered]@{ document=$document; version=1; content="fn main() -> i32 { 0 }"; content_hash=$content }
    } else {
        [ordered]@{
            context=[ordered]@{ protocol="0.3.2"; authority=$authority }
            snapshot=[ordered]@{ document=$document; version=1; content_hash=$content }
            limits=$limits
        }
    }
    $toolName = if ($id -eq 1) { "anvl_document_open" } else { "anvl_analyze" }
    $params = [ordered]@{
        name=$toolName
        arguments=$arguments
        _meta=[ordered]@{
            "io.modelcontextprotocol/protocolVersion"="2026-07-28"
            "io.modelcontextprotocol/clientInfo"=[ordered]@{ name="wire-model"; version="1" }
            "io.modelcontextprotocol/clientCapabilities"=[ordered]@{}
        }
    }
    $mcpBodies.Add((Json-Bytes (Request "tools/call" $params $id)))
}
$designs.mcp_stateless = [ordered]@{ bodies=$mcpBodies; framing="http_proxy"; handshakes=0; repeated_authority_fields=9; hidden_authority_facts=0; explicit_snapshot_hashes=10 }

$rows = @()
foreach ($property in $designs.GetEnumerator()) {
    $bodyTotal = [int](($property.Value.bodies | Measure-Object -Sum).Sum)
    $framedTotal = if ($property.Value.framing -ceq "lsp") {
        [int](($property.Value.bodies | ForEach-Object { Lsp-Frame-Bytes $_ } | Measure-Object -Sum).Sum)
    } else {
        $bodyTotal + (10 * 128)
    }
    $rows += [ordered]@{
        id=$property.Key
        messages=$property.Value.bodies.Count
        json_body_bytes=$bodyTotal
        framed_or_proxy_bytes=$framedTotal
        handshakes=$property.Value.handshakes
        repeated_authority_fields=$property.Value.repeated_authority_fields
        hidden_authority_facts=$property.Value.hidden_authority_facts
        explicit_snapshot_hashes=$property.Value.explicit_snapshot_hashes
    }
}

$orderedRows = @($rows | Sort-Object id)
$stateful = @($orderedRows | Where-Object id -CEQ "stateful_anvl")[0]
$layered = @($orderedRows | Where-Object id -CEQ "layered_snapshot")[0]
$overheadBasisPoints = [math]::Round((($layered.framed_or_proxy_bytes - $stateful.framed_or_proxy_bytes) * 10000.0) / $stateful.framed_or_proxy_bytes)

$result = [ordered]@{
    schema="anvl-protocol-service-wire-output/1"
    workload="one initialization-or-open plus eight analysis-equivalent calls; proxy model, not production benchmark"
    designs=$orderedRows
    layered_over_stateful_framed_overhead_basis_points=[int]$overheadBasisPoints
    dependency_comparison=[ordered]@{
        standard_library_framing=[ordered]@{ selected=$true; direct_dependencies=0; responsibility="bounded Content-Length headers, exact body reads, lifecycle, and stdio" }
        hand_written_json=[ordered]@{ selected=$false; missing_or_maintenance_sensitive_concerns=@("Unicode escapes", "number grammar and bounds", "duplicate names", "nesting", "trailing input", "typed decoding", "serialization", "fuzz history") }
        serde_json=[ordered]@{ selected=$true; direct_crates=@("serde", "serde_json"); boundary="strict typed structs, closed fields, ANVL pre-limits, locked transitive closure, no unbounded/raw/canonical-identity features" }
        lsp_or_async_framework=[ordered]@{ selected=$false; reason="larger lifecycle, type, async, and supply-chain surface than the supported local LSP subset requires" }
    }
    production_dependency_decision="standard_library_framing_plus_locked_serde_and_serde_json_after_owner_approved_fail_first_boundary"
    caveat="Byte counts compare representative compact JSON shapes and fixed framing proxies, not generated final schemas, network latency, parser CPU, or Protobuf binary output."
}

$result | ConvertTo-Json -Compress -Depth 10
