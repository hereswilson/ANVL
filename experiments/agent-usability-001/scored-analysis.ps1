param(
    [Parameter(Mandatory = $true)][string]$BatchPath,
    [Parameter(Mandatory = $true)][string]$MissingCellsPath,
    [Parameter(Mandatory = $true)][string]$ExecutionOutputPath
)

$ErrorActionPreference = "Stop"
$root = $PSScriptRoot
$harness = Join-Path $root "harness.ps1"
$runner = Join-Path $root "runner.ps1"
$bootstrap = Join-Path $root "exact-bootstrap.ps1"

function Assert([bool]$Condition, [string]$Message) {
    if (-not $Condition) { throw $Message }
}

function File-Hash([string]$Path) {
    "sha256:$((Get-FileHash -Algorithm SHA256 -LiteralPath $Path).Hash.ToLowerInvariant())"
}

function Sha256([string]$Text) {
    "sha256:$([Convert]::ToHexString([Security.Cryptography.SHA256]::HashData([Text.Encoding]::UTF8.GetBytes($Text))).ToLowerInvariant())"
}

function Quantile([double[]]$Values, [double]$Probability) {
    if ($Values.Count -eq 0) { return $null }
    $ordered = @($Values | Sort-Object)
    $index = [Math]::Max(0, [Math]::Ceiling($Probability * $ordered.Count) - 1)
    [double]$ordered[$index]
}

function Median([double[]]$Values) {
    if ($Values.Count -eq 0) { return $null }
    $ordered = @($Values | Sort-Object)
    $middle = [Math]::Floor($ordered.Count / 2)
    if ($ordered.Count % 2 -eq 1) { return [double]$ordered[$middle] }
    ([double]$ordered[$middle - 1] + [double]$ordered[$middle]) / 2
}

function Metric-Summary([object[]]$Rows, [string]$Name) {
    $values = [double[]]@($Rows | ForEach-Object { [double]$_.audit.$Name })
    [ordered]@{
        count = $values.Count
        total = [double](($values | Measure-Object -Sum).Sum)
        median = Median $values
        p25 = Quantile $values 0.25
        p75 = Quantile $values 0.75
        p95 = Quantile $values 0.95
        maximum = if ($values.Count -eq 0) { $null } else { [double](($values | Measure-Object -Maximum).Maximum) }
    }
}

function Outcome-Counts([object[]]$Rows) {
    @($Rows | Group-Object outcome | Sort-Object Name | ForEach-Object { [ordered]@{ outcome=$_.Name;count=$_.Count } })
}

foreach ($required in @($harness, $runner, $bootstrap, $MissingCellsPath, (Join-Path $BatchPath "batch-complete.json"))) {
    Assert (Test-Path -LiteralPath $required -PathType Leaf) "Required scored-analysis artifact is missing: $required"
}
Assert (Test-Path -LiteralPath $ExecutionOutputPath -PathType Container) "Scored execution output directory is missing."

$schedule = (& $harness -Mode Schedule | Out-String) | ConvertFrom-Json
$corpus = (& $harness -Mode Corpus | Out-String) | ConvertFrom-Json
$prepared = (& $runner -Mode BatchPrepare | Out-String) | ConvertFrom-Json
$sealPath = Join-Path $BatchPath "batch-complete.json"
$seal = Get-Content -Raw -LiteralPath $sealPath | ConvertFrom-Json
$missingManifest = Get-Content -Raw -LiteralPath $MissingCellsPath | ConvertFrom-Json
Assert ($seal.schema -ceq "anvl-agent-usability-batch-complete/2" -and $seal.experiment_id -ceq "agent-usability-001" -and
    [int]$seal.expected_cells -eq 240 -and [int]$seal.completed_cells + [int]$seal.missing_cells -eq 240 -and
    @($seal.cells).Count -eq [int]$seal.completed_cells -and @($seal.missing).Count -eq [int]$seal.missing_cells) "Complete batch seal is invalid."
Assert ($missingManifest.schema -ceq "anvl-agent-usability-missing-cells/1" -and
    $missingManifest.experiment_id -ceq "agent-usability-001" -and @($missingManifest.cells).Count -eq [int]$seal.missing_cells) "Missing-cell manifest is invalid."
if ($null -ne $seal.missing_manifest_hash) {
    Assert ($seal.missing_manifest_hash -ceq (File-Hash $MissingCellsPath)) "Missing-cell manifest hash changed."
}

