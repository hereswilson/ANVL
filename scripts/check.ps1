[CmdletBinding(PositionalBinding=$false)]
param(
    [ValidateSet('Edit', 'Commit', 'Milestone')][string]$Level = 'Commit',
    [ValidatePattern('\A[A-Za-z0-9_][A-Za-z0-9_-]*\z')][string]$Test,
    [ValidatePattern('\A[A-Za-z0-9_][A-Za-z0-9_-]*\z')][string]$Package,
    [ValidatePattern('\A[A-Za-z0-9_]+(?:::[A-Za-z0-9_]+)*\z')][string]$Case,
    [ValidateNotNullOrEmpty()][string[]]$ChangedPath,
    [switch]$Plan,
    [switch]$BothEngines,
    [switch]$BothWidths,
    [switch]$Assure,
    [switch]$ReuseSlowTests
)

$ErrorActionPreference = "Stop"
$repoRoot = Split-Path -Parent $PSScriptRoot
# Invalidate passes across all Cargo target directories for this checkout.
# A missing generation also forces fresh tests, independent of file timestamps.
$generationFile = Join-Path $repoRoot 'target/slow-tests.generation'
function Reset-SlowTestPasses {
    [void][IO.Directory]::CreateDirectory((Split-Path -Parent $generationFile))
    Set-Content -LiteralPath $generationFile -Value ([guid]::NewGuid().ToString('N')) -NoNewline -Encoding ascii
}

if ($env:ANVL_EDIT_W64) { throw "Unset ANVL_EDIT_W64. Only Edit may select reduced widths." }
if ($Assure) {
    if ($PSBoundParameters.ContainsKey('Level') -and $Level -ne 'Milestone') {
        throw "-Assure selects -Level Milestone."
    }
    $Level = 'Milestone'
}
if ($ReuseSlowTests -and $Level -ne 'Commit') { throw "-ReuseSlowTests requires Commit." }
if ($Level -eq 'Edit') {
    if ($env:CI) { throw "CI requires Commit or Milestone." }
    if (($Test -and $Package) -or ($ChangedPath -and ($Test -or $Package)) -or ($Case -and -not ($Test -or $Package))) {
        throw "Choose -ChangedPath, -Test or -Package. Only -Test or -Package accepts -Case."
    }
    $PSNativeCommandUseErrorActionPreference = $false
    Push-Location $repoRoot
    try {
        $focused = $false
        $fastTargets = 'log003_kernel', 'log_application', 'csv_application'
        if ($Test -or $Package) {
            $selection = if ($Test -cin $fastTargets) {
                '-p', 'anvl-elaborate', '--test', $Test
            } elseif ($Test) {
                '--workspace', '--features', 'anvl-elaborate/cli', '--test', $Test
            } else {
                '--lib', '-p', $Package
            }
            if ($Case) { $selection += '--', $Case, '--exact' }
            $commands = ,$selection
        } else {
            $metadata = & cargo metadata --locked --offline --no-deps --format-version 1
            if ($LASTEXITCODE -ne 0) { throw "Cargo metadata failed. Select -Test or -Package explicitly." }
            $python = if ($IsWindows) { "python" } else { "python3" }
            $json = $metadata | & $python -B (Join-Path $repoRoot 'tools/affected.py') @ChangedPath
            if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
            $affected = $json | ConvertFrom-Json
            if (-not $affected.commands.Count) { throw "No affected tests. Select -Test or -Package explicitly." }
            Write-Host "Edit inputs $($affected.paths -join ', ')"
            $commands = $affected.commands
            # Narrow only plans made entirely of these feature-independent test targets.
            $focused = $true
            foreach ($cmd in $commands) {
                if ($cmd[3] -cnotin $fastTargets -or
                    ($cmd -join ' ') -cne "-p anvl-elaborate --test $($cmd[3]) --features anvl-elaborate/cli") {
                    $focused = $false
                }
            }
            if ($focused) {
                $commands = @(foreach ($cmd in $commands) { ,$cmd[0..3] })
            }
        }
        $mode = if ($Plan) { 'plan only' } else { 'fresh, selected tests only' }
        foreach ($selection in $commands) {
            $scope = 'normal coverage'
            if ($Test -cin $fastTargets -or $focused) {
                $scope = 'both widths'
                if ($selection[3] -ceq 'log003_kernel') {
                    if ($Case) { $scope = 'exact case' }
                    elseif (-not $BothWidths) {
                        $selection += '--', '--skip', '_w32'
                        $scope = 'defer paired _w32 tests'
                    }
                } elseif (-not $BothWidths) {
                    $engines = if ($BothEngines) { 'both' } else { 'reference' }
                    $selection = @('--config', ('env.ANVL_EDIT_W64="{0}"' -f $engines)) + $selection
                    $scope = if ($BothEngines) { 'W64 both engines' } else { 'W64 reference only' }
                } else {
                    $scope = 'both widths and engines'
                }
            }
            Write-Host "Edit ($mode, $scope) cargo test --locked $selection"
            if ($Plan) { continue }
            # Libtest also exits zero when the filter matches nothing or only ignored tests.
            $hasPass = $false
            & cargo test --locked @selection | ForEach-Object {
                $_
                if ($_ -cmatch '^test result: ok\. [1-9][0-9]* passed;') { $hasPass = $true }
            }
            if ($LASTEXITCODE -ne 0) { Reset-SlowTestPasses; exit $LASTEXITCODE }
            if (-not $hasPass) {
                Reset-SlowTestPasses
                [Console]::Error.WriteLine("No passing tests found. Check the target and exact case name.")
                exit 1
            }
        }
    } finally { Pop-Location }
    exit 0
}
if ($Test -or $Package -or $Case -or $ChangedPath -or $Plan -or $BothWidths -or $BothEngines) {
    throw "Selectors, -BothEngines, -BothWidths and -Plan require -Level Edit."
}

