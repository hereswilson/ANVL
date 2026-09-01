param(
    [Parameter(Mandatory = $true)]
    [ValidateSet("Plan", "Run")]
    [string]$Mode,
    [Parameter(Mandatory = $true)]
    [string]$Model,
    [string]$ReasoningEffort = "low",
    [string]$CliPath = "codex",
    [string[]]$CliPrefixArguments = @(),
    [Parameter(Mandatory = $true)]
    [string]$McpPath,
    [Parameter(Mandatory = $true)]
    [string]$BatchPath,
    [Parameter(Mandatory = $true)]
    [string]$OutputPath,
    [string]$MissingCellsPath,
    [string]$LauncherPath,
    [string]$RunnerPath,
    [ValidateRange(1, 240)]
    [int]$CellLimit = 12,
    [switch]$ExecuteScoredRollout
)

$ErrorActionPreference = "Stop"
$root = $PSScriptRoot
$repoRoot = Split-Path -Parent (Split-Path -Parent $root)
$harnessPath = Join-Path $root "harness.ps1"
$freezePath = Join-Path $root "scoring-freeze.json"
if ([string]::IsNullOrWhiteSpace($LauncherPath)) { $LauncherPath = Join-Path $root "codex-launcher.ps1" }
if ([string]::IsNullOrWhiteSpace($RunnerPath)) { $RunnerPath = Join-Path $root "runner.ps1" }

function Assert([bool]$Condition, [string]$Message) {
    if (-not $Condition) { throw $Message }
}

function Sha256([string]$Text) {
    "sha256:$([Convert]::ToHexString([Security.Cryptography.SHA256]::HashData([Text.Encoding]::UTF8.GetBytes($Text))).ToLowerInvariant())"
}

function File-Hash([string]$Path) {
    "sha256:$((Get-FileHash -Algorithm SHA256 -LiteralPath $Path).Hash.ToLowerInvariant())"
}

function Json([object]$Value) {
    $Value | ConvertTo-Json -Depth 12
}

function Write-DurableNew([string]$Path, [string]$Text) {
    $directory = Split-Path -Parent $Path
    $null = New-Item -ItemType Directory -Force -Path $directory
    $temporary = Join-Path $directory ("." + [IO.Path]::GetFileName($Path) + "." + [Guid]::NewGuid().ToString("N") + ".tmp")
    try {
        $bytes = [Text.UTF8Encoding]::new($false).GetBytes($Text)
        $stream = [IO.FileStream]::new($temporary, [IO.FileMode]::CreateNew, [IO.FileAccess]::Write, [IO.FileShare]::None, 4096, [IO.FileOptions]::WriteThrough)
        try { $stream.Write($bytes, 0, $bytes.Length); $stream.Flush($true) } finally { $stream.Dispose() }
        [IO.File]::Move($temporary, $Path, $false)
    }
    finally {
        if (Test-Path -LiteralPath $temporary) { [IO.File]::Delete($temporary) }
    }
}

function Batch-Cell-Path([string]$BatchRoot, [string]$CellId) {
    Join-Path (Join-Path $BatchRoot "cells") ($CellId.Replace(":", "-") + ".json")
}

function Read-Batch-Cell([object]$Cell, [string]$CellId, [string]$Path, [string]$FreezeHash) {
    Assert (Test-Path -LiteralPath $Path -PathType Leaf) "Missing durable batch cell: $Path"
    $record = Get-Content -Raw -LiteralPath $Path | ConvertFrom-Json
    Assert ($record.schema -ceq "anvl-agent-usability-batch-cell/1" -and
        $record.experiment_id -ceq "agent-usability-001" -and $record.scored -eq $true -and
        $record.scoring_freeze_hash -ceq $FreezeHash) "Invalid durable batch cell envelope: $Path"
    foreach ($part in @($record.submission, $record.host_record, $record.cell_result)) {
        Assert ($part.cell_id -ceq $CellId -and $part.task_id -ceq [string]$Cell.task_id -and
            $part.condition -ceq [string]$Cell.condition) "Durable batch cell identity mismatch: $Path"
    }
    $record
}

if ($Mode -ceq "Run") {
    Assert $ExecuteScoredRollout "Run mode requires the explicit -ExecuteScoredRollout switch."
}

foreach ($required in @($harnessPath, $freezePath, $LauncherPath, $RunnerPath, $McpPath)) {
    Assert (Test-Path -LiteralPath $required -PathType Leaf) "Required batch-controller file is missing: $required"
}

