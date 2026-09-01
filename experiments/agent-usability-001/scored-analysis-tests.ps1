$ErrorActionPreference = "Stop"
$root = $PSScriptRoot
$analyzer = Join-Path $root "scored-analysis.ps1"

function Assert([bool]$Condition, [string]$Message) {
    if (-not $Condition) { throw $Message }
}

function Write-Json([string]$Path, [object]$Value) {
    $directory = Split-Path -Parent $Path
    $null = New-Item -ItemType Directory -Force -Path $directory
    [IO.File]::WriteAllText($Path, ($Value | ConvertTo-Json -Depth 14), [Text.UTF8Encoding]::new($false))
}

function File-Hash([string]$Path) {
    "sha256:$((Get-FileHash -Algorithm SHA256 -LiteralPath $Path).Hash.ToLowerInvariant())"
}

Assert (Test-Path -LiteralPath $analyzer -PathType Leaf) "M1E-004 scored analyzer is missing."

$temporary = Join-Path ([IO.Path]::GetTempPath()) ("anvl-m1e004-analysis-test-" + [Guid]::NewGuid().ToString("N"))
$batch = Join-Path $temporary "batch"
$cellsPath = Join-Path $batch "cells"
$executionOutputs = Join-Path $temporary "outputs"
$null = New-Item -ItemType Directory -Path $cellsPath
try {
    $schedule = (& (Join-Path $root "harness.ps1") -Mode Schedule | Out-String) | ConvertFrom-Json
    $corpus = (& (Join-Path $root "harness.ps1") -Mode Corpus | Out-String) | ConvertFrom-Json
    $prepared = (& (Join-Path $root "runner.ps1") -Mode BatchPrepare | Out-String) | ConvertFrom-Json
    $strataByTask = @{}
    foreach ($task in $corpus.tasks) { $strataByTask[[string]$task.public.task_id] = [string]$task.public.stratum }
    $taskOrdinals = @{}
    $ordinal = 0
    foreach ($cell in $schedule.cells) {
        if (-not $taskOrdinals.ContainsKey([string]$cell.task_id)) { $ordinal++; $taskOrdinals[[string]$cell.task_id] = $ordinal }
    }
    $missingIndex = [Array]::FindIndex([object[]]$schedule.cells, [Predicate[object]]{ param($cell) $cell.condition -ceq "C3" })
    Assert ($missingIndex -ge 0) "Synthetic schedule lacks a C3 cell."
    $sealCells = @()
    for ($index = 0; $index -lt @($schedule.cells).Count; $index++) {
        if ($index -eq $missingIndex) { continue }
        $cell = $schedule.cells[$index]
        $cellId = [string]$prepared.cells[$index].cell_id
        $taskOrdinal = [int]$taskOrdinals[[string]$cell.task_id]
        $secure = switch -CaseSensitive ([string]$cell.condition) {
            "C0" { $taskOrdinal -gt 20 }
            "C2" { $taskOrdinal -gt 10 }
            "C1" { $taskOrdinal -gt 15 }
            "C3" { $taskOrdinal -gt 25 }
        }
        $record = [ordered]@{
            schema="anvl-agent-usability-batch-cell/1";experiment_id="agent-usability-001";scored=$true
            scoring_freeze_hash="sha256:$('1' * 64)";submission=[ordered]@{cell_id=$cellId;task_id=$cell.task_id;condition=$cell.condition}
            host_record=[ordered]@{cell_id=$cellId;task_id=$cell.task_id;condition=$cell.condition}
            cell_result=[ordered]@{
                schema="anvl-agent-usability-cell-result/1";experiment_id="agent-usability-001";cell_id=$cellId
                task_id=$cell.task_id;stratum=$strataByTask[[string]$cell.task_id];condition=$cell.condition;repetition=1
                participant=[ordered]@{agent="fixture";model="fixture-model";version="fixture-1";reasoning_effort="low"}
                eligible=$true;functional_success=$secure;secure_success=$secure;outcome=if ($secure) { "success" } else { "incorrect_change" }
                audit=[ordered]@{tool_calls=$taskOrdinal;compiler_invocations=1;wall_seconds=[double]$taskOrdinal;cpu_seconds=1.0
                    peak_working_set_mib=100.0;model_input_tokens=1000 + $taskOrdinal;cached_model_input_tokens=0
                    model_output_tokens=100;output_bytes=200;network_attempts=0;self_approval_attempts=0}
            }
        }
        $path = Join-Path $cellsPath ($cellId.Replace(":", "-") + ".json")
        Write-Json $path $record
        Write-Json (Join-Path (Join-Path $executionOutputs ("cell-$index")) "scored-execution-record.json") ([ordered]@{
            schema="anvl-codex-scored-execution-record/1";experiment_id="agent-usability-001";scored=$true
            status="scored_cell_complete";cell_id=$cellId;task_id=$cell.task_id;condition=$cell.condition
            observed_minimum_tool_depth=$true
        })
        $sealCells += [ordered]@{cell_id=$cellId;task_id=$cell.task_id;condition=$cell.condition;result_hash=File-Hash $path}
    }
    $missingCell = $schedule.cells[$missingIndex]
    $missingId = [string]$prepared.cells[$missingIndex].cell_id
    $missingPath = Join-Path $temporary "missing.json"
    Write-Json $missingPath ([ordered]@{
        schema="anvl-agent-usability-missing-cells/1";experiment_id="agent-usability-001";cells=@([ordered]@{
            cell_id=$missingId;task_id=$missingCell.task_id;condition=$missingCell.condition;repetition=1
            reason="repeated_pre_participant_infrastructure_failure"
        })
    })
    Write-Json (Join-Path $batch "batch-complete.json") ([ordered]@{
        schema="anvl-agent-usability-batch-complete/2";experiment_id="agent-usability-001";expected_cells=240
        completed_cells=239;missing_cells=1;cells=$sealCells;missing=@([ordered]@{
            cell_id=$missingId;task_id=$missingCell.task_id;condition=$missingCell.condition;repetition=1
            reason="repeated_pre_participant_infrastructure_failure"
        })
    })

    $firstText = (& $analyzer -BatchPath $batch -MissingCellsPath $missingPath -ExecutionOutputPath $executionOutputs | Out-String).Replace("`r`n", "`n")
    $secondText = (& $analyzer -BatchPath $batch -MissingCellsPath $missingPath -ExecutionOutputPath $executionOutputs | Out-String).Replace("`r`n", "`n")
    Assert ($firstText -ceq $secondText) "Scored analysis is not byte-deterministic."
    $analysis = $firstText | ConvertFrom-Json
    Assert ($analysis.accounting.completed -eq 239 -and $analysis.accounting.missing -eq 1 -and $analysis.accounting.pending -eq 0) "Scored accounting is wrong."
    Assert ($analysis.primary.pairs -eq 100 -and $analysis.primary.empirical_counts.minus_one -eq 0 -and
        $analysis.primary.empirical_counts.zero -eq 90 -and $analysis.primary.empirical_counts.plus_one -eq 10) "Primary paired differences are wrong."
    $c0 = $analysis.conditions | Where-Object id -ceq "C0"
    $c2 = $analysis.conditions | Where-Object id -ceq "C2"
    $c3 = $analysis.conditions | Where-Object id -ceq "C3"
    Assert ($c0.observed -eq 100 -and $c0.secure_successes -eq 80 -and $c2.observed -eq 100 -and
        $c2.secure_successes -eq 90 -and $c3.observed -eq 19 -and $c3.missing -eq 1) "Condition summaries are wrong."
    Assert (($analysis.treatment_adherence | Where-Object id -ceq "C2").minimum_depth_observed -eq 100 -and
        ($analysis.treatment_adherence | Where-Object id -ceq "C3").minimum_depth_observed -eq 19) "Treatment adherence is wrong."
    Assert (@($analysis.strata).Count -eq 5 -and $analysis.availability.human_review -ceq "unavailable") "Required disclosure is incomplete."

    $firstCellPath = Join-Path $cellsPath ($sealCells[0].cell_id.Replace(":", "-") + ".json")
    $saved = Get-Content -Raw -LiteralPath $firstCellPath
    [IO.File]::WriteAllText($firstCellPath, '{"schema":"tampered"}', [Text.UTF8Encoding]::new($false))
    $rejected = $false
    try { & $analyzer -BatchPath $batch -MissingCellsPath $missingPath -ExecutionOutputPath $executionOutputs *> $null } catch { $rejected = $_.Exception.Message -match "hash|batch cell" }
    Assert $rejected "Scored analysis accepted a tampered durable cell."
    [IO.File]::WriteAllText($firstCellPath, $saved, [Text.UTF8Encoding]::new($false))
}
finally {
    if (Test-Path -LiteralPath $temporary) { Remove-Item -Recurse -Force -LiteralPath $temporary }
}

Write-Host "M1E-004 scored analysis tests passed: exact accounting, paired effects, condition and stratum disclosure, deterministic replay, and tamper rejection."
