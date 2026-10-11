[CmdletBinding()]
param([switch]$SkipRust)

$ErrorActionPreference = "Stop"
$repoRoot = Split-Path -Parent $PSScriptRoot

function Assert([bool]$Condition, [string]$Message) {
    if (-not $Condition) { throw $Message }
}

function Assert-FailClosed([object]$Node, [string]$Path) {
    if ($Node.type -eq "object") {
        $additional = $Node.PSObject.Properties["additionalProperties"]
        Assert ($null -ne $additional -and $additional.Value -eq $false) "Object schema is not fail closed: $Path"
    }
    foreach ($container in @("properties", '$defs')) {
        $items = $Node.PSObject.Properties[$container]
        if ($null -ne $items) {
            foreach ($item in $items.Value.PSObject.Properties) {
                Assert-FailClosed $item.Value "$Path/$container/$($item.Name)"
            }
        }
    }
    $arrayItems = $Node.PSObject.Properties["items"]
    if ($null -ne $arrayItems) { Assert-FailClosed $arrayItems.Value "$Path/items" }
    foreach ($keyword in @("oneOf", "anyOf", "allOf")) {
        $branches = $Node.PSObject.Properties[$keyword]
        if ($null -ne $branches) {
            for ($index = 0; $index -lt $branches.Value.Count; $index++) {
                Assert-FailClosed $branches.Value[$index] "$Path/$keyword/$index"
            }
        }
    }
}

$casePath = Join-Path $repoRoot "conformance/cases/protocol-service/index.json"
$case = Get-Content -Raw -LiteralPath $casePath | ConvertFrom-Json

if ($case.schema -cne "anvl-protocol-conformance-cases/1" -or
    [int]$case.frozen_case_count -ne 130 -or
    [int]$case.frozen_mutation_count -ne 84 -or
    $case.protocol_version -cne "0.4.1" -or
    $case.in_memory_application_allowed -ne $true -or
    $case.workspace_io_allowed -ne $false -or
    $case.authenticated_host_required -ne $true -or
    $case.remote_transport_allowed -ne $false -or
    @($case.groups).Count -ne 14) {
    throw "Protocol-service conformance boundary is stale."
}

$registry = Get-Content -Raw -LiteralPath (Join-Path $repoRoot "spec/protocol-methods.json") | ConvertFrom-Json
Assert ($registry.protocol_version -ceq "0.4.1" -and
    $registry.status -ceq "implemented_m1e_003_verified_transactions" -and
    $registry.payload_schema_gate -ceq "satisfied_M1E-003" -and
    @($registry.methods).Count -eq 14) "Protocol method registry is stale."
Assert (@($registry.methods | Where-Object availability -CEQ "enabled").Count -eq 14) "M1E-003 enabled-method boundary changed."
Assert (@($registry.methods | Where-Object availability -CEQ "unavailable").Count -eq 0) "Implemented M1E-003 methods became unavailable."
$holeMethod = @($registry.methods | Where-Object name -CEQ "anvl/hole/complete")
Assert ($holeMethod.Count -eq 1 -and $holeMethod[0].method_version -ceq "2") "Hole completion method version is stale."
$otherVersions = @($registry.methods | Where-Object name -CNE "anvl/hole/complete" | Where-Object method_version -CNE "1")
Assert ($otherVersions.Count -eq 0) "An unrelated method version changed."
$authorizedMethods = @($registry.methods | Where-Object authority_class -CEQ "workspace_write")
Assert ($authorizedMethods.Count -eq 2 -and
    @($authorizedMethods.name) -ccontains "anvl/patch/approval/check" -and
    @($authorizedMethods.name) -ccontains "anvl/patch/apply") "Workspace authority escaped approval-check/apply."

$schemaNames = @(
    "protocol-context", "protocol-snapshot", "protocol-limits", "protocol-error",
    "protocol-method-availability", "protocol-payloads", "transaction-proposal",
    "transaction-validation-receipt", "transaction-approval-grant",
    "transaction-application-receipt", "capability-requirement", "capability-delta",
    "capability-grant", "capability-revocation", "capability-lineage",
    "source-anchor-v2", "source-edit-payload-v2", "transaction-proposal-v2",
    "capability-delta-v2", "transaction-validation-receipt-v2",
    "transaction-approval-grant-v2", "transaction-application-receipt-v2"
)
foreach ($name in $schemaNames) {
    $path = Join-Path $repoRoot "spec/schemas/$name.schema.json"
    Assert (Test-Path -LiteralPath $path -PathType Leaf) "Missing protocol schema: $name"
    $schema = Get-Content -Raw -LiteralPath $path | ConvertFrom-Json
    Assert ($schema.'$schema' -ceq "https://json-schema.org/draft/2020-12/schema" -and
        $schema.type -ceq "object" -and $schema.additionalProperties -eq $false) "Protocol schema is not fail closed: $name"
    Assert-FailClosed $schema $name
}

$payload = Get-Content -Raw -LiteralPath (Join-Path $repoRoot "spec/schemas/protocol-payloads.schema.json") | ConvertFrom-Json
$holeResult = $payload.'$defs'.hole_complete_result
Assert ($holeResult.properties.method_version.const -ceq "2") "Hole completion response schema does not require method version 2."
Assert ($holeResult.properties.result.properties.schema.const -ceq "anvl-hole-complete-result/2") "Hole completion result schema is stale."
Assert (@($holeResult.properties.result.required) -ccontains "valid_next_syntactic_categories") "Hole completion omits its syntactic frontier."
$categories = $holeResult.properties.result.properties.valid_next_syntactic_categories
Assert ($categories.minItems -eq 1 -and $categories.maxItems -eq 1 -and $categories.uniqueItems -eq $true -and $categories.items.const -ceq "expression") "Hole completion syntactic frontier is not exact and deterministic."
$definitions = @($payload.'$defs'.PSObject.Properties.Name)
foreach ($method in $registry.methods) {
    foreach ($property in @("request_schema", "result_schema")) {
        $reference = [string]$method.$property
        Assert ($reference.StartsWith('protocol-payloads.schema.json#/$defs/', [StringComparison]::Ordinal)) "Method schema reference escapes the payload family: $($method.name) $property"
        $definition = $reference.Substring($reference.LastIndexOf("/") + 1)
        Assert ($definitions -ccontains $definition) "Missing method payload definition: $($method.name) $definition"
    }
}