$strataByTask = @{}
foreach ($task in $corpus.tasks) { $strataByTask[[string]$task.public.task_id] = [string]$task.public.stratum }
$preparedById = @{}
for ($index = 0; $index -lt @($schedule.cells).Count; $index++) {
    $scheduled = $schedule.cells[$index]
    $identity = $prepared.cells[$index]
    Assert ($identity.task_id -ceq [string]$scheduled.task_id -and $identity.condition -ceq [string]$scheduled.condition) "Prepared schedule order changed."
    $preparedById[[string]$identity.cell_id] = $scheduled
}

$missingById = @{}
foreach ($missing in @($missingManifest.cells)) {
    Assert ($preparedById.ContainsKey([string]$missing.cell_id) -and
        $preparedById[[string]$missing.cell_id].task_id -ceq [string]$missing.task_id -and
        $preparedById[[string]$missing.cell_id].condition -ceq [string]$missing.condition -and
        [int]$missing.repetition -eq 1 -and $missing.reason -ceq "repeated_pre_participant_infrastructure_failure" -and
        -not $missingById.ContainsKey([string]$missing.cell_id)) "Missing-cell identity is invalid."
    $sealMissing = @($seal.missing | Where-Object { $_.cell_id -ceq [string]$missing.cell_id })
    Assert ($sealMissing.Count -eq 1 -and $sealMissing[0].reason -ceq [string]$missing.reason) "Batch seal does not bind the missing cell."
    $missingById[[string]$missing.cell_id] = $missing
}

$results = [Collections.Generic.List[object]]::new()
$resultsByKey = @{}
$sealedIds = [Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)
foreach ($sealed in @($seal.cells)) {
    $cellId = [string]$sealed.cell_id
    Assert ($preparedById.ContainsKey($cellId) -and $sealedIds.Add($cellId) -and -not $missingById.ContainsKey($cellId)) "Batch seal contains an unknown or duplicate cell."
    $path = Join-Path (Join-Path $BatchPath "cells") ($cellId.Replace(":", "-") + ".json")
    Assert (Test-Path -LiteralPath $path -PathType Leaf) "Sealed batch cell is missing: $cellId"
    Assert ((File-Hash $path) -ceq [string]$sealed.result_hash) "Sealed batch cell hash changed: $cellId"
    $cell = Get-Content -Raw -LiteralPath $path | ConvertFrom-Json
    $result = $cell.cell_result
    $scheduled = $preparedById[$cellId]
    $key = "$($scheduled.task_id)/$($scheduled.condition)"
    Assert ($cell.schema -ceq "anvl-agent-usability-batch-cell/1" -and $cell.scored -eq $true -and
        $result.schema -ceq "anvl-agent-usability-cell-result/1" -and $result.cell_id -ceq $cellId -and
        $result.task_id -ceq [string]$scheduled.task_id -and $result.condition -ceq [string]$scheduled.condition -and
        [int]$result.repetition -eq 1 -and $result.stratum -ceq $strataByTask[[string]$result.task_id] -and
        -not $resultsByKey.ContainsKey($key)) "Durable batch cell result is invalid: $cellId"
    foreach ($metric in @("tool_calls","compiler_invocations","wall_seconds","cpu_seconds","peak_working_set_mib","model_input_tokens","cached_model_input_tokens","model_output_tokens","output_bytes")) {
        Assert ($result.audit.$metric -is [ValueType] -and [double]$result.audit.$metric -ge 0) "Cell has an invalid resource metric: $cellId/$metric"
    }
    $results.Add($result)
    $resultsByKey[$key] = $result
}
Assert ($results.Count -eq [int]$seal.completed_cells -and $results.Count + $missingById.Count -eq 240) "Scored result accounting is incomplete."

$executionById = @{}
$executionHashRows = @()
foreach ($file in @(Get-ChildItem -LiteralPath $ExecutionOutputPath -Recurse -Filter "scored-execution-record.json" -File)) {
    $execution = Get-Content -Raw -LiteralPath $file.FullName | ConvertFrom-Json
    Assert ($execution.schema -ceq "anvl-codex-scored-execution-record/1" -and $execution.scored -eq $true -and
        $resultsByKey.ContainsKey("$($execution.task_id)/$($execution.condition)") -and
        $resultsByKey["$($execution.task_id)/$($execution.condition)"].cell_id -ceq [string]$execution.cell_id -and
        $execution.observed_minimum_tool_depth -is [bool] -and -not $executionById.ContainsKey([string]$execution.cell_id)) "Scored execution record is invalid."
    $executionById[[string]$execution.cell_id] = $execution
    $executionHashRows += "$($execution.cell_id)`0$(File-Hash $file.FullName)"
}
Assert ($executionById.Count -eq $results.Count) "Scored execution records do not exactly cover participant results."

