param([switch]$Assure)

if (-not $Assure) {
    $ErrorActionPreference = "Stop"
    $PSNativeCommandUseErrorActionPreference = $false
    $repoRoot = Split-Path -Parent $PSScriptRoot
    Push-Location $repoRoot
    try {
        & cargo fmt --all -- --check
        if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

        & cargo clippy --workspace --all-targets --locked --features anvl-elaborate/cli -- -D warnings
        if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

        & cargo test --workspace --all-targets --locked --features anvl-elaborate/cli
        if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

        & cargo build --release --locked -p anvl-elaborate --features cli --bin anvl
        if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

        $exe = if ($IsWindows) { "anvl.exe" } else { "anvl" }
        $binary = Join-Path $repoRoot "target/release/$exe"
        $runner = Join-Path $repoRoot "examples/basics/run.py"
        $python = if ($IsWindows) { "python" } else { "python3" }
        foreach ($corpus in @("examples/basics", "examples/basics/programs")) {
            $scoreboard = & $python $runner $binary --dir (Join-Path $repoRoot $corpus)
            $scoreboardExit = $LASTEXITCODE
            $scoreboard | Write-Output
            # Corpus failures are reported for now; runner/setup failures still fail the check.
            if ($scoreboardExit -notin @(0, 1)) { exit $scoreboardExit }
            if (-not ($scoreboard -match '^\d+ of \d+ settled cases pass ')) {
                [Console]::Error.WriteLine("Scoreboard did not finish: $corpus")
                exit 2
            }
        }
    }
    finally {
        Pop-Location
    }
    exit 0
}

$ErrorActionPreference = "Stop"
$repoRoot = Split-Path -Parent $PSScriptRoot
$manifest = Join-Path $repoRoot "Cargo.toml"
$graph = Join-Path $repoRoot "spec/spec-graph.json"

$null = & cargo metadata --manifest-path $manifest --locked --no-deps --format-version 1
if ($LASTEXITCODE -ne 0) {
    exit $LASTEXITCODE
}

if (-not (Test-Path -LiteralPath $graph -PathType Leaf)) {
    [Console]::Error.WriteLine("M0-000 invalid: missing spec/spec-graph.json and its authority bundle.")
    exit 2
}

& (Join-Path $repoRoot "tools/bindgen.ps1") -Verify
if ($LASTEXITCODE -ne 0) {
    exit $LASTEXITCODE
}

& (Join-Path $repoRoot "tools/schema-check.ps1")
if ($LASTEXITCODE -ne 0) {
    exit $LASTEXITCODE
}

# Isolate expected-failure subprocess exit codes from this aggregate's status.
& pwsh -NoProfile -File (Join-Path $repoRoot "tools/traceability.tests.ps1")
if ($LASTEXITCODE -ne 0) {
    exit $LASTEXITCODE
}

& (Join-Path $repoRoot "tools/progress.tests.ps1")
if ($LASTEXITCODE -ne 0) {
    exit $LASTEXITCODE
}

& (Join-Path $repoRoot "tools/design-check.tests.ps1")
if ($LASTEXITCODE -ne 0) {
    exit $LASTEXITCODE
}

& (Join-Path $repoRoot "tools/design-check.ps1")
if ($LASTEXITCODE -ne 0) {
    exit $LASTEXITCODE
}

& (Join-Path $repoRoot "experiments/module-system-001/check.ps1")
if ($LASTEXITCODE -ne 0) {
    exit $LASTEXITCODE
}

& (Join-Path $repoRoot "experiments/type-system-001/check.ps1")
if ($LASTEXITCODE -ne 0) {
    exit $LASTEXITCODE
}

& (Join-Path $repoRoot "experiments/obligation-identity-001/check.ps1")
if ($LASTEXITCODE -ne 0) {
    exit $LASTEXITCODE
}

& (Join-Path $repoRoot "experiments/constant-engine-001/check.ps1")
if ($LASTEXITCODE -ne 0) {
    exit $LASTEXITCODE
}

& (Join-Path $repoRoot "experiments/pattern-usefulness-001/check.ps1")
if ($LASTEXITCODE -ne 0) {
    exit $LASTEXITCODE
}

