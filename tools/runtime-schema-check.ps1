$ErrorActionPreference = "Stop"
$repoRoot = Split-Path -Parent $PSScriptRoot
$tempRoot = Join-Path ([IO.Path]::GetTempPath()) ("anvl-runtime-schema-" + [Guid]::NewGuid().ToString("N"))
$null = New-Item -ItemType Directory -Path $tempRoot

function Write-Case([string]$Name, [object]$Value) {
    $path = Join-Path $tempRoot "$Name.json"
    [IO.File]::WriteAllText(
        $path,
        ($Value | ConvertTo-Json -Depth 30),
        [Text.UTF8Encoding]::new($false)
    )
    $path
}

function Assert-Valid([string]$Name, [object]$Value, [string]$Schema) {
    $path = Write-Case $Name $Value
    if (-not (Test-Json -LiteralPath $path -SchemaFile $Schema)) {
        throw "$Name should satisfy $Schema"
    }
}

function Assert-Invalid([string]$Name, [object]$Value, [string]$Schema) {
    $path = Write-Case $Name $Value
    if (Test-Json -LiteralPath $path -SchemaFile $Schema -ErrorAction SilentlyContinue) {
        throw "$Name should be rejected by $Schema"
    }
}

try {
    $digest = [ordered]@{
        schema = "anvl-digest/1"
        domain = "definition-v1"
        algorithm = "sha256"
        digest = "a" * 64
    }
    $node = [ordered]@{
        subject = [ordered]@{ owner = $digest; structural_ordinal = 0 }
        canonical_type = @("primitive", "unit")
        effects = @()
        value_category = "value"
        access = "none"
        provenance = $null
        operation = [ordered]@{ kind = "literal"; value = [ordered]@{ kind = "unit" } }
    }
    $graph = [ordered]@{
schema = "anvl-tsg-exec/0.3"
        nodes = @($node)
        definitions = @([ordered]@{
            subject = $digest
            parameters = @()
            body = 0
            requires = @()
            ensures = @()
            result_binder = $null
        })
        entry = 0
        runtime_nominals = $null
        target_pointer_width = 64
    }
    $value = [ordered]@{ kind = "variant"; definition = $digest; variant_ordinal = 0; payload = [ordered]@{ kind = "unit" } }
    $observation = [ordered]@{
        schema = "anvl-runtime-observation/0.2"
        status = "completed"
        outcome = [ordered]@{ kind = "return"; value = $value }
        limit = $null
        invalid = $null
        host_events = @()
        inout_outputs = @($value)
        allocation_events = @()
        audit = [ordered]@{ transitions = 1 }
    }

    $graphSchema = Join-Path $repoRoot "spec/schemas/executable-semantic-graph.schema.json"
    $valueSchema = Join-Path $repoRoot "spec/schemas/runtime-value.schema.json"
    $observationSchema = Join-Path $repoRoot "spec/schemas/runtime-observation.schema.json"
    Assert-Valid "valid-graph" $graph $graphSchema
    Assert-Valid "valid-value" $value $valueSchema
    Assert-Valid "valid-observation" $observation $observationSchema

    $repeat = $graph | ConvertTo-Json -Depth 30 | ConvertFrom-Json -AsHashtable
    $repeat.nodes[0].operation = @{ kind = 'array_repeat'; seed = 0; length = 3 }
    Assert-Valid 'repeat-operation-roles' $repeat $graphSchema
    $repeat.nodes[0].operation.Remove('seed')
    Assert-Invalid 'repeat-missing-seed' $repeat $graphSchema
    $oldVersion = $graph | ConvertTo-Json -Depth 30 | ConvertFrom-Json -AsHashtable
    $oldVersion.schema = 'anvl-tsg-exec/0.2'
    Assert-Invalid 'old-executable-version' $oldVersion $graphSchema

    $unknownOperation = $graph | ConvertTo-Json -Depth 30 | ConvertFrom-Json -AsHashtable
    $unknownOperation.nodes[0].operation.kind = "future_operation"
    Assert-Invalid "unknown-operation" $unknownOperation $graphSchema

    $unknownRole = $graph | ConvertTo-Json -Depth 30 | ConvertFrom-Json -AsHashtable
    $unknownRole.nodes[0].operation["private_state"] = 1
    Assert-Invalid "unknown-role" $unknownRole $graphSchema

    $missingRole = $graph | ConvertTo-Json -Depth 30 | ConvertFrom-Json -AsHashtable
    $missingRole.nodes[0].operation.Remove("value")
    Assert-Invalid "missing-role" $missingRole $graphSchema

    $unknownValue = [ordered]@{ kind = "host_pointer"; address = 1 }
    Assert-Invalid "unknown-value" $unknownValue $valueSchema

    $unknownObservation = $observation | ConvertTo-Json -Depth 30 | ConvertFrom-Json -AsHashtable
    $unknownObservation["wall_clock_result"] = "return"
    Assert-Invalid "unknown-observation-field" $unknownObservation $observationSchema
}
finally {
    Get-ChildItem -LiteralPath $tempRoot -File | Remove-Item -Force
    Remove-Item -LiteralPath $tempRoot -Force
}

Write-Host "Runtime schemas verified: graph/value/observation and repeat roles accepted; seven fail-closed mutations rejected. Structural schema checks do not admit graph semantics."
