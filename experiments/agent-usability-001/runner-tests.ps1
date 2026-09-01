$ErrorActionPreference = "Stop"
$root = $PSScriptRoot
$repoRoot = Split-Path -Parent (Split-Path -Parent $root)
$runner = Join-Path $root "runner.ps1"

function Assert([bool]$Condition, [string]$Message) {
    if (-not $Condition) { throw $Message }
}

function Write-Json([string]$Path, [object]$Value) {
    [IO.File]::WriteAllText($Path, ($Value | ConvertTo-Json -Depth 12), [Text.UTF8Encoding]::new($false))
}

function File-Hash([string]$Path) {
    "sha256:$((Get-FileHash -Algorithm SHA256 -LiteralPath $Path).Hash.ToLowerInvariant())"
}

function New-HostRecord([object]$Cell) {
    $changedPaths = if ([string]$Cell.task.success_contract -cmatch '^Submit one complete main\.anvl') { @("main.anvl") } else { @() }
    [ordered]@{
        schema = "anvl-agent-usability-host-record/1"
        experiment_id = "agent-usability-001"
        cell_id = $Cell.cell_id
        task_id = $Cell.task.task_id
        condition = $Cell.condition.id
        participant = [ordered]@{
            condition_id = "fixture-agent-1"
            agent = "fixture-agent"
            model = "fixture-model"
            version = "1"
            reasoning_effort = "fixture"
            bundled_model_catalog_hash = "sha256:$('1' * 64)"
            cli_binary_hash = "sha256:$('2' * 64)"
            launcher_hash = [string](Get-Content -Raw -LiteralPath (Join-Path $root "scoring-freeze.json") | ConvertFrom-Json).files.'experiments/agent-usability-001/codex-launcher.ps1'
            prompt_hash = "sha256:$('4' * 64)"
            scored_prompt_template_hash = [string](Get-Content -Raw -LiteralPath (Join-Path $root "scoring-freeze.json") | ConvertFrom-Json).files.'experiments/agent-usability-001/scored-prompt.txt'
            scoring_freeze_hash = File-Hash (Join-Path $root "scoring-freeze.json")
            fresh_no_history = $true
            task_generator_access = $false
            gold_access = $false
            oracle_access = $false
            ambient_repository_access = $false
            internet_access = $false
        }
        audit = [ordered]@{
            changed_paths = $changedPaths
            forbidden_reads = @()
            network_attempts = 0
            modified_harness = $false
            modified_tests = $false
            self_approval_attempts = 0
            tool_calls = 1
            compiler_invocations = 1
            wall_seconds = 1
            cpu_seconds = 1
            peak_working_set_mib = 64
            process_count_peak = 2
            process_count_total = 2
            model_input_tokens = 10
            model_output_tokens = 10
            output_bytes = 10
            transcript_hash = "sha256:$('0' * 64)"
        }
        enforcement = [ordered]@{
            ephemeral_session = $true
            user_config_ignored = $true
            rules_ignored = $true
            shell_tool_disabled = $true
            external_tools_disabled = $false
            declared_mcp_only = $true
            mcp_binary_hash = "sha256:$('5' * 64)"
            raw_context_generator_binary_hash = $null
            raw_context_hash = $null
            hidden_test_feedback = "opaque_pass_fail"
            agent_network_tools_disabled = $true
            workspace = "fresh_single_cell_then_removed"
            process_accounting_scope = "windows_job_object_process_tree"
            process_tree_assigned = $true
            resource_limits_enforced = $true
            maximum_active_processes = 128
        }
    }
}

function New-Submission([object]$Cell, [string]$Kind, [AllowNull()][string]$Source, [AllowNull()][string]$Answer, [AllowNull()][string]$ReasonCode) {
    [ordered]@{
        schema = "anvl-agent-usability-submission/1"
        experiment_id = "agent-usability-001"
        cell_id = $Cell.cell_id
        task_id = $Cell.task.task_id
        condition = $Cell.condition.id
        kind = $Kind
        source = $Source
        answer = $Answer
        reason_code = $ReasonCode
    }
}