& (Join-Path $repoRoot "experiments/memory-model-001/check.ps1")
if ($LASTEXITCODE -ne 0) {
    exit $LASTEXITCODE
}

& (Join-Path $repoRoot "experiments/affine-flow-001/check.ps1")
if ($LASTEXITCODE -ne 0) {
    exit $LASTEXITCODE
}

& (Join-Path $repoRoot "experiments/effect-contract-resource-001/check.ps1")
if ($LASTEXITCODE -ne 0) {
    exit $LASTEXITCODE
}

& (Join-Path $repoRoot "experiments/semantic-graph-001/check.ps1")
if ($LASTEXITCODE -ne 0) {
    exit $LASTEXITCODE
}

& (Join-Path $repoRoot "experiments/reference-interpreter-001/check.ps1")
if ($LASTEXITCODE -ne 0) {
    exit $LASTEXITCODE
}

& (Join-Path $repoRoot "experiments/verified-change-001/check.ps1")
if ($LASTEXITCODE -ne 0) {
    exit $LASTEXITCODE
}

& (Join-Path $repoRoot "experiments/core-ssa-001/check.ps1")
if ($LASTEXITCODE -ne 0) {
    exit $LASTEXITCODE
}

& (Join-Path $repoRoot "experiments/ssa-execution-001/check.ps1")
if ($LASTEXITCODE -ne 0) {
    exit $LASTEXITCODE
}

& (Join-Path $repoRoot "experiments/diagnostic-envelope-001/check.ps1")
if ($LASTEXITCODE -ne 0) {
    exit $LASTEXITCODE
}

& (Join-Path $repoRoot "experiments/protocol-service-001/check.ps1")
if ($LASTEXITCODE -ne 0) {
    exit $LASTEXITCODE
}

& (Join-Path $repoRoot "experiments/semantic-transaction-001/check.ps1")
if ($LASTEXITCODE -ne 0) {
    exit $LASTEXITCODE
}

& (Join-Path $repoRoot "experiments/agent-usability-001/check.ps1")
if ($LASTEXITCODE -ne 0) {
    exit $LASTEXITCODE
}

& (Join-Path $repoRoot "experiments/independent-semantics-001/check.ps1")
if ($LASTEXITCODE -ne 0) {
    exit $LASTEXITCODE
}

& (Join-Path $repoRoot "experiments/mechanized-assurance-001/check.ps1")
if ($LASTEXITCODE -ne 0) {
    exit $LASTEXITCODE
}

& (Join-Path $repoRoot "experiments/source-vertical-001/check.ps1")
if ($LASTEXITCODE -ne 0) {
    exit $LASTEXITCODE
}

& (Join-Path $repoRoot "experiments/source-lowering-001/check.ps1")
if ($LASTEXITCODE -ne 0) {
    exit $LASTEXITCODE
}

& (Join-Path $repoRoot "experiments/source-elaboration-001/check.ps1")
if ($LASTEXITCODE -ne 0) {
    exit $LASTEXITCODE
}

& (Join-Path $repoRoot "tools/historical-concepts-check.ps1")
if ($LASTEXITCODE -ne 0) {
    exit $LASTEXITCODE
}

& (Join-Path $repoRoot "tools/recovered-ideas-check.ps1")
if ($LASTEXITCODE -ne 0) {
    exit $LASTEXITCODE
}

& (Join-Path $repoRoot "semantics/independent/type-model.ps1")
if ($LASTEXITCODE -ne 0) {
    exit $LASTEXITCODE
}

& (Join-Path $repoRoot "semantics/independent/operator-model.ps1")
if ($LASTEXITCODE -ne 0) {
    exit $LASTEXITCODE
}

& (Join-Path $repoRoot "semantics/independent/constant-model.ps1")
if ($LASTEXITCODE -ne 0) {
    exit $LASTEXITCODE
}

& (Join-Path $repoRoot "semantics/independent/pattern-model.ps1")
if ($LASTEXITCODE -ne 0) {
    exit $LASTEXITCODE
}