$freeze = Get-Content -Raw -LiteralPath $freezePath | ConvertFrom-Json
Assert ($freeze.schema -ceq "anvl-agent-usability-scoring-freeze/1" -and
    $freeze.status -ceq "ready_unscored" -and -not $freeze.scored) "Scoring freeze is not ready and unscored."
foreach ($property in $freeze.files.PSObject.Properties) {
    $artifact = Join-Path $repoRoot $property.Name
    Assert (Test-Path -LiteralPath $artifact -PathType Leaf) "Frozen scoring artifact is missing: $($property.Name)"
    Assert ((File-Hash $artifact) -ceq [string]$property.Value) "Frozen scoring artifact changed: $($property.Name)"
}
$oracleBinary = Join-Path $repoRoot ([string]$freeze.platform_binaries.windows_hidden_oracle.path)
Assert (Test-Path -LiteralPath $oracleBinary -PathType Leaf) "Frozen Windows hidden-oracle binary is missing."
Assert ((File-Hash $oracleBinary) -ceq [string]$freeze.platform_binaries.windows_hidden_oracle.sha256) "Frozen Windows hidden-oracle binary changed."
$freezeHash = File-Hash $freezePath
Assert ((File-Hash $LauncherPath) -ceq [string]$freeze.files.'experiments/agent-usability-001/codex-launcher.ps1') "Batch controller is not using the frozen launcher."
Assert ((File-Hash $RunnerPath) -ceq [string]$freeze.files.'experiments/agent-usability-001/runner.ps1') "Batch controller is not using the frozen runner."

$scheduleText = (& $harnessPath -Mode Schedule | Out-String).Replace("`r`n", "`n")
$schedule = $scheduleText | ConvertFrom-Json
$metadata = Get-Content -Raw -LiteralPath (Join-Path $root "preregistration-metadata.json") | ConvertFrom-Json
$scheduleHash = Sha256 $scheduleText
Assert ($schedule.schema -ceq "anvl-agent-usability-schedule/1" -and
    $schedule.experiment_id -ceq "agent-usability-001" -and @($schedule.cells).Count -eq 240 -and
    $scheduleHash -ceq [string]$metadata.generated_artifacts.schedule_stdout_hash) "Canonical frozen 240-cell schedule changed."

$conditionDepth = @{ C0 = "ordinary"; C1 = "semantic"; C2 = "workflow"; C3 = "raw" }
$identities = [Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)
$cellInfos = [Collections.Generic.List[object]]::new()
$preparedSchedule = (& $RunnerPath -Mode BatchPrepare | Out-String) | ConvertFrom-Json
Assert ($preparedSchedule.schema -ceq "anvl-agent-usability-prepared-schedule/1" -and
    @($preparedSchedule.cells).Count -eq 240) "Runner did not prepare the canonical 240-cell schedule."
$index = 0
foreach ($cell in $schedule.cells) {
    Assert ([string]$cell.condition -cin @("C0", "C1", "C2", "C3") -and [int]$cell.repetition -eq 1) "Invalid canonical schedule cell."
    $key = "$($cell.task_id)/$($cell.condition)/$($cell.repetition)"
    Assert ($identities.Add($key)) "Duplicate canonical schedule cell: $key"
    $prepared = $preparedSchedule.cells[$index]
    Assert ($prepared.task_id -ceq [string]$cell.task_id -and $prepared.condition -ceq [string]$cell.condition -and
        [int]$prepared.repetition -eq 1 -and [string]$prepared.cell_id -cmatch '^sha256:[0-9a-f]{64}$') "Runner returned an invalid prepared cell for $key."
    $cellInfos.Add([ordered]@{
        index = $index
        schedule = $cell
        cell_id = [string]$prepared.cell_id
        batch_cell_path = Batch-Cell-Path ([IO.Path]::GetFullPath($BatchPath)) ([string]$prepared.cell_id)
    })
    $index++
}

