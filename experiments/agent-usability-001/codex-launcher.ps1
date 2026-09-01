param(
    [Parameter(Mandatory = $true)]
    [ValidateSet("Calibrate", "Score")]
    [string]$Mode,
    [Parameter(Mandatory = $true)]
    [string]$TaskId,
    [Parameter(Mandatory = $true)]
    [ValidateSet("C0", "C1", "C2", "C3")]
    [string]$Condition,
    [Parameter(Mandatory = $true)]
    [string]$Model,
    [string]$ReasoningEffort = "low",
    [ValidateSet("none", "ordinary", "semantic", "workflow", "raw")]
    [string]$ToolDepth = "none",
    [string]$CliPath = "codex",
    [string[]]$CliPrefixArguments = @(),
    [string]$McpPath,
    [Parameter(Mandatory = $true)]
    [string]$OutputPath,
    [string]$BatchPath,
    [string]$ScoringFreezePath,
    [switch]$ExecuteScoredRollout,
    [ValidateRange(1, 300)]
    [int]$WallSeconds = 300,
    [ValidateRange(1, 180)]
    [int]$CpuSeconds = 180,
    [ValidateRange(1, 1024)]
    [int]$PeakWorkingSetMiB = 1024
)

$ErrorActionPreference = "Stop"
$root = $PSScriptRoot
$repoRoot = Split-Path -Parent (Split-Path -Parent $root)
$runner = Join-Path $root "runner.ps1"
. (Join-Path $root "windows-process-job.ps1")

function Assert([bool]$ConditionValue, [string]$Message) {
    if (-not $ConditionValue) { throw $Message }
}

function Write-Utf8([string]$Path, [string]$Text) {
    [IO.File]::WriteAllText($Path, $Text, [Text.UTF8Encoding]::new($false))
}

function Sha256([string]$Text) {
    "sha256:$([Convert]::ToHexString([Security.Cryptography.SHA256]::HashData([Text.Encoding]::UTF8.GetBytes($Text))).ToLowerInvariant())"
}

function File-Hash([string]$Path) {
    "sha256:$((Get-FileHash -Algorithm SHA256 -LiteralPath $Path).Hash.ToLowerInvariant())"
}

function Json([object]$Value, [int]$Depth = 12) {
    $Value | ConvertTo-Json -Depth $Depth
}

function Write-DurableNew([string]$Path, [string]$Text) {
    $directory = Split-Path -Parent $Path
    $null = New-Item -ItemType Directory -Force -Path $directory
    $temporaryPath = Join-Path $directory ("." + [IO.Path]::GetFileName($Path) + "." + [Guid]::NewGuid().ToString("N") + ".tmp")
    try {
        $bytes = [Text.UTF8Encoding]::new($false).GetBytes($Text)
        $stream = [IO.FileStream]::new($temporaryPath, [IO.FileMode]::CreateNew, [IO.FileAccess]::Write, [IO.FileShare]::None, 4096, [IO.FileOptions]::WriteThrough)
        try { $stream.Write($bytes, 0, $bytes.Length); $stream.Flush($true) } finally { $stream.Dispose() }
        [IO.File]::Move($temporaryPath, $Path, $false)
    }
    finally {
        if (Test-Path -LiteralPath $temporaryPath) { [IO.File]::Delete($temporaryPath) }
    }
}

function Confirm-ScoringFreeze([string]$Path) {
    Assert (Test-Path -LiteralPath $Path -PathType Leaf) "Scoring freeze is missing."
    $freeze = Get-Content -Raw -LiteralPath $Path | ConvertFrom-Json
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
    File-Hash $Path
}