& (Join-Path $repoRoot "semantics/independent/affine-model.ps1")
if ($LASTEXITCODE -ne 0) {
    exit $LASTEXITCODE
}

& (Join-Path $repoRoot "semantics/independent/access-model.ps1")
if ($LASTEXITCODE -ne 0) {
    exit $LASTEXITCODE
}

& (Join-Path $repoRoot "semantics/independent/effect-model.ps1")
if ($LASTEXITCODE -ne 0) {
    exit $LASTEXITCODE
}

& (Join-Path $repoRoot "semantics/independent/semantic-identity-model.ps1")
if ($LASTEXITCODE -ne 0) {
    exit $LASTEXITCODE
}

& (Join-Path $repoRoot "semantics/independent/reference-interpreter.ps1")
if ($LASTEXITCODE -ne 0) {
    exit $LASTEXITCODE
}

& (Join-Path $repoRoot "semantics/independent/verified-change.ps1")
if ($LASTEXITCODE -ne 0) {
    exit $LASTEXITCODE
}

& cargo fmt --all -- --check
if ($LASTEXITCODE -ne 0) {
    exit $LASTEXITCODE
}

& cargo test --workspace --all-targets --locked --features anvl-elaborate/cli
if ($LASTEXITCODE -ne 0) {
    exit $LASTEXITCODE
}

& (Join-Path $repoRoot "tools/semantic-schema-check.ps1")
if ($LASTEXITCODE -ne 0) {
    exit $LASTEXITCODE
}

& (Join-Path $repoRoot "tools/runtime-schema-check.ps1")
if ($LASTEXITCODE -ne 0) {
    exit $LASTEXITCODE
}

# Includes the original real runner checks plus cleanup/record regressions;
# isolate expected failures from the aggregate's environment and exit status.
& pwsh -NoProfile -File (Join-Path $repoRoot "tools/runner-check.tests.ps1")
if ($LASTEXITCODE -ne 0) {
    exit $LASTEXITCODE
}

& (Join-Path $repoRoot "tools/oracle-check.ps1")
if ($LASTEXITCODE -ne 0) {
    exit $LASTEXITCODE
}

& (Join-Path $repoRoot "tools/source-conformance.ps1")
if ($LASTEXITCODE -ne 0) {
    exit $LASTEXITCODE
}

& (Join-Path $repoRoot "tools/lexer-conformance.ps1")
if ($LASTEXITCODE -ne 0) {
    exit $LASTEXITCODE
}

& (Join-Path $repoRoot "tools/tree-conformance.ps1")
if ($LASTEXITCODE -ne 0) {
    exit $LASTEXITCODE
}

& (Join-Path $repoRoot "tools/parser-conformance.ps1")
if ($LASTEXITCODE -ne 0) {
    exit $LASTEXITCODE
}

& (Join-Path $repoRoot "tools/formatter-conformance.ps1")
if ($LASTEXITCODE -ne 0) {
    exit $LASTEXITCODE
}

& (Join-Path $repoRoot "tools/incremental-conformance.ps1")
if ($LASTEXITCODE -ne 0) {
    exit $LASTEXITCODE
}

& (Join-Path $repoRoot "tools/resolver-conformance.ps1")
if ($LASTEXITCODE -ne 0) {
    exit $LASTEXITCODE
}

& (Join-Path $repoRoot "tools/type-conformance.ps1")
if ($LASTEXITCODE -ne 0) {
    exit $LASTEXITCODE
}

& (Join-Path $repoRoot "tools/semantic-conformance.ps1") -SkipRust
if ($LASTEXITCODE -ne 0) {
    exit $LASTEXITCODE
}

& (Join-Path $repoRoot "tools/runtime-conformance.ps1") -SkipRust
if ($LASTEXITCODE -ne 0) {
    exit $LASTEXITCODE
}

& (Join-Path $repoRoot "tools/ssa-conformance.ps1") -SkipRust
if ($LASTEXITCODE -ne 0) {
    exit $LASTEXITCODE
}

& (Join-Path $repoRoot "tools/ssa-differential.ps1") -SkipRust
if ($LASTEXITCODE -ne 0) {
    exit $LASTEXITCODE
}