$batchRoot = [IO.Path]::GetFullPath($BatchPath)
$outputRoot = [IO.Path]::GetFullPath($OutputPath)
$missingByCell = @{}
$missingManifestHash = $null
if (-not [string]::IsNullOrWhiteSpace($MissingCellsPath)) {
    Assert (Test-Path -LiteralPath $MissingCellsPath -PathType Leaf) "Missing-cell manifest does not exist."
    $missingManifest = Get-Content -Raw -LiteralPath $MissingCellsPath | ConvertFrom-Json
    Assert ($missingManifest.schema -ceq "anvl-agent-usability-missing-cells/1" -and
        $missingManifest.experiment_id -ceq "agent-usability-001" -and
        $missingManifest.scoring_freeze_hash -ceq $freezeHash -and
        $missingManifest.mcp_binary_hash -ceq (File-Hash $McpPath)) "Missing-cell manifest identity is invalid."
    foreach ($missing in @($missingManifest.cells)) {
        $matching = @($cellInfos | Where-Object { $_.cell_id -ceq [string]$missing.cell_id })
        Assert ($matching.Count -eq 1 -and $matching[0].schedule.task_id -ceq [string]$missing.task_id -and
            $matching[0].schedule.condition -ceq [string]$missing.condition -and [int]$missing.repetition -eq 1 -and
            $missing.reason -ceq "repeated_pre_participant_infrastructure_failure" -and
            -not $missingByCell.ContainsKey([string]$missing.cell_id) -and @($missing.attempts).Count -eq 2) "Missing-cell record is invalid."
        foreach ($attempt in @($missing.attempts)) {
            $evidencePath = if ([IO.Path]::IsPathRooted([string]$attempt.evidence_path)) {
                [string]$attempt.evidence_path
            }
            else { Join-Path $repoRoot ([string]$attempt.evidence_path) }
            Assert ([int]$attempt.attempt -in @(1, 2) -and
                $attempt.phase -ceq "before_participant_launch" -and $attempt.participant_received -eq $false -and
                $attempt.failure -ceq "raw_context_generator_exit_1_parse_failed" -and
                (Test-Path -LiteralPath $evidencePath -PathType Leaf) -and
                $attempt.evidence_hash -ceq (File-Hash $evidencePath)) "Missing-cell attempt evidence is invalid."
        }
        Assert ((@($missing.attempts | Select-Object -ExpandProperty attempt | Sort-Object -Unique) -join ",") -ceq "1,2") "Missing-cell attempts must be exactly one and two."
        Assert (-not (Test-Path -LiteralPath $matching[0].batch_cell_path -PathType Leaf)) "A completed scored cell cannot be reclassified as missing."
        $missingByCell[[string]$missing.cell_id] = $missing
    }
    Assert ($missingByCell.Count -gt 0) "Missing-cell manifest is empty."
    $missingManifestHash = File-Hash $MissingCellsPath
}
$completedBefore = 0
foreach ($info in $cellInfos) {
    if (Test-Path -LiteralPath $info.batch_cell_path -PathType Leaf) {
        $null = Read-Batch-Cell $info.schedule $info.cell_id $info.batch_cell_path $freezeHash
        $completedBefore++
    }
}
$accountedBefore = $completedBefore + $missingByCell.Count

if ($Mode -ceq "Plan") {
    [ordered]@{
        schema = "anvl-agent-usability-batch-progress/1"
        experiment_id = "agent-usability-001"
        status = if ($accountedBefore -eq 240) { if ($missingByCell.Count -eq 0) { "complete" } else { "complete_with_missing" } } else { "planned" }
        total = 240
        completed = $completedBefore
        missing = $missingByCell.Count
        pending = 240 - $accountedBefore
        attempted = 0
        schedule_hash = $scheduleHash
        scoring_freeze_hash = $freezeHash
    } | ConvertTo-Json -Depth 8
    exit 0
}

