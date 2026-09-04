$ErrorActionPreference = "Stop"
$repoRoot = Split-Path -Parent $PSScriptRoot
$hash = "sha256:$('0' * 64)"
$completionFixture = [ordered]@{
    schema = "anvl-semantic-completeness/2"; status = "complete"; reason = "finished"
    minimality = "not_claimed"; certificate_kind = $null; limit_name = $null
    limit_value = $null; used = $null; omissions = @()
}
$diagnosticAuthorityFixture = [ordered]@{
    specification_graph_hash = $hash; rule_set_hash = $hash; diagnostic_registry_hash = $hash
    schema_set_hash = $hash; edition = "core0-2026"
}
$documentFixture = [ordered]@{ identity = "test"; version = 1; content_hash = $hash; byte_length = 1 }
$diagnosticFixture = [ordered]@{
    schema = "anvl-diagnostic/1"; id = $hash; code = "L1001"; severity = "error"; phase = "lexer"
    category = "invalid_utf8"; rules = @("SRC-001"); primary_origin = 0; related = @(); facts = @(); causes = @()
    explanation = $completionFixture; repair_ids = @(); message = [ordered]@{ template_id = "invalid_utf8"; arguments = @() }
}
$repairFixture = [ordered]@{
    schema = "anvl-repair-claim/1"; id = $hash; key = "insert_marker"; automation = "requires_choice"
    semantic_impact = "behavior_change"; state = "ready"; authority = $diagnosticAuthorityFixture; target_origin = 0
    operations = @([ordered]@{
        kind = "replace_bytes"; document = $documentFixture
        span = [ordered]@{ byte_start = 0; byte_end = 0 }; original_hash = $hash; replacement_utf8_hex = ""
    })
    required_validations = @(); receipts = @(); rank = 0
}
$hostGrantFixture = [ordered]@{
    schema = "anvl-capability-grant/0.1"; id = "grant-test"; issuer = "anvl-trusted-local-supervisor/0.1"
    subject_sha256 = $hash; audience = "anvl-host-worker/0.1"; resource = "anvl:test/trace@0.1.0"
    action = "echo"; scope = "canonical-u8-identity"; policy = "anvl-complete-mediation-no-retry/0.1"
    not_before = 10; not_after = 20; lineage = "lineage-test"; generation = 1
}
$hostExecutionFixture = [ordered]@{ encoded = 42; inout = @(42); trace = @(42); fuel_consumed = 12 }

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
    "m2-restricted-capability-grant" = [ordered]@{
        value = $hostGrantFixture
        invalid_property = "action"
        invalid_value = "read"
    }
    "m2-restricted-host-profile" = [ordered]@{
        value = [ordered]@{
            schema = "anvl-restricted-host-profile/0.1"; name = "trace-echo-fresh-worker"
            edition = "core0-2026"; projection = "restricted-host"
            capabilities = @("anvl:test/trace@0.1.0"); imports = @("anvl:test/trace@0.1.0#echo"); optional_features = @()
            engines = [ordered]@{
                primary = [ordered]@{ name = "wasmtime"; version = "48.0.1" }
                independent = [ordered]@{ name = "wasmi"; version = "1.1.0"; extra_checks = $true }
            }
            limits = [ordered]@{
                module_bytes = 1048576; functions = 256; total_locals = 4096; operators_per_function = 100000
                control_depth = 64; operand_stack = 4096; guest_memory_pages = 0; compiler_private_transport_memory_pages = 1
                tables = 0; instances = 1; fuel = 1000000; host_requests = 128; host_trace_bytes = 16384
                setup_deadline_ms = 5000; running_deadline_ms = 1000; worker_committed_memory_bytes = 268435456
                cpu_logical_cores = 1; active_worker_processes = 1; child_processes = 0
                protocol_input_bytes = 2097152; protocol_output_bytes = 65536
            }
            containment = [ordered]@{
                windows = @("no-capability-appcontainer", "creation-time-job")
                ubuntu = @("bubblewrap-namespaces", "systemd-user-cgroup-v2")
                missing_mechanism = "fail_closed"
            }
            worker_lifecycle = "fresh-per-invocation"; retry = "never"; wasi = $null
        }
        invalid_property = "worker_lifecycle"
        invalid_value = "pooled"
    }
    "m2-host-request" = [ordered]@{
        value = [ordered]@{
            schema = "anvl-host-request/0.1"; invocation_id = "schema-test"; engine = "wasmtime"; module_base64 = "AGFzbQ=="
            arguments = @(42); inout_offset = 0; inout_count = 1; now = 15; grant = $hostGrantFixture; revocations = @()
        }
        invalid_property = "engine"
        invalid_value = "default"
    }
    "m2-host-control" = [ordered]@{
        value = [ordered]@{ schema = "anvl-host-control/0.1"; invocation_id = "schema-test"; kind = "continue"; sequence = 1 }
        invalid_property = "kind"
        invalid_value = "retry"
    }
    "m2-host-worker" = [ordered]@{
        value = [ordered]@{
            schema = "anvl-host-worker/0.1"; invocation_id = "schema-test"; kind = "final"; sequence = 2; pid = 42
            value = $null; class = "success"; execution = $hostExecutionFixture
        }
        invalid_property = "kind"
        invalid_value = "log"
    }
    "m2-host-preflight" = [ordered]@{
        value = [ordered]@{ schema = "anvl-host-preflight/0.1"; invocation_id = "schema-test"; class = "accepted" }
        invalid_property = "class"
        invalid_value = "maybe"
    }
    "m2-host-result" = [ordered]@{
        value = [ordered]@{
            schema = "anvl-restricted-host-result/0.1"; invocation_id = "schema-test"; class = "success"; engine = "wasmtime"
            worker_started = $true; effect_prefix = @(42); execution = $hostExecutionFixture
            operational = [ordered]@{ platform = "windows"; contained = $true; elapsed_ms = 12; peak_worker_memory_bytes = 1048576; cpu_ns = $null }
        }
        invalid_property = "class"
        invalid_value = "unknown"
    }
    "design-review-ledger" = [ordered]@{
        value = [ordered]@{
            schema = "anvl-design-review-ledger/0.4.1"
            policy = "risk_tiered_machine_checked_triggers"
            innovation_policy = [ordered]@{
                accepted_baselines_are_controls = $true
                difficult_to_reverse_frontiers_require_first_principles_candidate = $true
                search_stays_outside_trusted_kernel = $true
                activation_rule = "Compare a baseline, serious alternatives, and a first-principles candidate before a difficult-to-reverse frontier freezes architecture."
            }
            reviewed_on = "2026-08-09"
            decision_root = "spec/decisions"
            sources = @([ordered]@{
                id = "S001"; kind = "local_evidence"; title = "Test evidence"; url = "evidence/test.json"; pin = "sha256:$('0' * 64)"; accessed_on = "2026-08-09"; supports = @("0001", "F-M1B-TEST"); caution = "Synthetic schema-check fixture only."
            })
            decisions = @([ordered]@{
                id = "0001"; path = "spec/decisions/0001-test.md"; content_hash = $hash; status = "accepted"; risk = "low"; coverage_level = "local_evidence"; source_ids = @("S001"); alternatives_reviewed = @("leave implicit"); executable_evidence = @("tools/schema-check.ps1"); migration_and_rollback = "Regenerate or revert the test fixture."; revisit_triggers = @("The schema changes."); owner_gate = "repository_owner"; disposition = "sufficient"; notes = "Synthetic schema-check fixture only."
            })
            frontiers = @([ordered]@{
                id = "F-M1B-TEST"; scope = "Test frontier"; risk = "high"; review_state = "active"; earliest_review_point = "Before test implementation"; latest_safe_point = "Before M1B-TEST acceptance"; activation_tasks = @("M1B-TEST"); evidence_trigger = "The test task begins."; review_depth = "competing_design_experiment"; blocking_effect = "M1B-TEST cannot be accepted."; owner_gate = "repository_owner"; source_ids = @("S001"); alternatives_to_compare = @("candidate-a", "candidate-b"); experiment_required = $true; migration_and_rollback = "Keep the current fixture until promotion."; notes = "Synthetic schema-check fixture only."
            })
        }
        invalid_property = "policy"
        invalid_value = "ad-hoc"
    }
    "conversation-traceability" = [ordered]@{
        value = [ordered]@{
            schema = "anvl-conversation-traceability/0.4.1"
            policy = "completeness_and_change_control_not_core_semantics"
            themes = @([ordered]@{
                id = "CT-001"
                theme = "Authority test"
                governing_result = "The test theme remains traceable."
                primary_locations = @("Part 0")
                rule_ids = @("AUTH-001")
                decision_ids = @("0001")
            })
        }
        invalid_property = "policy"
        invalid_value = "semantic_authority"
    }
    "protocol-methods" = [ordered]@{
        value = [ordered]@{
            schema = "anvl-protocol-methods/0.4.1"
            protocol_version = "0.4.1"
            transport = "JSON-RPC 2.0"
            baseline = "transport-neutral kernel with LSP 3.18 stdio facade"
            status = "implemented_m1e_003_verified_transactions"
            payload_schema_gate = "satisfied_M1E-003"
            methods = @([ordered]@{
                name = "anvl/initialize"
                purpose = "Negotiate authority and protocol versions."
                operation_class = "initialization"
                document_version = "not_applicable"
                authority_class = "read_only"
                transaction_role = "none"
                availability = "enabled"
                availability_reason = "M1E-002"
                transport_mapping = "LSP initialize initializationOptions.anvl"
                request_schema = 'protocol-payloads.schema.json#/$defs/initialize_request'
                result_schema = 'protocol-payloads.schema.json#/$defs/initialize_result'
                method_version = "1"
            })
        }
        invalid_property = "status"
        invalid_value = "implemented_protocol"
    }
    "semantic-transaction-model" = [ordered]@{
        value = [ordered]@{
            schema = "anvl-semantic-transaction-model/0.4.1"
            status = "research_architecture_baseline"
            thesis = "Creative proposal outside a deterministic validation kernel."
            trust_boundary = "deterministic_validator"
            phases = @("propose", "validate", "approve", "apply", "replay")
            lifecycle_scopes = @("source")
            obligation_domains = @("type")
            discharge_modes = @("static_check")
            obligation_states = @("open", "discharged")
            required_transaction_fields = @("authority_preconditions", "intent")
            invariants = @("proposer_cannot_self_authorize")
            frontier_ids = @("F-M1B-002-TYPES")
        }
        invalid_property = "trust_boundary"
        invalid_value = "agent_judgment"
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
    "semantic-completeness" = [ordered]@{
        value = $completionFixture
        invalid_property = "status"
        invalid_value = "unknown"
    }
    "diagnostic" = [ordered]@{
        value = $diagnosticFixture
        invalid_property = "severity"
        invalid_value = "fatal"
    }
    "repair-claim" = [ordered]@{
        value = $repairFixture
        invalid_property = "automation"
        invalid_value = "confidence_based"
    }
    "diagnostic-report" = [ordered]@{
        value = [ordered]@{
            schema = "anvl-diagnostic-report/1"; id = $hash; authority = $diagnosticAuthorityFixture
            documents = @($documentFixture)
            scope = [ordered]@{ mode = "build"; semantic_view = "surface"; phases = @("lexer"); roots = @("test") }
            limits = [ordered]@{
                documents = 1; diagnostics = 1; origins = 1; edges = 1; suppressions = 1; facts = 1
                repairs = 1; operations = 1; validations = 1; message_arguments = 1; nesting_depth = 1
                canonical_bytes = 1024; projected_bytes = 1024
            }
            work_used = [ordered]@{
                documents = 1; diagnostics = 1; origins = 1; edges = 0; suppressions = 0; facts = 0
                repairs = 1; operations = 1; validations = 0; message_arguments = 0
                maximum_nesting_depth = 1; canonical_bytes = 512
            }
            completeness = $completionFixture
            origins = @([ordered]@{
                kind = "primary"; document = "test"; span = [ordered]@{ byte_start = 0; byte_end = 1 }
                anchor = [ordered]@{ kind = "none"; digest = $null; ordinal = $null }
            })
            diagnostics = @($diagnosticFixture); suppressions = @(); repairs = @($repairFixture)
            export_policy = "canonical"; redactions = @()
        }
        invalid_property = "export_policy"
        invalid_value = "authority_import"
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
    $definitions = $Node.PSObject.Properties['$defs']
    if ($null -ne $definitions) {
        foreach ($definition in $definitions.Value.PSObject.Properties) {
            Assert-FailClosed $definition.Value "$Path/`$defs/$($definition.Name)"
        }
    }
    foreach ($keyword in @("oneOf", "anyOf", "allOf")) {
        $branches = $Node.PSObject.Properties[$keyword]
        if ($null -ne $branches) {
            $index = 0
            foreach ($branch in $branches.Value) {
                Assert-FailClosed $branch "$Path/$keyword/$index"
                $index++
            }
        }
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

$authorityRegistries = @(
    @("conversation-traceability.json", "conversation-traceability.schema.json"),
    @("protocol-methods.json", "protocol-methods.schema.json"),
    @("semantic-transaction-model.json", "semantic-transaction-model.schema.json")
)
foreach ($registryCheck in $authorityRegistries) {
    $registryPath = Join-Path $repoRoot "spec/$($registryCheck[0])"
    $registrySchema = Join-Path $repoRoot "spec/schemas/$($registryCheck[1])"
    if (-not (Test-Json -LiteralPath $registryPath -SchemaFile $registrySchema)) {
        throw "Invalid authority registry: $registryPath"
    }
}

$ruleRegistry = Get-Content -Raw -LiteralPath (Join-Path $repoRoot "spec/rules.json") | ConvertFrom-Json
$ruleIds = [Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)
foreach ($rule in $ruleRegistry.rules) { $null = $ruleIds.Add([string]$rule.id) }
$traceability = Get-Content -Raw -LiteralPath (Join-Path $repoRoot "spec/conversation-traceability.json") | ConvertFrom-Json
$traceIds = [Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)
foreach ($theme in $traceability.themes) {
    if (-not $traceIds.Add([string]$theme.id)) { throw "Duplicate conversation trace identity: $($theme.id)" }
    foreach ($ruleId in $theme.rule_ids) {
        if (-not $ruleIds.Contains([string]$ruleId)) { throw "Conversation trace $($theme.id) references unknown rule $ruleId." }
    }
}

$protocol = Get-Content -Raw -LiteralPath (Join-Path $repoRoot "spec/protocol-methods.json") | ConvertFrom-Json
$methodNames = [Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)
foreach ($method in $protocol.methods) {
    if (-not $methodNames.Add([string]$method.name)) { throw "Duplicate protocol method identity: $($method.name)" }
}
$validateMethod = @($protocol.methods | Where-Object name -ceq "anvl/patch/validate")
$applyMethod = @($protocol.methods | Where-Object name -ceq "anvl/patch/apply")
if ($validateMethod.Count -ne 1 -or $validateMethod[0].transaction_role -cne "validate" -or
    $applyMethod.Count -ne 1 -or $applyMethod[0].transaction_role -cne "apply" -or $applyMethod[0].authority_class -cne "workspace_write") {
    throw "Protocol transaction roles or apply authority are incomplete."
}

$transactionModel = Get-Content -Raw -LiteralPath (Join-Path $repoRoot "spec/semantic-transaction-model.json") | ConvertFrom-Json

$experimentSchema = Join-Path $repoRoot "spec/schemas/experiment.schema.json"
$experimentIds = [Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)
foreach ($manifest in Get-ChildItem -File -Recurse -LiteralPath (Join-Path $repoRoot "experiments") -Filter "manifest.json") {
    if (-not (Test-Json -LiteralPath $manifest.FullName -SchemaFile $experimentSchema)) {
        throw "Invalid experiment manifest: $($manifest.FullName)"
    }
    $experiment = Get-Content -Raw -LiteralPath $manifest.FullName | ConvertFrom-Json
    if ($manifest.Directory.Name -cne $experiment.experiment_id -or -not $experimentIds.Add([string]$experiment.experiment_id)) {
        throw "Invalid or duplicate experiment identity: $($manifest.FullName)"
    }
}

$ledgerPath = Join-Path $repoRoot "experiments/design-coverage-001/ledger.json"
$ledgerSchema = Join-Path $repoRoot "spec/schemas/design-review-ledger.schema.json"
if (-not (Test-Json -LiteralPath $ledgerPath -SchemaFile $ledgerSchema)) {
    throw "Invalid design-review trigger ledger: $ledgerPath"
}
$ledger = Get-Content -Raw -LiteralPath $ledgerPath | ConvertFrom-Json
$sourceIds = [Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)
foreach ($source in $ledger.sources) {
    if (-not $sourceIds.Add([string]$source.id)) {
        throw "Duplicate design-review source identity: $($source.id)"
    }
}

$decisionRecords = @{}
foreach ($decision in $ledger.decisions) {
    if ($decisionRecords.ContainsKey([string]$decision.id)) {
        throw "Duplicate design-review decision identity: $($decision.id)"
    }
    $decisionRecords[[string]$decision.id] = $decision
    foreach ($sourceId in $decision.source_ids) {
        if (-not $sourceIds.Contains([string]$sourceId)) {
            throw "Decision $($decision.id) references unknown source $sourceId."
        }
    }
}

$decisionFiles = @(Get-ChildItem -File -LiteralPath (Join-Path $repoRoot "spec/decisions") -Filter "*.md" | Sort-Object Name)
foreach ($decisionFile in $decisionFiles) {
    if ($decisionFile.Name -notmatch '^([0-9]{4})-[a-z0-9-]+\.md$') {
        throw "Invalid decision filename: $($decisionFile.Name)"
    }
    $decisionId = $Matches[1]
    if (-not $decisionRecords.ContainsKey($decisionId)) {
        throw "Missing design-review coverage for Decision $decisionId."
    }
    $record = $decisionRecords[$decisionId]
    $relativePath = "spec/decisions/$($decisionFile.Name)"
    if ($record.path -cne $relativePath) {
        throw "Stale decision path for Decision ${decisionId}: $($record.path)"
    }
    $actualHash = "sha256:$((Get-FileHash -Algorithm SHA256 -LiteralPath $decisionFile.FullName).Hash.ToLowerInvariant())"
    if ($record.content_hash -cne $actualHash) {
        throw "Stale decision content hash for Decision $decisionId."
    }
}
if ($decisionRecords.Count -ne $decisionFiles.Count) {
    throw "Design-review ledger contains a decision record without a matching decision file."
}
foreach ($theme in $traceability.themes) {
    foreach ($decisionId in $theme.decision_ids) {
        if (-not $decisionRecords.ContainsKey([string]$decisionId)) { throw "Conversation trace $($theme.id) references unknown Decision $decisionId." }
    }
}

$frontierIds = [Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)
foreach ($frontier in $ledger.frontiers) {
    if (-not $frontierIds.Add([string]$frontier.id)) {
        throw "Duplicate design-review frontier identity: $($frontier.id)"
    }
    foreach ($sourceId in $frontier.source_ids) {
        if (-not $sourceIds.Contains([string]$sourceId)) {
            throw "Frontier $($frontier.id) references unknown source $sourceId."
        }
    }
    if ($frontier.risk -in @("high", "critical") -and $frontier.owner_gate -cne "repository_owner") {
        throw "High-risk frontier $($frontier.id) is missing its repository-owner gate."
    }
    if ($frontier.review_state -in @("active", "owner_decision_required") -and
        $frontier.risk -in @("high", "critical") -and
        -not @($frontier.alternatives_to_compare | Where-Object { $_ -clike "first-principles:*" })) {
        throw "Active difficult-to-reverse frontier $($frontier.id) lacks a first-principles candidate."
    }
    foreach ($taskId in $frontier.activation_tasks) {
        $taskPath = Join-Path $repoRoot "tasks/$taskId.json"
        if (Test-Path -LiteralPath $taskPath -PathType Leaf) {
            $task = Get-Content -Raw -LiteralPath $taskPath | ConvertFrom-Json
            if ($frontier.review_state -eq "researched_deferred" -and $task.status -in @("in_progress", "pending_owner_review", "complete")) {
                throw "Stale deferred frontier $($frontier.id): activation task $taskId is $($task.status)."
            }
        }
    }
}
foreach ($frontierId in $transactionModel.frontier_ids) {
    if (-not $frontierIds.Contains([string]$frontierId)) { throw "Semantic-transaction model references unknown frontier $frontierId." }
}

$designResultsPath = Join-Path $repoRoot "experiments/design-coverage-001/results.json"
$designResults = Get-Content -Raw -LiteralPath $designResultsPath | ConvertFrom-Json
$ledgerHash = "sha256:$((Get-FileHash -Algorithm SHA256 -LiteralPath $ledgerPath).Hash.ToLowerInvariant())"
if ($designResults.input_hashes.ledger -cne $ledgerHash) {
    throw "The design-coverage result has a stale ledger hash."
}
if ([int]$designResults.decision_audit.count -ne $ledger.decisions.Count -or
    [int]$designResults.frontier_audit.count -ne $ledger.frontiers.Count) {
    throw "The design-coverage result has stale decision or frontier counts."
}
$decisionRows = @($designResults.decision_audit.rows)
if ($decisionRows.Count -ne $ledger.decisions.Count -or
    (Compare-Object @($ledger.decisions.id) @($decisionRows.id)).Count -ne 0) {
    throw "The design-coverage result does not report every decision."
}
foreach ($decision in $ledger.decisions) {
    $row = @($decisionRows | Where-Object id -CEQ $decision.id)
    if ($row.Count -ne 1 -or $row[0].risk -cne $decision.risk -or $row[0].disposition -cne $decision.disposition) {
        throw "The design-coverage result is stale for Decision $($decision.id)."
    }
}
$expectedOwner = @($ledger.frontiers | Where-Object review_state -CEQ "owner_decision_required" | ForEach-Object id)
$expectedSatisfied = @($ledger.frontiers | Where-Object review_state -CEQ "satisfied" | ForEach-Object id)
$expectedActive = @($ledger.frontiers | Where-Object review_state -CEQ "active" | ForEach-Object id)
$expectedDeferred = @($ledger.frontiers | Where-Object review_state -CEQ "researched_deferred" | ForEach-Object id)
if ((Compare-Object $expectedOwner @($designResults.frontier_audit.owner_decision_required)).Count -ne 0 -or
    (Compare-Object $expectedSatisfied @($designResults.frontier_audit.satisfied)).Count -ne 0 -or
    (Compare-Object $expectedActive @($designResults.frontier_audit.active_now)).Count -ne 0 -or
    (Compare-Object $expectedDeferred @($designResults.frontier_audit.researched_and_deferred_to_recorded_trigger)).Count -ne 0) {
    throw "The design-coverage result has stale frontier-state membership."
}

Write-Host "Authority schemas verified: $($cases.Count) schemas, $checks checks, $($authorityRegistries.Count) cross-checked registries, $($experimentIds.Count) experiment manifests, $($decisionRecords.Count) decision reviews, $($frontierIds.Count) frontier triggers."