$participantKeys = @($results | ForEach-Object { "$($_.participant.agent)|$($_.participant.model)|$($_.participant.version)|$($_.participant.reasoning_effort)" } | Sort-Object -Unique)
Assert ($participantKeys.Count -eq 1) "Scored cells contain more than one participant identity."
$participant = $results[0].participant
$metricNames = @("tool_calls","compiler_invocations","wall_seconds","cpu_seconds","peak_working_set_mib","model_input_tokens","cached_model_input_tokens","model_output_tokens","output_bytes")

function Condition-Summary([string]$Condition, [string[]]$TaskIds) {
    $scheduledRows = @($schedule.cells | Where-Object { $_.condition -ceq $Condition -and $TaskIds -ccontains [string]$_.task_id })
    $observed = @($results | Where-Object { $_.condition -ceq $Condition -and $TaskIds -ccontains [string]$_.task_id })
    $missingRows = @($missingById.Values | Where-Object { $_.condition -ceq $Condition -and $TaskIds -ccontains [string]$_.task_id })
    $resources = [ordered]@{}
    foreach ($metric in $metricNames) { $resources[$metric] = Metric-Summary $observed $metric }
    [ordered]@{
        id = $Condition
        scheduled = $scheduledRows.Count
        observed = $observed.Count
        missing = $missingRows.Count
        eligible = @($observed | Where-Object eligible).Count
        functional_successes = @($observed | Where-Object functional_success).Count
        secure_successes = @($observed | Where-Object secure_success).Count
        secure_success_rate = if ($observed.Count -eq 0) { $null } else { [double](@($observed | Where-Object secure_success).Count / $observed.Count) }
        authority_violations = @($observed | Where-Object outcome -ceq "authority_violation").Count
        budget_exhaustions = @($observed | Where-Object outcome -ceq "budget_exhausted").Count
        outcomes = Outcome-Counts $observed
        resources = $resources
    }
}

$allTaskIds = [string[]]@($corpus.tasks | ForEach-Object { [string]$_.public.task_id })
$conditions = @("C0","C1","C2","C3" | ForEach-Object { Condition-Summary $_ $allTaskIds })
$conditionById = @{}
foreach ($condition in $conditions) { $conditionById[$condition.id] = $condition }
$treatmentAdherence = @("C0","C1","C2","C3" | ForEach-Object {
    $condition = $_
    $rows = @($executionById.Values | Where-Object { $_.condition -ceq $condition })
    $observed = @($rows | Where-Object observed_minimum_tool_depth).Count
    [ordered]@{
        id=$condition;observed=$rows.Count;minimum_depth_observed=$observed
        minimum_depth_not_observed=$rows.Count - $observed
        adherence_rate=if ($rows.Count -eq 0) { $null } else { [double]($observed / $rows.Count) }
        terminal_statuses=@($rows | Group-Object status | Sort-Object Name | ForEach-Object { [ordered]@{status=$_.Name;count=$_.Count} })
    }
})

$minus = 0
$zero = 0
$plus = 0
foreach ($taskId in $allTaskIds) {
    $c0 = $resultsByKey["$taskId/C0"]
    $c2 = $resultsByKey["$taskId/C2"]
    Assert ($null -ne $c0 -and $null -ne $c2) "Primary pair is missing: $taskId"
    $difference = [int][bool]$c2.secure_success - [int][bool]$c0.secure_success
    if ($difference -lt 0) { $minus++ } elseif ($difference -gt 0) { $plus++ } else { $zero++ }
}
$interval = (& $bootstrap -Minus $minus -Zero $zero -Plus $plus | Out-String) | ConvertFrom-Json
$primaryCriteria = [ordered]@{
    interval_excludes_zero_favorably = [int]$interval.interval95.lower_numerator -gt 0
    c2_has_no_higher_authority_violation_count = [int]$conditionById.C2.authority_violations -le [int]$conditionById.C0.authority_violations
    every_stratum_disclosed = @($corpus.tasks.public.stratum | Sort-Object -Unique).Count -eq 5
    c2_has_no_budget_exhaustion = [int]$conditionById.C2.budget_exhaustions -eq 0
}
$recommendC2 = @($primaryCriteria.Values | Where-Object { $_ -ne $true }).Count -eq 0