$null = New-Item -ItemType Directory -Force -Path $batchRoot
$lockPath = Join-Path $batchRoot "controller.lock"
$lock = $null
try {
    try {
        $lock = [IO.FileStream]::new($lockPath, [IO.FileMode]::OpenOrCreate, [IO.FileAccess]::ReadWrite, [IO.FileShare]::None)
    }
    catch { throw "Another batch controller holds the durable batch lock." }

    $cliResolvedPath = (Get-Command $CliPath -ErrorAction Stop).Source
    $gitRevision = (& git rev-parse HEAD 2>&1 | Out-String).Trim()
    Assert ($LASTEXITCODE -eq 0 -and $gitRevision -cmatch '^[0-9a-f]{40}$') "Could not bind the batch to a Git revision."
    $controllerIdentity = [ordered]@{
        schema = "anvl-agent-usability-batch-controller/2"
        experiment_id = "agent-usability-001"
        git_revision = $gitRevision
        controller_hash = File-Hash $PSCommandPath
        schedule_hash = $scheduleHash
        scoring_freeze_hash = $freezeHash
        launcher_hash = File-Hash $LauncherPath
        runner_hash = File-Hash $RunnerPath
        mcp_binary_hash = File-Hash $McpPath
        cli_binary_hash = File-Hash $cliResolvedPath
        cli_path = $cliResolvedPath
        cli_prefix_arguments = @($CliPrefixArguments)
        model = $Model
        reasoning_effort = $ReasoningEffort
        batch_path = $batchRoot
        output_path = $outputRoot
        missing_cells_hash = $missingManifestHash
    }
    $controllerText = Json $controllerIdentity
    $controllerPath = Join-Path $batchRoot "controller.json"
    if (Test-Path -LiteralPath $controllerPath -PathType Leaf) {
        Assert ((Get-Content -Raw -LiteralPath $controllerPath) -ceq $controllerText) "Existing durable batch controller identity does not match this run."
    }
    else { Write-DurableNew $controllerPath $controllerText }

    $attempted = 0
    foreach ($info in $cellInfos) {
        if (Test-Path -LiteralPath $info.batch_cell_path -PathType Leaf) {
            $null = Read-Batch-Cell $info.schedule $info.cell_id $info.batch_cell_path $freezeHash
            continue
        }
        if ($missingByCell.ContainsKey($info.cell_id)) { continue }
        if ($attempted -ge $CellLimit) { break }
        $cell = $info.schedule
        $cellOutput = Join-Path $outputRoot ("{0:D3}-{1}-{2}-r{3}" -f ($info.index + 1), $cell.task_id, $cell.condition, $cell.repetition)
        Assert (-not (Test-Path -LiteralPath $cellOutput)) "Incomplete cell output requires operator review before retry: $cellOutput"
        & $LauncherPath -Mode Score -TaskId ([string]$cell.task_id) -Condition ([string]$cell.condition) `
            -Model $Model -ReasoningEffort $ReasoningEffort -ToolDepth $conditionDepth[[string]$cell.condition] `
            -CliPath $CliPath -CliPrefixArguments $CliPrefixArguments -McpPath $McpPath -OutputPath $cellOutput `
            -BatchPath $batchRoot -ScoringFreezePath $freezePath -ExecuteScoredRollout | Out-Null
        $null = Read-Batch-Cell $cell $info.cell_id $info.batch_cell_path $freezeHash
        $attempted++
    }

    $completedAfter = 0
    $sealedCells = [Collections.Generic.List[object]]::new()
    foreach ($info in $cellInfos) {
        if (Test-Path -LiteralPath $info.batch_cell_path -PathType Leaf) {
            $null = Read-Batch-Cell $info.schedule $info.cell_id $info.batch_cell_path $freezeHash
            $completedAfter++
            $sealedCells.Add([ordered]@{
                cell_id = $info.cell_id
                task_id = [string]$info.schedule.task_id
                condition = [string]$info.schedule.condition
                result_hash = File-Hash $info.batch_cell_path
            })
        }
    }
    $accountedAfter = $completedAfter + $missingByCell.Count
    if ($accountedAfter -eq 240) {
        $batchManifestPath = Join-Path $batchRoot "batch.json"
        Assert (Test-Path -LiteralPath $batchManifestPath -PathType Leaf) "Complete cells lack the durable batch manifest."
        $seal = [ordered]@{
            schema = "anvl-agent-usability-batch-complete/2"
            experiment_id = "agent-usability-001"
            expected_cells = 240
            completed_cells = $completedAfter
            missing_cells = $missingByCell.Count
            missing_manifest_hash = $missingManifestHash
            schedule_hash = $scheduleHash
            scoring_freeze_hash = $freezeHash
            controller_identity_hash = File-Hash $controllerPath
            batch_manifest_hash = File-Hash $batchManifestPath
            cells = $sealedCells
            missing = @($missingByCell.Values | ForEach-Object {
                [ordered]@{ cell_id=$_.cell_id;task_id=$_.task_id;condition=$_.condition;repetition=$_.repetition;reason=$_.reason }
            })
        }
        $sealText = Json $seal
        $sealPath = Join-Path $batchRoot "batch-complete.json"
        if (Test-Path -LiteralPath $sealPath -PathType Leaf) {
            Assert ((Get-Content -Raw -LiteralPath $sealPath) -ceq $sealText) "Existing batch seal does not match the durable batch cells."
        }
        else { Write-DurableNew $sealPath $sealText }
    }

    [ordered]@{
        schema = "anvl-agent-usability-batch-progress/1"
        experiment_id = "agent-usability-001"
        status = if ($accountedAfter -eq 240) { if ($missingByCell.Count -eq 0) { "complete" } else { "complete_with_missing" } } else { "paused" }
        total = 240
        completed_before = $completedBefore
        attempted = $attempted
        completed = $completedAfter
        missing = $missingByCell.Count
        pending = 240 - $accountedAfter
        schedule_hash = $scheduleHash
        scoring_freeze_hash = $freezeHash
    } | ConvertTo-Json -Depth 8
}
finally {
    if ($null -ne $lock) { $lock.Dispose() }
}
