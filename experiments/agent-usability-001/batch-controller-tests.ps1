$ErrorActionPreference = "Stop"
$root = $PSScriptRoot
$controller = Join-Path $root "batch-controller.ps1"

function Assert([bool]$Condition, [string]$Message) {
    if (-not $Condition) { throw $Message }
}

function Sha256([string]$Text) {
    "sha256:$([Convert]::ToHexString([Security.Cryptography.SHA256]::HashData([Text.Encoding]::UTF8.GetBytes($Text))).ToLowerInvariant())"
}

function File-Hash([string]$Path) {
    "sha256:$((Get-FileHash -Algorithm SHA256 -LiteralPath $Path).Hash.ToLowerInvariant())"
}

function Write-Json([string]$Path, [object]$Value) {
    $directory = Split-Path -Parent $Path
    $null = New-Item -ItemType Directory -Force -Path $directory
    [IO.File]::WriteAllText($Path, ($Value | ConvertTo-Json -Depth 12), [Text.UTF8Encoding]::new($false))
}

function Cell-Id([object]$Cell) {
    [string]$script:preparedByKey["$($Cell.task_id)/$($Cell.condition)/$($Cell.repetition)"]
}

Assert (Test-Path -LiteralPath $controller -PathType Leaf) "M1E-004 batch controller is missing."
$parseErrors = $null
$controllerAst = [Management.Automation.Language.Parser]::ParseFile($controller, [ref]$null, [ref]$parseErrors)
$cellLimitParameter = @($controllerAst.ParamBlock.Parameters | Where-Object { $_.Name.VariablePath.UserPath -ceq "CellLimit" })
Assert ($parseErrors.Count -eq 0 -and $cellLimitParameter.Count -eq 1 -and
    $cellLimitParameter[0].DefaultValue.Extent.Text -ceq "12") "CellLimit must default to one complete 12-cell task family."

