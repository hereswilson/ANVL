$ErrorActionPreference = "Stop"
$repoRoot = Split-Path -Parent $PSScriptRoot
$hash = "sha256:$('0' * 64)"

$cases = [ordered]@{
    "task" = [ordered]@{
        value = [ordered]@{
            schema = "anvl-task/0.4.1"
            id = "M0-TEST"
            status = "complete"
            objective = "Validate the task schema."
            non_goals = @()
            rules = @("SCHEMA-001")
            depends_on = @()
            allowed_paths = @("tools/schema-check.ps1")
            acceptance = @("Validation passes.")
            required_outputs = @("evidence/agent/M0-TEST.json")
            constraints = [ordered]@{ semantic_change = $false; public_schema_change = $false; network = "denied" }
        }
        invalid_property = "constraints"
        invalid_value = "not-an-object"
    }
    "evidence" = [ordered]@{
        value = [ordered]@{
            schema = "anvl-evidence/0.4.1"
            task_id = "M0-TEST"
            base_revision = "base"
            result_revision = "result"
            agent = [ordered]@{ system = "test"; model = "test"; policy = "test" }
            inputs = [ordered]@{ spec_rules = @("SCHEMA-001"); context_hash = $hash }
            changes = [ordered]@{ files = @("test"); semantic_change = $false }
            commands = @([ordered]@{ argv = @("test"); exit_code = 0; output_hash = $hash })
            results = [ordered]@{ tests_passed = 1; tests_failed = 0; schema_valid = $true }
            known_limits = @()
            review = [ordered]@{ reviewer = "test"; status = "approved" }
        }
        invalid_property = "commands"
        invalid_value = "not-an-array"
    }
    "target" = [ordered]@{
        value = [ordered]@{
            schema = "anvl-target/0.4.1"
            triple = "x86_64-pc-windows-msvc"
            architecture = "x86_64"
            operating_system = "windows"
            environment = "msvc"
            pointer_width = 64
            endianness = "little"
            baseline_cpu = "x86-64-v2"
            optional_features = @()
            atomic_widths = @(8, 16, 32, 64)
            object_format = "coff"
            calling_convention = "win64"
            unwind_model = "seh"
            standard_library_profile = "core0-hosted"
        }
        invalid_property = "endianness"
        invalid_value = "middle"
    }
    "profile" = [ordered]@{
        value = [ordered]@{
            schema = "anvl-profile/0.4.1"
            name = "core0-hosted"
            edition = "core0-2026"
            capabilities = @("io", "alloc", "panic")
            assurance = @("checked")
            runtime_tiers = @("interpreter")
        }
        invalid_property = "capabilities"
        invalid_value = "not-an-array"
    }
    "experiment" = [ordered]@{
        value = [ordered]@{
            schema = "anvl-experiment/0.4.1"
            experiment_id = "experiment-test"
            question = "Does the candidate improve the declared metric?"
            baseline = "baseline"
            hard_constraints = @("semantic-equivalence")
            candidates = @("candidate")
            common_subset = "core0"
            metrics = @("correctness")
            holdouts = "frozen"
            targets = @("interpreter")
            models_or_agents = @("test-agent")
            search_method = "enumeration"
            selection = "lowest-error"
            human_gate = "required"
        }
        invalid_property = "human_gate"
        invalid_value = "optional"
    }
    "authority-context" = [ordered]@{
        value = [ordered]@{
            schema = "anvl-authority-context/0.4.1"
            specification_graph_hash = $hash
            rule_set_hash = $hash
            semantic_configuration_hash = $hash
            edition = "core0-2026"
            schema_versions = @("0.4.1")
        }
        invalid_property = "rule_set_hash"
        invalid_value = "not-a-hash"
    }
    "slice-completeness" = [ordered]@{
        value = [ordered]@{
            complete = $true
            budget_exhausted = $false
            included_roots = @("root")
            omitted_dependencies = @()
        }
        invalid_property = "complete"
        invalid_value = "yes"
    }
}

function ConvertTo-TestJson([object]$Value) {
    $Value | ConvertTo-Json -Compress -Depth 20
}

function Copy-JsonValue([object]$Value) {
    ConvertTo-TestJson $Value | ConvertFrom-Json
}

function Test-AgainstSchema([object]$Value, [string]$SchemaPath) {
    Test-Json -Json (ConvertTo-TestJson $Value) -SchemaFile $SchemaPath -ErrorAction SilentlyContinue
}

function Assert-FailClosed([object]$Node, [string]$Path) {
    if ($Node.type -eq "object") {
        $additionalProperties = $Node.PSObject.Properties["additionalProperties"]
        if ($null -eq $additionalProperties -or $additionalProperties.Value -ne $false) {
            throw "Object schema is not fail-closed: $Path"
        }
    }
    $properties = $Node.PSObject.Properties["properties"]
    if ($null -ne $properties) {
        foreach ($property in $properties.Value.PSObject.Properties) {
            Assert-FailClosed $property.Value "$Path/properties/$($property.Name)"
        }
    }
    $items = $Node.PSObject.Properties["items"]
    if ($null -ne $items) {
        Assert-FailClosed $items.Value "$Path/items"
    }
}

$checks = 0
foreach ($name in $cases.Keys) {
    $case = $cases[$name]
    $schemaPath = Join-Path $repoRoot "spec/schemas/$name.schema.json"
    $schema = Get-Content -Raw -LiteralPath $schemaPath | ConvertFrom-Json

    Assert-FailClosed $schema $name
    $checks++

    if (-not (Test-AgainstSchema $case.value $schemaPath)) {
        throw "Valid $name instance was rejected."
    }
    $checks++

    $unknown = Copy-JsonValue $case.value
    $unknown | Add-Member -NotePropertyName "unknown_authority_field" -NotePropertyValue $true
    if (Test-AgainstSchema $unknown $schemaPath) {
        throw "$name schema accepted an unknown field."
    }
    $checks++

    $missing = Copy-JsonValue $case.value
    $missing.PSObject.Properties.Remove([string]$schema.required[0])
    if (Test-AgainstSchema $missing $schemaPath) {
        throw "$name schema accepted a missing required field."
    }
    $checks++

    $invalid = Copy-JsonValue $case.value
    $invalid.PSObject.Properties[$case.invalid_property].Value = $case.invalid_value
    if (Test-AgainstSchema $invalid $schemaPath) {
        throw "$name schema accepted an invalid constrained value."
    }
    $checks++
}

Write-Host "Authority schemas verified: $($cases.Count) schemas, $checks checks."