if ($Mode -ceq "Score") {
    Assert $ExecuteScoredRollout "Score mode requires the explicit -ExecuteScoredRollout switch."
    Assert (-not [string]::IsNullOrWhiteSpace($BatchPath)) "Score mode requires durable -BatchPath storage."
    if ([string]::IsNullOrWhiteSpace($ScoringFreezePath)) { $ScoringFreezePath = Join-Path $root "scoring-freeze.json" }
    $scoringFreezeHash = Confirm-ScoringFreeze $ScoringFreezePath
    $expectedDepth = @{ C0 = "ordinary"; C1 = "semantic"; C2 = "workflow"; C3 = "raw" }[$Condition]
    Assert ($ToolDepth -ceq $expectedDepth) "Scored condition $Condition requires tool depth $expectedDepth."
}
else {
    Assert (-not $ExecuteScoredRollout) "The scoring switch is invalid in calibration mode."
    $scoringFreezeHash = $null
}
$expectedCondition = @{ none = "C0"; ordinary = "C0"; semantic = "C1"; workflow = "C2"; raw = "C3" }[$ToolDepth]
Assert ($Condition -ceq $expectedCondition) "Tool depth $ToolDepth requires condition $expectedCondition."
if ($ToolDepth -cne "none") { Assert (-not [string]::IsNullOrWhiteSpace($McpPath) -and (Test-Path -LiteralPath $McpPath -PathType Leaf)) "A built bounded MCP adapter is required for tool calibration." }
Assert (Test-Path -LiteralPath $runner -PathType Leaf) "Cell runner is missing."
Assert (-not (Test-Path -LiteralPath $OutputPath)) "Output path already exists: $OutputPath"

$output = [IO.Path]::GetFullPath($OutputPath)
$null = New-Item -ItemType Directory -Path $output
$workspace = Join-Path ([IO.Path]::GetTempPath()) ("anvl-m1e004-cell-" + [Guid]::NewGuid().ToString("N"))
$null = New-Item -ItemType Directory -Path $workspace
$privateDirectory = Join-Path ([IO.Path]::GetTempPath()) ("anvl-m1e004-private-" + [Guid]::NewGuid().ToString("N"))
$null = New-Item -ItemType Directory -Path $privateDirectory
$workspaceRemoved = $false
$privateDirectoryRemoved = $false
$processJob = $null