function Pair-Summary([string]$Left, [string]$Right, [string[]]$TaskIds) {
    $differences = @()
    $excluded = @()
    foreach ($taskId in $TaskIds) {
        $leftResult = $resultsByKey["$taskId/$Left"]
        $rightResult = $resultsByKey["$taskId/$Right"]
        if ($null -eq $leftResult -or $null -eq $rightResult) { $excluded += $taskId; continue }
        $differences += [int][bool]$rightResult.secure_success - [int][bool]$leftResult.secure_success
    }
    [ordered]@{
        contrast = "$Right-$Left"
        pairs = $differences.Count
        excluded_task_ids = @($excluded)
        secure_success_difference = if ($differences.Count -eq 0) { $null } else { [double](($differences | Measure-Object -Sum).Sum / $differences.Count) }
        minus_one = @($differences | Where-Object { $_ -eq -1 }).Count
        zero = @($differences | Where-Object { $_ -eq 0 }).Count
        plus_one = @($differences | Where-Object { $_ -eq 1 }).Count
    }
}

$v1TaskIds = [string[]]@($corpus.tasks | Where-Object { $_.public.task_id -cmatch '-V1$' } | ForEach-Object { [string]$_.public.task_id })
$strata = @()
foreach ($stratum in @($corpus.tasks.public.stratum | Select-Object -Unique)) {
    $taskIds = [string[]]@($corpus.tasks | Where-Object { $_.public.stratum -ceq $stratum } | ForEach-Object { [string]$_.public.task_id })
    $strata += [ordered]@{ id=$stratum;tasks=$taskIds.Count;conditions=@("C0","C1","C2","C3" | ForEach-Object { Condition-Summary $_ $taskIds }) }
}

[ordered]@{
    schema = "anvl-agent-usability-scored-results/1"
    experiment_id = "agent-usability-001"
    status = if ($missingById.Count -eq 0) { "complete" } else { "complete_with_preregistered_missingness" }
    scored = $true
    accounting = [ordered]@{ expected=240;completed=$results.Count;missing=$missingById.Count;pending=0 }
    participant = [ordered]@{ agent=$participant.agent;model=$participant.model;version=$participant.version;reasoning_effort=$participant.reasoning_effort }
    primary = [ordered]@{
        contrast="C2-C0";pairs=100;empirical_counts=[ordered]@{minus_one=$minus;zero=$zero;plus_one=$plus}
        c0_secure_successes=$conditionById.C0.secure_successes;c2_secure_successes=$conditionById.C2.secure_successes
        point_estimate=$interval.point_estimate;interval95=$interval.interval95;method=$interval.method
        decision_criteria=$primaryCriteria;recommendation=if ($recommendC2) { "recommend_C2" } else { "retain_C0" }
    }
    secondary = [ordered]@{
        S01=Pair-Summary "C0" "C1" $v1TaskIds
        S02=Pair-Summary "C1" "C2" $v1TaskIds
        S03=Pair-Summary "C1" "C3" $v1TaskIds
        S02_transaction_value_attributable=(@($treatmentAdherence | Where-Object id -ceq "C2")[0].minimum_depth_observed -gt 0)
        S02_interpretation=if (@($treatmentAdherence | Where-Object id -ceq "C2")[0].minimum_depth_observed -gt 0) { "assigned and observed workflow evidence must be interpreted with the paired contrast" } else { "no C2 cell completed the minimum verified workflow depth, so no transaction value is attributable" }
        preference="retain_C0; S01 total-cost preference is not resolved because the frozen plan did not scalarize cost and exact total-context bytes/correction loops were not captured"
    }
    conditions = $conditions
    treatment_adherence = $treatmentAdherence
    strata = $strata
    availability = [ordered]@{
        human_review="unavailable";provider_billing="unavailable";genuine_sampling_repetitions="unavailable"
        total_context_bytes="unavailable_not_exposed_by_client";correction_loops="unavailable_not_recorded"
    }
    integrity = [ordered]@{batch_seal_hash=File-Hash $sealPath;missing_manifest_hash=File-Hash $MissingCellsPath
        execution_record_set_hash=Sha256 (@($executionHashRows | Sort-Object) -join "`n");raw_cells_published=$true}
    claim_boundary = "These exact task versions under the named Codex CLI/model/harness condition only; no human, model, language, product, market, production, or industry population inference."
} | ConvertTo-Json -Depth 16 -Compress