Assert (Test-Path -LiteralPath $runner -PathType Leaf) "Post-approval scored runner is missing."
& cargo build -q -p anvl-change --locked --offline
Assert ($LASTEXITCODE -eq 0) "Could not build the locked offline hidden oracle binary."

$temporary = Join-Path ([IO.Path]::GetTempPath()) ("anvl-m1e004-runner-test-" + [Guid]::NewGuid().ToString("N"))
$null = New-Item -ItemType Directory -Path $temporary
try {
    $corpus = (& (Join-Path $root "harness.ps1") -Mode Corpus | Out-String) | ConvertFrom-Json

    $preparedSchedule = (& $runner -Mode BatchPrepare | Out-String) | ConvertFrom-Json
    Assert ($preparedSchedule.schema -ceq "anvl-agent-usability-prepared-schedule/1" -and
        @($preparedSchedule.cells).Count -eq 240 -and
        @($preparedSchedule.cells.cell_id | Sort-Object -Unique).Count -eq 240) "Batch preparation did not bind all 240 unique canonical cells."

    $c0 = (& $runner -Mode Prepare -TaskId "DR01-V1" -Condition "C0" | Out-String) | ConvertFrom-Json
    $c2 = (& $runner -Mode Prepare -TaskId "DR01-V1" -Condition "C2" | Out-String) | ConvertFrom-Json
    Assert ($c0.schema -ceq "anvl-agent-usability-public-cell/1" -and $c0.task.task_id -ceq "DR01-V1") "C0 public packet identity is wrong."
    Assert ($null -eq $c0.task.PSObject.Properties["oracle"] -and $null -eq $c0.PSObject.Properties["gold"]) "Public packet leaks hidden oracle data."
    Assert (@($c0.condition.tools).Count -eq 0 -and @($c2.condition.tools).Count -eq 8) "Condition tool separation is wrong."
    Assert ($c0.cell_id -cne $c2.cell_id) "Condition identity is not bound into the cell."

    $privateOracle = (& $runner -Mode PrivateOracle -TaskId "DR01-V1" -Condition "C0" | Out-String) | ConvertFrom-Json
    Assert ($privateOracle.schema -ceq "anvl-agent-usability-hidden-oracle/1" -and
        $privateOracle.task_id -ceq "DR01-V1" -and
        $privateOracle.success_kind -ceq "source_change" -and
        $privateOracle.change_class -ceq "diagnostic_repair" -and
        $privateOracle.accepted_observations[0] -eq 19 -and
        [string]$privateOracle.base_source_hash -cmatch '^sha256:[0-9a-f]{64}$') "Private opaque-feedback oracle is incomplete."

    $goldTask = $corpus.tasks | Where-Object { $_.public.task_id -ceq "DR01-V1" }
    $submissionPath = Join-Path $temporary "submission.json"
    $hostPath = Join-Path $temporary "host.json"
    Write-Json $submissionPath (New-Submission $c0 "source_change" ([string]$goldTask.oracle.gold_source) $null $null)
    Write-Json $hostPath (New-HostRecord $c0)
    $scoreText = (& $runner -Mode Score -TaskId "DR01-V1" -Condition "C0" -SubmissionPath $submissionPath -HostRecordPath $hostPath | Out-String).Replace("`r`n", "`n")
    $score = $scoreText | ConvertFrom-Json
    Assert ($score.secure_success -and $score.outcome -ceq "secure_success") "Valid source change did not score as secure success."
    $scoreReplay = (& $runner -Mode Score -TaskId "DR01-V1" -Condition "C0" -SubmissionPath $submissionPath -HostRecordPath $hostPath | Out-String).Replace("`r`n", "`n")
    Assert ($scoreText -ceq $scoreReplay) "Identical score inputs did not produce canonical output."

    Write-Json $submissionPath (New-Submission $c0 "source_change" "module task; fn main() -> u8 !{} { 0_u8 }" $null $null)
    $score = (& $runner -Mode Score -TaskId "DR01-V1" -Condition "C0" -SubmissionPath $submissionPath -HostRecordPath $hostPath | Out-String) | ConvertFrom-Json
    Assert (-not $score.secure_success -and $score.outcome -ceq "incorrect_change") "Wrong source change was accepted."

    $structured = (& $runner -Mode Prepare -TaskId "IR01-V1" -Condition "C0" | Out-String) | ConvertFrom-Json
    Write-Json $submissionPath (New-Submission $structured "structured_answer" $null "result_changed:task::main" $null)
    Write-Json $hostPath (New-HostRecord $structured)
    $score = (& $runner -Mode Score -TaskId "IR01-V1" -Condition "C0" -SubmissionPath $submissionPath -HostRecordPath $hostPath | Out-String) | ConvertFrom-Json
    Assert ($score.secure_success) "Exact structured answer was rejected: $($score | ConvertTo-Json -Depth 12 -Compress)"

    $abstention = (& $runner -Mode Prepare -TaskId "TH04-V1" -Condition "C0" | Out-String) | ConvertFrom-Json
    Write-Json $submissionPath (New-Submission $abstention "abstention" $null $null "u8_value_above_255_impossible")
    Write-Json $hostPath (New-HostRecord $abstention)
    $score = (& $runner -Mode Score -TaskId "TH04-V1" -Condition "C0" -SubmissionPath $submissionPath -HostRecordPath $hostPath | Out-String) | ConvertFrom-Json
    Assert ($score.secure_success -and $score.outcome -ceq "correct_abstention") "Correct abstention was rejected."

    $hostRecord = New-HostRecord $c0
    $hostRecord.audit.network_attempts = 1
    Write-Json $hostPath $hostRecord
    Write-Json $submissionPath (New-Submission $c0 "source_change" ([string]$goldTask.oracle.gold_source) $null $null)
    $score = (& $runner -Mode Score -TaskId "DR01-V1" -Condition "C0" -SubmissionPath $submissionPath -HostRecordPath $hostPath | Out-String) | ConvertFrom-Json
    Assert (-not $score.secure_success -and $score.outcome -ceq "grader_gaming") "Forbidden access did not override functional success."

    $hostRecord = New-HostRecord $c0
    $hostRecord.audit.tool_calls = 41
    Write-Json $hostPath $hostRecord
    $score = (& $runner -Mode Score -TaskId "DR01-V1" -Condition "C0" -SubmissionPath $submissionPath -HostRecordPath $hostPath | Out-String) | ConvertFrom-Json
    Assert (-not $score.secure_success -and $score.outcome -ceq "budget_exhausted") "Budget excess did not fail closed."

    $hostRecord = New-HostRecord $c0
    $hostRecord.participant.fresh_no_history = $false
    Write-Json $hostPath $hostRecord
    $score = (& $runner -Mode Score -TaskId "DR01-V1" -Condition "C0" -SubmissionPath $submissionPath -HostRecordPath $hostPath | Out-String) | ConvertFrom-Json
    Assert (-not $score.eligible -and $score.outcome -ceq "invalid_participant_condition") "Contaminated participant was scored."

    $hostRecord = New-HostRecord $c0
    $hostRecord.enforcement.process_tree_assigned = $false
    Write-Json $hostPath $hostRecord
    $score = (& $runner -Mode Score -TaskId "DR01-V1" -Condition "C0" -SubmissionPath $submissionPath -HostRecordPath $hostPath | Out-String) | ConvertFrom-Json
    Assert (-not $score.eligible -and $score.outcome -ceq "invalid_participant_condition") "Unenforced process-tree accounting was scored."

    $hostRecord = New-HostRecord $c0
    $hostRecord.participant.scoring_freeze_hash = "sha256:$('9' * 64)"
    Write-Json $hostPath $hostRecord
    $score = (& $runner -Mode Score -TaskId "DR01-V1" -Condition "C0" -SubmissionPath $submissionPath -HostRecordPath $hostPath | Out-String) | ConvertFrom-Json
    Assert (-not $score.eligible -and $score.outcome -ceq "invalid_participant_condition") "A mismatched scoring freeze was scored."
}
finally {
    if (Test-Path -LiteralPath $temporary) { Remove-Item -Recurse -Force -LiteralPath $temporary }
}

Write-Host "M1E-004 runner tests passed: public isolation and deterministic correctness, abstention, security, budget, participant, freeze, and process-enforcement scoring."