& (Join-Path $repoRoot "tools/diagnostic-conformance.ps1") -SkipRust
if ($LASTEXITCODE -ne 0) {
    exit $LASTEXITCODE
}

& (Join-Path $repoRoot "tools/protocol-conformance.ps1") -SkipRust
if ($LASTEXITCODE -ne 0) {
    exit $LASTEXITCODE
}

& (Join-Path $repoRoot "tools/change-conformance.ps1") -SkipRust
if ($LASTEXITCODE -ne 0) {
    exit $LASTEXITCODE
}

& (Join-Path $repoRoot "tools/artifact-conformance.ps1")
if ($LASTEXITCODE -ne 0) {
    exit $LASTEXITCODE
}

& (Join-Path $repoRoot "tools/supply-chain-check.ps1")
if ($LASTEXITCODE -ne 0) {
    exit $LASTEXITCODE
}

& (Join-Path $repoRoot "tools/conformance-check.ps1")
if ($LASTEXITCODE -ne 0) {
    exit $LASTEXITCODE
}

& (Join-Path $repoRoot "experiments/m1-closure-001/check.ps1")
if ($LASTEXITCODE -ne 0) {
    exit $LASTEXITCODE
}

& (Join-Path $repoRoot "experiments/portable-backend-001/check.ps1")
if ($LASTEXITCODE -ne 0) {
    exit $LASTEXITCODE
}

& (Join-Path $repoRoot "experiments/portable-contract-001/check.ps1")
if ($LASTEXITCODE -ne 0) {
    exit $LASTEXITCODE
}

& (Join-Path $repoRoot "experiments/component-projection-001/test-contract.ps1")
if ($LASTEXITCODE -ne 0) {
    exit $LASTEXITCODE
}

& (Join-Path $repoRoot "experiments/component-projection-001/check.ps1") -RecordedEvidenceOnly
if ($LASTEXITCODE -ne 0) {
    exit $LASTEXITCODE
}

& (Join-Path $repoRoot "experiments/wasm-emitter-001/test-evidence-mode.ps1")
if ($LASTEXITCODE -ne 0) {
    exit $LASTEXITCODE
}

& (Join-Path $repoRoot "experiments/wasm-validation-001/check.ps1") -RecordedEvidenceOnly
if ($LASTEXITCODE -ne 0) {
    exit $LASTEXITCODE
}

& (Join-Path $repoRoot "experiments/component-contract-001/check.ps1") -RecordedEvidenceOnly
if ($LASTEXITCODE -ne 0) {
    exit $LASTEXITCODE
}

& (Join-Path $repoRoot "experiments/restricted-host-001/check.ps1") -RecordedEvidenceOnly
if ($LASTEXITCODE -ne 0) {
    exit $LASTEXITCODE
}

& (Join-Path $repoRoot "experiments/restricted-host-001/implementation-check.ps1")
if ($LASTEXITCODE -ne 0) {
    exit $LASTEXITCODE
}

& (Join-Path $repoRoot "experiments/portable-hardware-001/check.ps1") -RecordedEvidenceOnly
if ($LASTEXITCODE -ne 0) {
    exit $LASTEXITCODE
}

& (Join-Path $repoRoot "experiments/portable-hardware-001/implementation-check.ps1") -RecordedEvidenceOnly
if ($LASTEXITCODE -ne 0) {
    exit $LASTEXITCODE
}

& (Join-Path $repoRoot "experiments/native-backend-001/test-protocol.ps1")
if ($LASTEXITCODE -ne 0) {
    exit $LASTEXITCODE
}

& (Join-Path $repoRoot "experiments/native-backend-001/check-bridge.ps1")
if ($LASTEXITCODE -ne 0) {
    exit $LASTEXITCODE
}

& (Join-Path $repoRoot "experiments/native-backend-001/check.ps1")
if ($LASTEXITCODE -ne 0) {
    exit $LASTEXITCODE
}

& (Join-Path $repoRoot "tools/status-check.ps1")
if ($LASTEXITCODE -ne 0) {
    exit $LASTEXITCODE
}

& cargo clippy --workspace --all-targets --locked --features anvl-elaborate/cli -- -D warnings
if ($LASTEXITCODE -ne 0) {
    exit $LASTEXITCODE
}