$serviceSource = (Get-Content -Raw -LiteralPath (Join-Path $repoRoot "crates/anvl-service/src/lib.rs")) +
    (Get-Content -Raw -LiteralPath (Join-Path $repoRoot "crates/anvl-service/src/main.rs"))
$errorSchema = Get-Content -Raw -LiteralPath (Join-Path $repoRoot "spec/schemas/protocol-error.schema.json") | ConvertFrom-Json
$publishedErrorCodes = @($errorSchema.properties.code.enum)
$queryErrorMatches = [regex]::Matches($serviceSource, 'QueryError::(?:ContentModified|InvalidParams|Internal)\("(?<code>[a-z][a-z0-9_]*)"\)')
foreach ($match in $queryErrorMatches) {
    Assert ($publishedErrorCodes -ccontains $match.Groups["code"].Value) "Public query error is missing from the protocol schema: $($match.Groups['code'].Value)"
}
foreach ($code in @("initialize_already_received", "invalid_lifecycle", "invalid_params", "invalid_request", "method_not_found", "notification_required", "request_cancelled", "server_not_initialized", "transport_mapping_only", "unsupported_authority_context", "unsupported_schema", "duplicate_schema", "invalid_utf8", "json_depth_limit", "json_item_limit", "invalid_json_shape")) {
    Assert ($publishedErrorCodes -ccontains $code) "Public transport error is missing from the protocol schema: $code"
}

foreach ($forbidden in @("std::fs", "std::net", "Command::", "unsafe {", "tokio", "reqwest", "telemetry", "tracing")) {
    Assert (-not $serviceSource.Contains($forbidden, [StringComparison]::Ordinal)) "Forbidden service effect or runtime appeared: $forbidden"
}
$serviceManifest = Get-Content -Raw -LiteralPath (Join-Path $repoRoot "crates/anvl-service/Cargo.toml")
$metadataText = (& cargo metadata --locked --offline --format-version 1 --no-deps) -join "`n"
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
$metadata = $metadataText | ConvertFrom-Json
$servicePackage = @($metadata.packages | Where-Object name -CEQ "anvl-service")
Assert ($servicePackage.Count -eq 1) "Cargo metadata does not contain exactly one anvl-service package."
$serde = @($servicePackage[0].dependencies | Where-Object { $_.name -CEQ "serde" -and $null -eq $_.kind })
$serdeJson = @($servicePackage[0].dependencies | Where-Object { $_.name -CEQ "serde_json" -and $null -eq $_.kind })
Assert ($serde.Count -eq 1 -and $serde[0].source -ceq "registry+https://github.com/rust-lang/crates.io-index" -and
    [string]$serde[0].req -cmatch '^\^1\.' -and @($serde[0].features) -ccontains "derive") "Serde must remain a compatible registry dependency with derive enabled."
Assert ($serdeJson.Count -eq 1 -and $serdeJson[0].source -ceq "registry+https://github.com/rust-lang/crates.io-index" -and
    [string]$serdeJson[0].req -cmatch '^\^1\.') "serde_json must remain a compatible registry dependency."
foreach ($forbiddenDependency in @("tokio", "tower-lsp", "lsp-server", "reqwest", "tonic", "prost", "axum")) {
    Assert (-not $serviceManifest.Contains($forbiddenDependency, [StringComparison]::OrdinalIgnoreCase)) "Forbidden service dependency appeared: $forbiddenDependency"
}

if (-not $SkipRust) {
    & cargo test -p anvl-service --test protocol_service
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
}

# Keep the frozen 0.4.1 case/schema checks above; qualify the live successor separately.
$currentRegistry = Get-Content -Raw (Join-Path $repoRoot 'spec/protocol-methods-v2.json') | ConvertFrom-Json
Assert ($currentRegistry.protocol_version -ceq '0.4.2' -and @($currentRegistry.methods).Count -eq 14) 'Current method registry is stale.'
$currentPayload = Get-Content -Raw (Join-Path $repoRoot 'spec/schemas/protocol-payloads-v2.schema.json') | ConvertFrom-Json
Assert-FailClosed $currentPayload 'protocol-payloads-v2'
foreach ($method in $currentRegistry.methods) {
    $expectedVersion = if ($method.name.StartsWith('anvl/document/')) { '1' } else { '2' }
    Assert ($method.method_version -ceq $expectedVersion) "Current method version mismatch: $($method.name)"
    foreach ($field in @('request_schema', 'result_schema')) {
        $reference = [string]$method.$field
        Assert ($reference.StartsWith('protocol-payloads-v2.schema.json#/$defs/', [StringComparison]::Ordinal)) 'Current schema reference escapes its family.'
        $definition = $reference.Substring($reference.LastIndexOf('/') + 1)
        Assert ($null -ne $currentPayload.'$defs'.PSObject.Properties[$definition]) "Missing current payload: $definition"
    }
}
& (Join-Path $repoRoot 'experiments/recovery-closure-001/schema-migration-check.ps1')
Write-Host 'Historical protocol 0.4.1 cases/schemas preserved; current 0.4.2 schema families and 14 method bindings checked. Live Rust coverage is separate from the frozen case counts.'