$temporary = Join-Path ([IO.Path]::GetTempPath()) ("anvl-m1e004-batch-controller-test-" + [Guid]::NewGuid().ToString("N"))
$null = New-Item -ItemType Directory -Path $temporary
try {
    $fakeCodex = Join-Path $temporary "fake-codex.ps1"
    $fakeCodexSource = @'
[CmdletBinding(PositionalBinding = $false)]
param(
    [Parameter(Mandatory = $true)][string]$CapturePath,
    [Parameter(ValueFromRemainingArguments = $true)][string[]]$Remaining
)
if ($Remaining.Count -eq 1 -and $Remaining[0] -ceq "--version") {
    Write-Output "codex-cli batch-fixture-1"
    exit 0
}
if ($Remaining.Count -eq 3 -and $Remaining[0] -ceq "debug" -and $Remaining[1] -ceq "models" -and $Remaining[2] -ceq "--bundled") {
    Write-Output '{"models":[{"slug":"fixture-model"}]}'
    exit 0
}
$null = [Console]::In.ReadToEnd()
$outputIndex = [Array]::IndexOf($Remaining, "--output-last-message")
if ($outputIndex -lt 0) { throw "fixture did not receive an output path" }
$messagePath = $Remaining[$outputIndex + 1]
$capture = [ordered]@{last_message_path=$messagePath;argv=@($Remaining)} | ConvertTo-Json -Depth 6 -Compress
[IO.File]::AppendAllText($CapturePath, "$capture`n", [Text.UTF8Encoding]::new($false))
[IO.File]::WriteAllText($messagePath, '{"kind":"source_change","source":"module task; fn main() -> u8 !{} { 7_u8 }","answer":null,"reason_code":null}', [Text.UTF8Encoding]::new($false))
Write-Output '{"type":"thread.started","thread_id":"batch-fixture"}'
Write-Output '{"type":"turn.completed","usage":{"input_tokens":10,"cached_input_tokens":0,"output_tokens":10}}'
exit 0
'@
    [IO.File]::WriteAllText($fakeCodex, $fakeCodexSource, [Text.UTF8Encoding]::new($false))
    & cargo build -q -p anvl-service --bin anvl-benchmark-mcp --locked --offline
    Assert ($LASTEXITCODE -eq 0) "Could not build the frozen bounded MCP adapter."
    $mcp = Join-Path (Split-Path -Parent (Split-Path -Parent $root)) "target/debug/anvl-benchmark-mcp.exe"
    $capture = Join-Path $temporary "invocations.jsonl"

    $batch = Join-Path $temporary "batch"
    $outputs = Join-Path $temporary "outputs"
    $common = @{
        Model = "fixture-model"; ReasoningEffort = "low"; CliPath = (Get-Command pwsh).Source
        CliPrefixArguments = @("-NoProfile", "-File", $fakeCodex, "-CapturePath", $capture)
        McpPath = $mcp; BatchPath = $batch; OutputPath = $outputs
    }

    $rejected = $false
    try { & $controller -Mode Run @common *> $null } catch { $rejected = $_.Exception.Message -match "ExecuteScoredRollout" }
    Assert $rejected "Batch execution did not require the explicit scored-rollout switch."
    Assert (-not (Test-Path -LiteralPath $capture)) "A participant ran before explicit authorization."

    $plan = (& $controller -Mode Plan @common | Out-String) | ConvertFrom-Json
    Assert ($plan.total -eq 240 -and $plan.completed -eq 0 -and $plan.pending -eq 240 -and $plan.attempted -eq 0) "Canonical empty-batch plan is wrong."
    Assert (-not (Test-Path -LiteralPath $batch)) "Planning mutated durable batch state."

    $schedule = (& (Join-Path $root "harness.ps1") -Mode Schedule | Out-String) | ConvertFrom-Json
    $prepared = (& (Join-Path $root "runner.ps1") -Mode BatchPrepare | Out-String) | ConvertFrom-Json
    $script:preparedByKey = @{}
    foreach ($cell in $prepared.cells) { $script:preparedByKey["$($cell.task_id)/$($cell.condition)/$($cell.repetition)"] = $cell.cell_id }
    $freezeHash = "sha256:$((Get-FileHash -Algorithm SHA256 -LiteralPath (Join-Path $root "scoring-freeze.json")).Hash.ToLowerInvariant())"
    foreach ($cell in @($schedule.cells | Select-Object -Skip 4)) {
        $cellId = Cell-Id $cell
        Write-Json (Join-Path (Join-Path $batch "cells") ($cellId.Replace(":", "-") + ".json")) ([ordered]@{
            schema="anvl-agent-usability-batch-cell/1";experiment_id="agent-usability-001";scored=$true;scoring_freeze_hash=$freezeHash
            submission=[ordered]@{cell_id=$cellId;task_id=$cell.task_id;condition=$cell.condition}
            host_record=[ordered]@{cell_id=$cellId;task_id=$cell.task_id;condition=$cell.condition}
            cell_result=[ordered]@{cell_id=$cellId;task_id=$cell.task_id;condition=$cell.condition}
        })
    }

    $paused = (& $controller -Mode Run @common -CellLimit 2 -ExecuteScoredRollout | Out-String) | ConvertFrom-Json
    $calls = @(Get-Content -LiteralPath $capture | ForEach-Object { $_ | ConvertFrom-Json })
    Assert ($paused.status -ceq "paused" -and $paused.completed_before -eq 236 -and $paused.attempted -eq 2 -and $paused.pending -eq 2) "Bounded first run did not pause with exact progress."
    Assert ($calls.Count -eq 2 -and $calls[0].last_message_path -match '001-DR01-V1-C0-r1' -and
        $calls[1].last_message_path -match '002-DR01-V1-C2-r1') "Schedule order or C0/C2 condition mapping changed."
    Assert (Test-Path -LiteralPath (Join-Path $batch "controller.json")) "Immutable controller identity was not stored."

    $complete = (& $controller -Mode Run @common -CellLimit 2 -ExecuteScoredRollout | Out-String) | ConvertFrom-Json
    $calls = @(Get-Content -LiteralPath $capture | ForEach-Object { $_ | ConvertFrom-Json })
    Assert ($complete.status -ceq "complete" -and $complete.completed -eq 240 -and $complete.pending -eq 0 -and
        $calls.Count -eq 4 -and $calls[2].last_message_path -match '003-DR01-V1-C1-r1' -and
        $calls[3].last_message_path -match '004-DR01-V1-C3-r1') "Resume did not finish the untouched C1/C3 cells."
    Assert (Test-Path -LiteralPath (Join-Path $batch "batch-complete.json")) "Complete batch was not sealed."

    $replay = (& $controller -Mode Run @common -ExecuteScoredRollout | Out-String) | ConvertFrom-Json
    Assert ($replay.status -ceq "complete" -and $replay.attempted -eq 0 -and @(Get-Content -LiteralPath $capture).Count -eq 4) "Completed cells were executed again."

    $missingBatch = Join-Path $temporary "missing-batch"
    $missingOutputs = Join-Path $temporary "missing-outputs"
    $missingCells = Join-Path $missingBatch "cells"
    $null = New-Item -ItemType Directory -Path $missingCells
    Copy-Item -LiteralPath (Join-Path $batch "batch.json") -Destination (Join-Path $missingBatch "batch.json")
    $firstCellId = Cell-Id $schedule.cells[0]
    foreach ($file in @(Get-ChildItem -LiteralPath (Join-Path $batch "cells") -File)) {
        if ($file.Name -cne ($firstCellId.Replace(":", "-") + ".json")) { Copy-Item -LiteralPath $file.FullName -Destination $missingCells }
    }
    $attempts = @()
    foreach ($number in 1..2) {
        $attemptPath = Join-Path $temporary "missing-attempt-$number.json"
        Write-Json $attemptPath ([ordered]@{ attempt=$number; failure="raw_context_generator_exit_1_parse_failed" })
        $attempts += [ordered]@{
            attempt=$number;phase="before_participant_launch";participant_received=$false
            failure="raw_context_generator_exit_1_parse_failed";evidence_path=$attemptPath;evidence_hash=File-Hash $attemptPath
        }
    }
    $missingManifest = Join-Path $temporary "missing-cells.json"
    Write-Json $missingManifest ([ordered]@{
        schema="anvl-agent-usability-missing-cells/1";experiment_id="agent-usability-001";scoring_freeze_hash=$freezeHash
        mcp_binary_hash=File-Hash $mcp;cells=@([ordered]@{
            cell_id=$firstCellId;task_id=$schedule.cells[0].task_id;condition=$schedule.cells[0].condition;repetition=1
            reason="repeated_pre_participant_infrastructure_failure";attempts=$attempts
        })
    })
    $missingCommon = $common.Clone()
    $missingCommon.BatchPath = $missingBatch
    $missingCommon.OutputPath = $missingOutputs
    $missingPlan = (& $controller -Mode Plan @missingCommon -MissingCellsPath $missingManifest | Out-String) | ConvertFrom-Json
    Assert ($missingPlan.status -ceq "complete_with_missing" -and $missingPlan.completed -eq 239 -and
        $missingPlan.missing -eq 1 -and $missingPlan.pending -eq 0) "Planning did not account for the authenticated missing cell."
    $missingComplete = (& $controller -Mode Run @missingCommon -MissingCellsPath $missingManifest -ExecuteScoredRollout | Out-String) | ConvertFrom-Json
    Assert ($missingComplete.status -ceq "complete_with_missing" -and $missingComplete.attempted -eq 0 -and
        $missingComplete.completed -eq 239 -and $missingComplete.missing -eq 1 -and $missingComplete.pending -eq 0) "Run did not seal the complete batch with one missing cell."
    $missingSeal = Get-Content -Raw -LiteralPath (Join-Path $missingBatch "batch-complete.json") | ConvertFrom-Json
    Assert ($missingSeal.schema -ceq "anvl-agent-usability-batch-complete/2" -and $missingSeal.completed_cells -eq 239 -and
        $missingSeal.missing_cells -eq 1 -and $missingSeal.missing_manifest_hash -ceq (File-Hash $missingManifest)) "Missing-cell batch seal is incomplete."

    $identityRejected = $false
    try { & $controller -Mode Run @common -Model "different-model" -ExecuteScoredRollout *> $null } catch { $identityRejected = $_.Exception.Message -match "controller identity" }
    Assert $identityRejected "A different participant condition resumed an existing batch."

    $first = $schedule.cells[0]
    $firstPath = Join-Path (Join-Path $batch "cells") ((Cell-Id $first).Replace(":", "-") + ".json")
    $saved = Get-Content -Raw -LiteralPath $firstPath
    [IO.File]::WriteAllText($firstPath, '{"schema":"tampered"}', [Text.UTF8Encoding]::new($false))
    $tamperRejected = $false
    try { & $controller -Mode Run @common -ExecuteScoredRollout *> $null } catch { $tamperRejected = $_.Exception.Message -match "batch cell|batch seal" }
    Assert $tamperRejected "A tampered completed cell was accepted."
    [IO.File]::WriteAllText($firstPath, $saved, [Text.UTF8Encoding]::new($false))
}
finally {
    if (Test-Path -LiteralPath $temporary) { Remove-Item -Recurse -Force -LiteralPath $temporary }
}

Write-Host "M1E-004 batch controller tests passed: canonical 240-cell planning, explicit execution, bounded resume, exact condition mapping, immutable identity, tamper rejection, and completion sealing."
