param([switch]$Assure, [switch]$ReuseSlowTests)

if (-not $Assure) {
    $ErrorActionPreference = "Stop"
    $PSNativeCommandUseErrorActionPreference = $false
    $repoRoot = Split-Path -Parent $PSScriptRoot
    Push-Location $repoRoot
    try {
        & (Join-Path $repoRoot "tools/progress.ps1") -Verify
        & cargo fmt --all -- --check
        if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

        & cargo clippy --workspace --all-targets --locked --features anvl-elaborate/cli -- -D warnings
        if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

        $testOptions = @('test', '--workspace', '--locked', '--features', 'anvl-elaborate/cli')
        $targets = @('--all-targets')
        $pending = @{}
        if ($ReuseSlowTests -and -not $env:CI) {
            # Only deterministic suites with embedded inputs. Keep tests of
            # scheduling, subprocesses and external files on the fresh path.
            $eligible = @('array_access', 'decoder_costs', 'log003_kernel',
                          'log_application', 'log_output_capacity', 'source_functions')
            function Get-TestExecutables([string[]]$Selection) {
                & cargo @testOptions @Selection --no-run --message-format=json-render-diagnostics |
                    ConvertFrom-Json | Where-Object { $_.profile.test -and $_.executable }
                if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
            }
            $all = @(Get-TestExecutables $targets)
            $tests = @($all | Where-Object { $_.target.kind -contains 'test' })
            $reuse = @{}
            foreach ($name in $eligible) {
                $matching = @($tests | Where-Object { $_.target.name -ceq $name })
                if ($matching.Count -ne 1) { continue }
                $path = $matching[0].executable
                $hash = (Get-FileHash -LiteralPath $path -Algorithm SHA256).Hash
                $stamp = "$path.passed.sha256"
                if ((Test-Path -LiteralPath $stamp -PathType Leaf) -and
                    (Get-Content -LiteralPath $stamp -Raw) -ceq $hash) {
                    $reuse[$name] = $path
                } else {
                    $pending[$path] = $hash
                }
            }
            if ($reuse.Count) {
                # --skip filters individual test names, not integration targets.
                $others = $tests.target.name | Where-Object { $_ -cnotin $reuse.Keys } | Sort-Object -Unique
                $candidate = @('--lib', '--bins', '--examples', '--benches')
                $candidate += @(foreach ($name in $others) { '--test'; $name })
                $selected = @(Get-TestExecutables $candidate)
                $expected = @($all.executable | Where-Object { $_ -cnotin $reuse.Values })
                if ($selected.Count -eq $expected.Count -and
                    -not (Compare-Object $expected $selected.executable -CaseSensitive)) {
                    $targets = $candidate
                    Write-Host "Skipping previously passed tests with identical SHA-256: $(($reuse.Keys | Sort-Object) -join ', ')"
                } else {
                    Write-Warning "Unexpected Cargo selection. Running all targets."
                }
            }
        }
        & cargo @testOptions @targets
        if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
        foreach ($path in $pending.Keys) {
            if ((Get-FileHash -LiteralPath $path -Algorithm SHA256).Hash -ceq $pending[$path]) {
                Set-Content -LiteralPath "$path.passed.sha256" -Value $pending[$path] -NoNewline -Encoding ascii
            }
        }

        # Cargo may place the binary in a separate WSL cache or target-triple directory.
        $built = @(& cargo build --release --locked -p anvl-elaborate --features cli --bin anvl --message-format=json-render-diagnostics |
            ConvertFrom-Json | Where-Object {
                $_.reason -eq 'compiler-artifact' -and $_.target.name -ceq 'anvl' -and
                $_.target.kind -contains 'bin' -and $_.executable
            })
        if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
        if ($built.Count -ne 1) { throw "Expected exactly one anvl executable from cargo build." }
        $binary = $built[0].executable
        $runner = Join-Path $repoRoot "examples/basics/run.py"
        $python = if ($IsWindows) { "python" } else { "python3" }
        $settledExit = 0
        foreach ($corpus in @("examples/basics", "examples/basics/programs")) {
            $scoreboard = & $python $runner $binary --dir (Join-Path $repoRoot $corpus)
            $scoreboardExit = $LASTEXITCODE
            $scoreboard | Write-Output
            # Report both corpora on a settled miss or timeout. Setup errors stop immediately.
            if ($scoreboardExit -notin @(0, 1)) { exit $scoreboardExit }
            if (-not ($scoreboard -match '^\d+ of \d+ settled cases pass ')) {
                [Console]::Error.WriteLine("Scoreboard did not finish: $corpus")
                exit 2
            }
            if ($scoreboardExit -eq 1) { $settledExit = 1 }
        }
    }
    finally {
        Pop-Location
    }
    exit $settledExit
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