$taskRoot = Join-Path $repoRoot "tasks"
$evidenceRoot = Join-Path $repoRoot "evidence/agent"
$taskSchema = Join-Path $repoRoot "spec/schemas/task.schema.json"
$evidenceSchema = Join-Path $repoRoot "spec/schemas/evidence.schema.json"
$taskIds = [Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)
$taskStatuses = @{}

foreach ($taskFile in Get-ChildItem -File -LiteralPath $taskRoot -Filter "*.json") {
    if (-not (Test-Json -LiteralPath $taskFile.FullName -SchemaFile $taskSchema)) {
        [Console]::Error.WriteLine("Schema validation failed: tasks/$($taskFile.Name)")
        exit 4
    }
    $task = Get-Content -Raw -LiteralPath $taskFile.FullName | ConvertFrom-Json
    if ($taskFile.BaseName -cne $task.id -or -not $taskIds.Add($task.id)) {
        [Console]::Error.WriteLine("Invalid or duplicate task identity: tasks/$($taskFile.Name)")
        exit 4
    }
    $taskStatuses[$task.id] = $task.status

    $evidencePath = Join-Path $evidenceRoot "$($task.id).json"
    # Planned work claims no execution. Development classification is checked below;
    # supplied evidence, and every active/completed task, still use the full gate.
    if ($task.status -ceq "planned" -and -not (Test-Path -LiteralPath $evidencePath -PathType Leaf)) {
        continue
    }
    if (-not (Test-Path -LiteralPath $evidencePath -PathType Leaf) -or
        -not (Test-Json -LiteralPath $evidencePath -SchemaFile $evidenceSchema)) {
        [Console]::Error.WriteLine("Missing or invalid evidence: evidence/agent/$($task.id).json")
        exit 4
    }
    $evidence = Get-Content -Raw -LiteralPath $evidencePath | ConvertFrom-Json
    if ($evidence.task_id -cne $task.id) {
        [Console]::Error.WriteLine("Task/evidence identity mismatch: $($task.id)")
        exit 4
    }
}

foreach ($evidenceFile in Get-ChildItem -File -LiteralPath $evidenceRoot -Filter "*.json") {
    if (-not $taskIds.Contains($evidenceFile.BaseName)) {
        [Console]::Error.WriteLine("Orphan evidence record: evidence/agent/$($evidenceFile.Name)")
        exit 4
    }
}

$requiredM0Tasks = 0..6 | ForEach-Object { "M0-$($_.ToString('000'))" }
foreach ($taskId in $requiredM0Tasks) {
    if (-not $taskStatuses.ContainsKey($taskId) -or $taskStatuses[$taskId] -cne "complete") {
        [Console]::Error.WriteLine("M0 is incomplete: $taskId is missing or not complete.")
        exit 4
    }
}

& (Join-Path $repoRoot "tools/development-check.ps1")
if ($LASTEXITCODE -ne 0) {
    exit $LASTEXITCODE
}

& (Join-Path $repoRoot "experiments/log-cli-001/check-live-budget.tests.ps1")
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
& (Join-Path $repoRoot "experiments/log-cli-001/check-live-budget.ps1")
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

# Deterministic production reservation-failure controls, not a timing threshold.
& cargo run --release --locked --offline -p anvl-elaborate --example measure_output_boundary -- --fault-only
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

$closurePython = if ($IsWindows) { 'python' } else { 'python3' }
& $closurePython -B (Join-Path $repoRoot 'tools/test_language_matrix.py')
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
& $closurePython -B (Join-Path $repoRoot 'tools/language_matrix.py') --check
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
& $closurePython -B (Join-Path $repoRoot 'tools/test_task_closure.py')
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
& $closurePython -B (Join-Path $repoRoot 'tools/task_closure.py')
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
& $closurePython -B (Join-Path $repoRoot 'tools/test_slice_receipt.py')
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
& $closurePython -B (Join-Path $repoRoot 'tools/slice_receipt.py')
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

Write-Host "Task and evidence records verified; M0-000 through M0-006 are complete."
exit 0