# A slow-test hit cannot establish advisory freshness.
& (Join-Path $repoRoot 'tools/supply-chain-check.ps1') -AuditOnly

$milestone = $Level -eq 'Milestone'
if ($milestone) {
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
}

$allowReuse = $ReuseSlowTests -and -not $env:CI
$prime = $milestone -and -not $env:CI
$policy = if ($allowReuse) { "local SHA-256 reuse enabled" }
          elseif ($prime) { "fresh, recording eligible passes for local repeats" }
          else { "fresh" }
Write-Host "$Level ($policy) fmt, clippy, workspace tests, CLI build and both scoreboards"
$shared = [Diagnostics.Stopwatch]::new()
$previousNativePreference = $PSNativeCommandUseErrorActionPreference
Push-Location $repoRoot
try {
    $PSNativeCommandUseErrorActionPreference = $false
    # Milestone verifies progress through design-check.ps1.
    if (-not $milestone) { & (Join-Path $repoRoot "tools/progress.ps1") -Verify }
    $shared.Start()
    & cargo fmt --all -- --check
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

    & cargo clippy --workspace --all-targets --locked --features anvl-elaborate/cli -- -D warnings
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

    $testOptions = @('test', '--workspace', '--locked', '--features', 'anvl-elaborate/cli')
    $targets = @('--all-targets')
    $pending = @{}
    if ($allowReuse -or $prime) {
        [string]$generation = if (Test-Path -LiteralPath $generationFile -PathType Leaf) {
            Get-Content -LiteralPath $generationFile -Raw
        }
        if ($generation -cnotmatch '\A[0-9a-f]{32}\z') {
            Write-Host "Missing or invalid slow-test generation. Running all targets."
            Reset-SlowTestPasses
            $generation = Get-Content -LiteralPath $generationFile -Raw
            $allowReuse = $false
        }
        # Only deterministic suites with embedded inputs. Keep tests of
        # scheduling, subprocesses and external files on the fresh path.
        $eligible = @('array_access', 'decoder_costs', 'log003_kernel',
                      'log_application', 'log_output_capacity', 'source_functions')
        function Get-TestExecutables([string[]]$Selection) {
            & cargo @testOptions @Selection --no-run --message-format=json-render-diagnostics |
                ConvertFrom-Json | Where-Object { $_.profile.test -and $_.executable }
            if ($LASTEXITCODE -ne 0) { Reset-SlowTestPasses; exit $LASTEXITCODE }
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
            if ($allowReuse -and (Test-Path -LiteralPath $stamp -PathType Leaf) -and
                (Get-Content -LiteralPath $stamp -Raw) -ceq "$hash $generation") {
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
    if ($LASTEXITCODE -ne 0) { Reset-SlowTestPasses; exit $LASTEXITCODE }
    foreach ($path in $pending.Keys) {
        if ((Get-FileHash -LiteralPath $path -Algorithm SHA256).Hash -ceq $pending[$path]) {
            Set-Content -LiteralPath "$path.passed.sha256" -Value "$($pending[$path]) $generation" -NoNewline -Encoding ascii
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
        # The lowered interpreter also reports double frees, dangling reads and leaks.
        $scoreboard = & $python $runner $binary --compare-ssa --compare-lowered --dir (Join-Path $repoRoot $corpus)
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
    if ($settledExit -ne 0) { exit $settledExit }
} finally {
    $shared.Stop()
    $PSNativeCommandUseErrorActionPreference = $previousNativePreference
    Pop-Location
    Write-Host ("Shared checks elapsed (fmt through scoreboards) {0:N3}s" -f $shared.Elapsed.TotalSeconds)
}
if (-not $milestone) { exit 0 }

Write-Host "Milestone continuing with full assurance"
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

& (Join-Path $repoRoot "experiments/verified-change-001/check.ps1") -PassThru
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

# The constant-engine and pattern-usefulness checks above run their independent models.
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

& pwsh -NoProfile -File (Join-Path $repoRoot "tools/supply-chain-check.tests.ps1")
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