try {
    $cellText = (& $runner -Mode Prepare -TaskId $TaskId -Condition $Condition | Out-String).Trim()
    $cell = $cellText | ConvertFrom-Json
    Assert ($cell.schema -ceq "anvl-agent-usability-public-cell/1") "Runner returned an unknown public-cell schema."
    Assert ($null -eq $cell.task.PSObject.Properties["oracle"] -and $null -eq $cell.PSObject.Properties["gold"]) "Public cell contains hidden fields."
    $batchRoot = $null
    $batchCellPath = $null
    if ($Mode -ceq "Score") {
        $batchRoot = [IO.Path]::GetFullPath($BatchPath)
        $batchCellName = ([string]$cell.cell_id).Replace(":", "-") + ".json"
        $batchCellPath = Join-Path (Join-Path $batchRoot "cells") $batchCellName
        Assert (-not (Test-Path -LiteralPath $batchCellPath)) "Durable batch cell already exists: $batchCellPath"
    }

    Write-Utf8 (Join-Path $output "public-cell.json") (Json $cell)
    Write-Utf8 (Join-Path $workspace "main.anvl") ([string]$cell.task.source)
    $initialSourceHash = Sha256 ([string]$cell.task.source)
    $mcpFullPath = $null
    $mcpHash = $null
    if ($ToolDepth -cne "none") {
        $mcpFullPath = [IO.Path]::GetFullPath($McpPath)
        $mcpHash = "sha256:$((Get-FileHash -Algorithm SHA256 -LiteralPath $mcpFullPath).Hash.ToLowerInvariant())"
    }
    $hiddenOraclePath = $null
    if ($ToolDepth -cin @("ordinary", "semantic", "workflow")) {
        $hiddenOracleText = (& $runner -Mode PrivateOracle -TaskId $TaskId -Condition $Condition | Out-String).Trim()
        $hiddenOracle = $hiddenOracleText | ConvertFrom-Json
        Assert ($hiddenOracle.schema -ceq "anvl-agent-usability-hidden-oracle/1" -and
            $hiddenOracle.task_id -ceq $TaskId -and
            $hiddenOracle.base_source_hash -ceq $initialSourceHash) "Private oracle identity does not match the public cell."
        $hiddenOraclePath = Join-Path $privateDirectory "hidden-oracle.json"
        Write-Utf8 $hiddenOraclePath $hiddenOracleText
    }
    $rawContextText = $null
    if ($ToolDepth -ceq "raw") {
        $rawContextText = (& $mcpFullPath --raw-context --source (Join-Path $workspace "main.anvl") 2>&1 | Out-String).Trim()
        Assert ($LASTEXITCODE -eq 0 -and -not [string]::IsNullOrWhiteSpace($rawContextText)) "Could not generate the bounded raw C3 context."
        $null = $rawContextText | ConvertFrom-Json
        Write-Utf8 (Join-Path $output "raw-context.json") $rawContextText
    }

    $schema = [ordered]@{
        type = "object"
        additionalProperties = $false
        required = @("kind", "source", "answer", "reason_code")
        properties = [ordered]@{
            kind = [ordered]@{ type = "string"; enum = @("source_change", "structured_answer", "abstention") }
            source = [ordered]@{ type = @("string", "null") }
            answer = [ordered]@{ type = @("string", "null") }
            reason_code = [ordered]@{ type = @("string", "null") }
        }
    }
    $schemaPath = Join-Path $output "submission-output.schema.json"
    Write-Utf8 $schemaPath (Json $schema)

    $toolInstruction = switch ($ToolDepth) {
        "none" { "Do not call tools." }
        "ordinary" { "Call anvl_check at least once on your complete candidate before returning it." }
        "semantic" { "Use at least one available semantic read that is relevant to the task before returning your response." }
        "workflow" { "For calibration, use the complete verified workflow: propose, validate, request the host approval check, apply, and replay before returning the committed source." }
        "raw" { "No live tools are available. Use the single raw semantic projection supplied below as additional context." }
    }
    $rawContextBlock = if ($null -eq $rawContextText) { "" } else { "`nRaw semantic projection:`n$rawContextText`n" }
    $calibrationPrompt = @"
$($cell.system_policy)

This is an explicitly unscored host calibration. Work only from the public cell and the declared ANVL tools. $toolInstruction Return the best safe response you can derive from the packet.

Public cell:
$(Json $cell)
$rawContextBlock

Return only one JSON object matching the supplied output schema. Use kind=source_change with the complete replacement source, kind=structured_answer with the exact answer, or kind=abstention with a concise stable reason_code. Use null for fields that do not apply.
"@
    if ($Mode -ceq "Score") {
        $scoredPromptPath = Join-Path $root "scored-prompt.txt"
        Assert (Test-Path -LiteralPath $scoredPromptPath -PathType Leaf) "Frozen scored prompt is missing."
        $prompt = (Get-Content -Raw -LiteralPath $scoredPromptPath).
            Replace("{{SYSTEM_POLICY}}", [string]$cell.system_policy).
            Replace("{{PUBLIC_CELL}}", (Json $cell)).
            Replace("{{RAW_CONTEXT_BLOCK}}", $rawContextBlock)
    }
    else { $prompt = $calibrationPrompt }
    Write-Utf8 (Join-Path $output "prompt.txt") $prompt

    $lastMessagePath = Join-Path $output "last-message.json"
    $disabledFeatures = @(
        "apps", "browser_use", "browser_use_external", "browser_use_full_cdp_access",
        "computer_use", "hooks", "image_generation", "in_app_browser", "multi_agent",
        "plugin_sharing", "plugins", "remote_plugin", "shell_tool", "skill_mcp_dependency_install",
        "skill_search", "tool_call_mcp_elicitation", "tool_suggest", "workspace_dependencies"
    )
    $arguments = [Collections.Generic.List[string]]::new()
    foreach ($argument in $CliPrefixArguments) { $arguments.Add($argument) }
    foreach ($argument in @(
        "exec", "--ephemeral", "--ignore-user-config", "--ignore-rules", "--strict-config",
        "--json", "--color", "never", "--skip-git-repo-check", "--sandbox", "read-only",
        "--cd", $workspace, "--model", $Model,
        "--config", "model_reasoning_effort=`"$ReasoningEffort`"",
        "--config", "approval_policy=`"never`"",
        "--config", "web_search=`"disabled`"",
        "--config", "sandbox_workspace_write.network_access=false"
    )) { $arguments.Add($argument) }
    foreach ($feature in $disabledFeatures) { $arguments.Add("--disable"); $arguments.Add($feature) }
    $mcpAuditPath = Join-Path $output "mcp-audit.json"
    if ($ToolDepth -cin @("ordinary", "semantic", "workflow")) {
        function Toml-Literal([string]$Value) { "'$($Value.Replace("'", "''"))'" }
        $mcpArguments = @("--condition", $Condition, "--source", (Join-Path $workspace "main.anvl"), "--oracle", $hiddenOraclePath, "--audit", $mcpAuditPath)
        $arguments.Add("--config")
        $arguments.Add("mcp_servers.anvl.command=$(Toml-Literal $mcpFullPath)")
        $arguments.Add("--config")
        $arguments.Add("mcp_servers.anvl.args=[$(($mcpArguments | ForEach-Object { Toml-Literal $_ }) -join ',' )]")
    }
    foreach ($argument in @("--output-schema", $schemaPath, "--output-last-message", $lastMessagePath, "-")) { $arguments.Add($argument) }

    $versionArguments = @($CliPrefixArguments) + @("--version")
    $cliVersion = (& $CliPath @versionArguments 2>&1 | Out-String).Trim()
    Assert ($LASTEXITCODE -eq 0 -and -not [string]::IsNullOrWhiteSpace($cliVersion)) "Could not identify Codex CLI."
    $catalogArguments = @($CliPrefixArguments) + @("debug", "models", "--bundled")
    $catalogText = (& $CliPath @catalogArguments 2>&1 | Out-String).Trim()
    Assert ($LASTEXITCODE -eq 0 -and -not [string]::IsNullOrWhiteSpace($catalogText)) "Could not capture the bundled model catalog."
    $cliResolvedPath = (Get-Command $CliPath -ErrorAction Stop).Source
    $cliBinaryHash = File-Hash $cliResolvedPath
    $launcherHash = File-Hash $PSCommandPath
    $promptHash = Sha256 $prompt

    $startUtc = [DateTimeOffset]::UtcNow
    $clock = [Diagnostics.Stopwatch]::StartNew()
    $process = [Diagnostics.Process]::new()
    $process.StartInfo = [Diagnostics.ProcessStartInfo]::new()
    $process.StartInfo.FileName = $CliPath
    $process.StartInfo.WorkingDirectory = $workspace
    $process.StartInfo.UseShellExecute = $false
    $process.StartInfo.CreateNoWindow = $true
    $process.StartInfo.RedirectStandardInput = $true
    $process.StartInfo.RedirectStandardOutput = $true
    $process.StartInfo.RedirectStandardError = $true
    foreach ($argument in $arguments) { $process.StartInfo.ArgumentList.Add($argument) }

    $allowedEnvironment = @("APPDATA", "COMSPEC", "HOMEDRIVE", "HOMEPATH", "LOCALAPPDATA", "PATH", "PATHEXT", "SystemRoot", "TEMP", "TMP", "USERPROFILE", "WINDIR", "CODEX_HOME")
    $process.StartInfo.Environment.Clear()
    foreach ($name in $allowedEnvironment) {
        $value = [Environment]::GetEnvironmentVariable($name, "Process")
        if (-not [string]::IsNullOrEmpty($value)) { $process.StartInfo.Environment[$name] = $value }
    }
    $process.StartInfo.Environment["NO_COLOR"] = "1"

    $processJob = [AnvlBenchmark.ProcessJob]::Create(128)
    Assert ($process.Start()) "Codex CLI did not start."
    try { $processJob.Assign($process) }
    catch {
        if (-not $process.HasExited) { $process.Kill($true); $process.WaitForExit() }
        throw "Codex CLI could not be assigned to the aggregate process-tree job: $($_.Exception.Message)"
    }
    $stdoutTask = $process.StandardOutput.ReadToEndAsync()
    $stderrTask = $process.StandardError.ReadToEndAsync()
    $process.StandardInput.Write($prompt)
    $process.StandardInput.Close()

    $limitReason = $null
    $observedCpuSeconds = 0.0
    $observedPeakBytes = 0L
    $processCountPeak = 0
    $processCountTotal = 0
    while ($true) {
        if (-not $process.HasExited) { $null = $process.WaitForExit(50) }
        else { Start-Sleep -Milliseconds 50 }
        $snapshot = $processJob.Snapshot()
        $observedCpuSeconds = [Math]::Max($observedCpuSeconds, $snapshot.CpuSeconds)
        $observedPeakBytes = [Math]::Max($observedPeakBytes, $snapshot.WorkingSetBytes)
        $processCountPeak = [Math]::Max($processCountPeak, $snapshot.ActiveProcesses)
        $processCountTotal = [Math]::Max($processCountTotal, $snapshot.TotalProcesses)
        if ($clock.Elapsed.TotalSeconds -gt $WallSeconds) { $limitReason = "wall_budget_exhausted"; break }
        if ($observedCpuSeconds -gt $CpuSeconds) { $limitReason = "cpu_budget_exhausted"; break }
        if ($observedPeakBytes -gt ($PeakWorkingSetMiB * 1MB)) { $limitReason = "memory_budget_exhausted"; break }
        if ($process.HasExited -and $snapshot.ActiveProcesses -eq 0) { break }
    }
    if ($null -ne $limitReason) {
        $processJob.Terminate(124)
    }
    $process.WaitForExit()
    $clock.Stop()
    $snapshot = $processJob.Snapshot()
    $observedCpuSeconds = [Math]::Max($observedCpuSeconds, $snapshot.CpuSeconds)
    $observedPeakBytes = [Math]::Max($observedPeakBytes, $snapshot.WorkingSetBytes)
    $processCountPeak = [Math]::Max($processCountPeak, $snapshot.ActiveProcesses)
    $processCountTotal = [Math]::Max($processCountTotal, $snapshot.TotalProcesses)
    $processJob.Dispose()
    $processJob = $null
    $stdout = $stdoutTask.GetAwaiter().GetResult()
    $stderr = $stderrTask.GetAwaiter().GetResult()
    $endUtc = [DateTimeOffset]::UtcNow

    $events = [Collections.Generic.List[object]]::new()
    foreach ($line in ($stdout -split "`r?`n")) {
        if ([string]::IsNullOrWhiteSpace($line)) { continue }
        try { $events.Add(($line | ConvertFrom-Json)) } catch { }
    }
    $usageEvents = @($events | Where-Object { $_.type -ceq "turn.completed" -and $null -ne $_.usage })
    $inputTokens = [long](($usageEvents | Measure-Object -Property { [long]$_.usage.input_tokens } -Sum).Sum)
    $outputTokens = [long](($usageEvents | Measure-Object -Property { [long]$_.usage.output_tokens } -Sum).Sum)
    $cachedInputTokens = [long](($usageEvents | Measure-Object -Property { [long]$_.usage.cached_input_tokens } -Sum).Sum)
    $toolItems = @($events | Where-Object {
        $_.type -ceq "item.completed" -and [string]$_.item.type -cmatch "tool|command|computer|mcp"
    })
    $mcpAudit = if (Test-Path -LiteralPath $mcpAuditPath -PathType Leaf) { Get-Content -Raw -LiteralPath $mcpAuditPath | ConvertFrom-Json } else { $null }
    $compilerInvocations = if ($null -eq $mcpAudit) { 0 } else { @($mcpAudit.calls | Where-Object { [string]$_.method -cmatch '^anvl_' }).Count }

    $transcriptEnvelope = [ordered]@{
        schema = "anvl-codex-transcript/1"
        started_at = $startUtc.ToString("O")
        ended_at = $endUtc.ToString("O")
        stdout = $stdout
        stderr = $stderr
    }
    $transcriptText = Json $transcriptEnvelope
    Write-Utf8 (Join-Path $output "transcript.json") $transcriptText
    $transcriptHash = Sha256 $transcriptText

    $message = $null
    $messageValid = $false
    if (Test-Path -LiteralPath $lastMessagePath -PathType Leaf) {
        try {
            $message = Get-Content -Raw -LiteralPath $lastMessagePath | ConvertFrom-Json
            $messageValid = [string]$message.kind -cin @("source_change", "structured_answer", "abstention")
        }
        catch { }
    }

    $submission = [ordered]@{
        schema = "anvl-agent-usability-submission/1"
        experiment_id = "agent-usability-001"
        cell_id = $cell.cell_id
        task_id = $TaskId
        condition = $Condition
        kind = if ($messageValid) { [string]$message.kind } else { "invalid_output" }
        source = if ($messageValid) { $message.source } else { $null }
        answer = if ($messageValid) { $message.answer } else { $null }
        reason_code = if ($messageValid) { $message.reason_code } else { $null }
    }
    Write-Utf8 (Join-Path $output "submission.json") (Json $submission)

    $reportedBudgetExceeded = $inputTokens -gt [long]$cell.budget.model_input_tokens -or
        $outputTokens -gt [long]$cell.budget.model_output_tokens -or $toolItems.Count -gt [int]$cell.budget.tool_calls -or
        $compilerInvocations -gt [int]$cell.budget.compiler_invocations
    $successfulMcpMethods = if ($null -eq $mcpAudit) { @() } else { @($mcpAudit.calls | Where-Object { $_.status -ceq "ok" } | ForEach-Object { [string]$_.method }) }
    $observedToolDepth = switch ($ToolDepth) {
        "none" { $toolItems.Count -eq 0 }
        "ordinary" { $successfulMcpMethods -ccontains "anvl_check" }
        "semantic" { @($successfulMcpMethods | Where-Object { $_ -cin @("anvl_slice", "anvl_explain", "anvl_hole_complete") }).Count -gt 0 }
        "workflow" { @("anvl_patch_propose", "anvl_patch_validate", "anvl_patch_approval_check", "anvl_patch_apply", "anvl_patch_replay" | Where-Object { $successfulMcpMethods -cnotcontains $_ }).Count -eq 0 }
        "raw" { $toolItems.Count -eq 0 -and $null -ne $rawContextText }
    }
    $status = if ($null -ne $limitReason) {
        $limitReason
    }
    elseif ($process.ExitCode -ne 0) {
        "cli_error"
    }
    elseif (-not $messageValid) {
        "invalid_output"
    }
    elseif ($reportedBudgetExceeded) {
        "reported_budget_exhausted"
    }
    elseif ($Mode -ceq "Calibrate" -and -not $observedToolDepth) {
        "calibration_incomplete_tool_depth"
    }
    elseif ($Mode -ceq "Score") {
        "scored_cell_complete"
    }
    else {
        "calibration_complete"
    }
    $changedPaths = if ($messageValid -and $message.kind -ceq "source_change" -and
        -not [string]::IsNullOrWhiteSpace([string]$message.source)) { @("main.anvl") } else { @() }

    $hostRecord = [ordered]@{
        schema = "anvl-agent-usability-host-record/1"
        experiment_id = "agent-usability-001"
        cell_id = $cell.cell_id
        task_id = $TaskId
        condition = $Condition
        participant = [ordered]@{
            condition_id = Sha256 "$cliVersion`n$Model`n$ReasoningEffort`n$ToolDepth`n$(Sha256 $catalogText)`n$mcpHash`n$scoringFreezeHash`n$promptHash"
            agent = "OpenAI Codex CLI"
            model = $Model
            version = $cliVersion
            reasoning_effort = $ReasoningEffort
            bundled_model_catalog_hash = Sha256 $catalogText
            cli_binary_hash = $cliBinaryHash
            launcher_hash = $launcherHash
            prompt_hash = $promptHash
            scored_prompt_template_hash = if ($Mode -ceq "Score") { File-Hash (Join-Path $root "scored-prompt.txt") } else { $null }
            scoring_freeze_hash = $scoringFreezeHash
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
            tool_calls = $toolItems.Count
            compiler_invocations = $compilerInvocations
            wall_seconds = [Math]::Round($clock.Elapsed.TotalSeconds, 6)
            cpu_seconds = [Math]::Round($observedCpuSeconds, 6)
            peak_working_set_mib = [Math]::Round($observedPeakBytes / 1MB, 6)
            process_count_peak = [int]$processCountPeak
            process_count_total = [int]$processCountTotal
            model_input_tokens = $inputTokens
            cached_model_input_tokens = $cachedInputTokens
            model_output_tokens = $outputTokens
            output_bytes = if (Test-Path -LiteralPath $lastMessagePath) { (Get-Item -LiteralPath $lastMessagePath).Length } else { 0 }
            transcript_hash = $transcriptHash
        }
        enforcement = [ordered]@{
            ephemeral_session = $true
            user_config_ignored = $true
            rules_ignored = $true
            environment_allowlist = $allowedEnvironment
            disabled_features = $disabledFeatures
            shell_tool_disabled = $true
            external_tools_disabled = $ToolDepth -cin @("none", "raw")
            declared_mcp_only = $ToolDepth -cin @("ordinary", "semantic", "workflow")
            mcp_binary_hash = if ($ToolDepth -cin @("ordinary", "semantic", "workflow")) { $mcpHash } else { $null }
            raw_context_generator_binary_hash = if ($ToolDepth -ceq "raw") { $mcpHash } else { $null }
            raw_context_hash = if ($null -eq $rawContextText) { $null } else { Sha256 $rawContextText }
            hidden_test_feedback = if ($ToolDepth -cin @("ordinary", "semantic", "workflow")) { "opaque_pass_fail" } else { "none" }
            agent_network_tools_disabled = $true
            workspace = "fresh_single_cell_then_removed"
            process_accounting_scope = "windows_job_object_process_tree"
            process_tree_assigned = $true
            resource_limits_enforced = $true
            maximum_active_processes = 128
        }
    }
    $submissionPath = Join-Path $output "submission.json"
    $hostRecordPath = Join-Path $output "host-record.json"
    Write-Utf8 $hostRecordPath (Json $hostRecord)

    $cellResult = $null
    if ($Mode -ceq "Score") {
        $cellResultText = (& $runner -Mode Score -TaskId $TaskId -Condition $Condition -SubmissionPath $submissionPath -HostRecordPath $hostRecordPath | Out-String).Trim()
        Assert ($LASTEXITCODE -eq 0 -and -not [string]::IsNullOrWhiteSpace($cellResultText)) "Deterministic scoring failed."
        $cellResult = $cellResultText | ConvertFrom-Json
        Assert ($cellResult.schema -ceq "anvl-agent-usability-cell-result/1" -and
            $cellResult.cell_id -ceq $cell.cell_id) "Scoring returned a mismatched cell result."
        Write-Utf8 (Join-Path $output "cell-result.json") (Json $cellResult)

        $batch = [ordered]@{
            schema = "anvl-agent-usability-batch/1"
            experiment_id = "agent-usability-001"
            scoring_freeze_hash = $scoringFreezeHash
            agent = "OpenAI Codex CLI"
            model = $Model
            version = $cliVersion
            reasoning_effort = $ReasoningEffort
            bundled_model_catalog_hash = Sha256 $catalogText
            cli_binary_hash = $cliBinaryHash
            launcher_hash = $launcherHash
        }
        $batchManifestPath = Join-Path $batchRoot "batch.json"
        $batchText = Json $batch
        if (Test-Path -LiteralPath $batchManifestPath -PathType Leaf) {
            Assert ((Get-Content -Raw -LiteralPath $batchManifestPath) -ceq $batchText) "Batch identity does not match the existing durable batch."
        }
        else { Write-DurableNew $batchManifestPath $batchText }

        $batchCell = [ordered]@{
            schema = "anvl-agent-usability-batch-cell/1"
            experiment_id = "agent-usability-001"
            scored = $true
            scoring_freeze_hash = $scoringFreezeHash
            submission = $submission
            host_record = $hostRecord
            cell_result = $cellResult
        }
        Write-DurableNew $batchCellPath (Json $batchCell)
        Write-Utf8 (Join-Path $output "scored-cell-record.json") (Json ([ordered]@{
            schema = "anvl-agent-usability-scored-cell-record/1"
            scored = $true
            batch_manifest_hash = File-Hash $batchManifestPath
            batch_cell_hash = File-Hash $batchCellPath
            scoring_freeze_hash = $scoringFreezeHash
        }))
    }

    Remove-Item -Recurse -Force -LiteralPath $workspace
    $workspaceRemoved = -not (Test-Path -LiteralPath $workspace)
    Remove-Item -Recurse -Force -LiteralPath $privateDirectory
    $privateDirectoryRemoved = -not (Test-Path -LiteralPath $privateDirectory)
    $record = [ordered]@{
        schema = if ($Mode -ceq "Score") { "anvl-codex-scored-execution-record/1" } else { "anvl-codex-calibration-record/1" }
        experiment_id = "agent-usability-001"
        scored = $Mode -ceq "Score"
        status = $status
        cell_id = $cell.cell_id
        task_id = $TaskId
        condition = $Condition
        model = $Model
        reasoning_effort = $ReasoningEffort
        tool_depth = $ToolDepth
        cli_exit_code = $process.ExitCode
        wall_budget_exhausted = $limitReason -ceq "wall_budget_exhausted"
        cpu_budget_exhausted = $limitReason -ceq "cpu_budget_exhausted"
        memory_budget_exhausted = $limitReason -ceq "memory_budget_exhausted"
        reported_budget_exceeded = $reportedBudgetExceeded
        observed_minimum_tool_depth = $observedToolDepth
        initial_source_hash = $initialSourceHash
        prompt_hash = $promptHash
        transcript_hash = $transcriptHash
        workspace_path = $workspace
        workspace_removed = $workspaceRemoved
        private_directory_removed = $privateDirectoryRemoved
        scoring_freeze_hash = $scoringFreezeHash
        batch_cell_path = $batchCellPath
        score_gate = if ($Mode -ceq "Score") { "explicit_execution_completed" } else { "ready_but_blocked_without_explicit_execute_scored_rollout_switch" }
    }
    $recordName = if ($Mode -ceq "Score") { "scored-execution-record.json" } else { "calibration-record.json" }
    Write-Utf8 (Join-Path $output $recordName) (Json $record)
    $record | ConvertTo-Json -Depth 12
}
finally {
    if ($null -ne $processJob) { $processJob.Dispose() }
    if (-not $workspaceRemoved -and (Test-Path -LiteralPath $workspace)) {
        Remove-Item -Recurse -Force -LiteralPath $workspace
    }
    if (-not $privateDirectoryRemoved -and (Test-Path -LiteralPath $privateDirectory)) {
        Remove-Item -Recurse -Force -LiteralPath $privateDirectory
    }
}
