$ErrorActionPreference = "Stop"
$root = $PSScriptRoot
$launcher = Join-Path $root "codex-launcher.ps1"

function Assert([bool]$Condition, [string]$Message) {
    if (-not $Condition) { throw $Message }
}

function Sha256([string]$Text) {
    "sha256:$([Convert]::ToHexString([Security.Cryptography.SHA256]::HashData([Text.Encoding]::UTF8.GetBytes($Text))).ToLowerInvariant())"
}

Assert (Test-Path -LiteralPath $launcher -PathType Leaf) "Codex calibration launcher is missing."
& cargo build -q -p anvl-change --locked --offline
Assert ($LASTEXITCODE -eq 0) "Could not build the frozen Windows hidden-oracle binary."

$temporary = Join-Path ([IO.Path]::GetTempPath()) ("anvl-m1e004-codex-launcher-test-" + [Guid]::NewGuid().ToString("N"))
$null = New-Item -ItemType Directory -Path $temporary
try {
    $fake = Join-Path $temporary "fake-codex.ps1"
    $fakeSource = @'
[CmdletBinding(PositionalBinding = $false)]
param(
    [Parameter(Mandatory = $true)][string]$CapturePath,
    [ValidateSet("normal", "slow", "child_cpu", "child_memory")][string]$FixtureMode = "normal",
    [Parameter(ValueFromRemainingArguments = $true)][string[]]$Remaining
)

if ($Remaining.Count -eq 1 -and $Remaining[0] -ceq "--version") {
    Write-Output "codex-cli fixture-1"
    exit 0
}
if ($Remaining.Count -eq 3 -and $Remaining[0] -ceq "debug" -and $Remaining[1] -ceq "models" -and $Remaining[2] -ceq "--bundled") {
    Write-Output '{"models":[{"slug":"fixture-model"}]}'
    exit 0
}

$prompt = [Console]::In.ReadToEnd()
$capture = [ordered]@{
    argv = @($Remaining)
    prompt = $prompt
    environment_names = @([Environment]::GetEnvironmentVariables("Process").Keys | Sort-Object)
}
[IO.File]::WriteAllText($CapturePath, ($capture | ConvertTo-Json -Depth 8), [Text.UTF8Encoding]::new($false))

if ($FixtureMode -ceq "slow") { Start-Sleep -Seconds 3 }
if ($FixtureMode -ceq "child_cpu") {
    $child = Start-Process -FilePath (Get-Command pwsh).Source -ArgumentList @("-NoProfile", "-Command", '$until = [DateTime]::UtcNow.AddSeconds(4); while ([DateTime]::UtcNow -lt $until) {}') -WindowStyle Hidden -PassThru
    Start-Sleep -Seconds 4
}
if ($FixtureMode -ceq "child_memory") {
    $child = Start-Process -FilePath (Get-Command pwsh).Source -ArgumentList @("-NoProfile", "-Command", '$bytes = [byte[]]::new(268435456); [Array]::Fill[byte]($bytes, 1); Start-Sleep -Seconds 4') -WindowStyle Hidden -PassThru
    Start-Sleep -Seconds 4
}

$outputIndex = [Array]::IndexOf($Remaining, "--output-last-message")
if ($outputIndex -lt 0) { $outputIndex = [Array]::IndexOf($Remaining, "-o") }
if ($outputIndex -lt 0) { throw "Fixture did not receive an output path." }
$messagePath = $Remaining[$outputIndex + 1]
$message = '{"kind":"source_change","source":"module task; fn main() -> u8 !{} { 7_u8 }","answer":null,"reason_code":null}'
[IO.File]::WriteAllText($messagePath, $message, [Text.UTF8Encoding]::new($false))

Write-Output '{"type":"thread.started","thread_id":"fixture-thread"}'
Write-Output '{"type":"item.completed","item":{"id":"item-1","type":"agent_message","text":"fixture"}}'
Write-Output '{"type":"turn.completed","usage":{"input_tokens":111,"cached_input_tokens":11,"output_tokens":22}}'
[Console]::Error.WriteLine("fixture stderr")
exit 0
'@
    [IO.File]::WriteAllText($fake, $fakeSource, [Text.UTF8Encoding]::new($false))

    $capture = Join-Path $temporary "capture.json"
    $output = Join-Path $temporary "normal"
    $oldSentinel = [Environment]::GetEnvironmentVariable("ANVL_LAUNCHER_SECRET_SENTINEL", "Process")
    [Environment]::SetEnvironmentVariable("ANVL_LAUNCHER_SECRET_SENTINEL", "must-not-cross", "Process")
    try {
        & $launcher -Mode Calibrate -TaskId DR01-V1 -Condition C0 -Model fixture-model -CliPath (Get-Command pwsh).Source -CliPrefixArguments @("-NoProfile", "-File", $fake, "-CapturePath", $capture) -OutputPath $output | Out-Null
    }
    finally {
        [Environment]::SetEnvironmentVariable("ANVL_LAUNCHER_SECRET_SENTINEL", $oldSentinel, "Process")
    }

    $invocation = Get-Content -Raw -LiteralPath $capture | ConvertFrom-Json
    $record = Get-Content -Raw -LiteralPath (Join-Path $output "calibration-record.json") | ConvertFrom-Json
    $hostRecord = Get-Content -Raw -LiteralPath (Join-Path $output "host-record.json") | ConvertFrom-Json
    $packet = Get-Content -Raw -LiteralPath (Join-Path $output "public-cell.json") | ConvertFrom-Json
    $transcript = Get-Content -Raw -LiteralPath (Join-Path $output "transcript.json")

    Assert ($record.status -ceq "calibration_complete" -and -not $record.scored) "Calibration result status is wrong."
    Assert ($packet.task.task_id -ceq "DR01-V1" -and $null -eq $packet.task.PSObject.Properties["oracle"]) "Public packet is wrong or leaks an oracle."
    Assert ($hostRecord.audit.model_input_tokens -eq 111 -and $hostRecord.audit.model_output_tokens -eq 22) "Usage was not captured from JSONL."
    Assert ($hostRecord.audit.tool_calls -eq 0 -and $hostRecord.audit.compiler_invocations -eq 0) "Tool-free calibration invented tool use."
    Assert ($hostRecord.audit.transcript_hash -ceq (Sha256 $transcript)) "Transcript hash does not bind the exact transcript bytes."
    Assert ($hostRecord.participant.fresh_no_history -and -not $hostRecord.participant.internet_access -and -not $hostRecord.participant.ambient_repository_access) "Participant isolation attestation is wrong."
    Assert (@($invocation.environment_names | Where-Object { $_ -ceq "ANVL_LAUNCHER_SECRET_SENTINEL" }).Count -eq 0) "An undeclared host environment variable crossed into Codex."

    $argv = @($invocation.argv)
    foreach ($required in @("exec", "--ephemeral", "--ignore-user-config", "--ignore-rules", "--strict-config", "--json", "--skip-git-repo-check", "--output-schema", "--output-last-message")) {
        Assert ($argv -ccontains $required) "Missing hardened Codex argument: $required"
    }
    foreach ($disabled in @("shell_tool", "apps", "plugins", "browser_use", "browser_use_external", "computer_use", "image_generation", "multi_agent", "skill_search")) {
        $index = [Array]::IndexOf($argv, "--disable")
        Assert ($argv -ccontains $disabled) "Feature was not disabled: $disabled"
    }
    Assert (-not ($argv -ccontains "--search") -and $argv -ccontains "read-only") "Calibration accidentally enabled search or a writable shell sandbox."
    Assert ($invocation.prompt -match [regex]::Escape($packet.cell_id) -and $invocation.prompt -match "Return only one JSON object") "Prompt is not bound to the public cell and output contract."
    Assert ($transcript -match 'fixture stderr' -and $transcript -match 'turn.completed') "Combined stdout/stderr transcript is incomplete."
    Assert ($record.workspace_removed -eq $true -and -not (Test-Path -LiteralPath ([string]$record.workspace_path))) "Ephemeral workspace survived calibration."

    $toolCapture = Join-Path $temporary "tool-capture.json"
    $toolOutput = Join-Path $temporary "tool"
    & $launcher -Mode Calibrate -TaskId DR01-V1 -Condition C0 -Model fixture-model -ToolDepth ordinary -McpPath $fake -CliPath (Get-Command pwsh).Source -CliPrefixArguments @("-NoProfile", "-File", $fake, "-CapturePath", $toolCapture) -OutputPath $toolOutput | Out-Null
    $toolInvocation = Get-Content -Raw -LiteralPath $toolCapture | ConvertFrom-Json
    $toolRecord = Get-Content -Raw -LiteralPath (Join-Path $toolOutput "calibration-record.json") | ConvertFrom-Json
    $toolHostRecord = Get-Content -Raw -LiteralPath (Join-Path $toolOutput "host-record.json") | ConvertFrom-Json
    Assert (@($toolInvocation.argv | Where-Object { $_ -match '^mcp_servers\.anvl\.(command|args)=' }).Count -eq 2) "Bounded MCP configuration was not supplied exactly."
    Assert ($toolRecord.status -ceq "calibration_incomplete_tool_depth" -and -not $toolRecord.observed_minimum_tool_depth) "Missing tool use was not exposed by calibration."
    Assert ($toolHostRecord.enforcement.declared_mcp_only -and -not $toolHostRecord.enforcement.external_tools_disabled) "Declared MCP enforcement record is wrong."

    $scoreRejected = $false
    try {
        & $launcher -Mode Score -TaskId DR01-V1 -Condition C0 -Model fixture-model -CliPath (Get-Command pwsh).Source -CliPrefixArguments @("-NoProfile", "-File", $fake, "-CapturePath", $capture) -OutputPath (Join-Path $temporary "score") *> $null
    }
    catch { $scoreRejected = $_.Exception.Message -match "ExecuteScoredRollout" }
    Assert $scoreRejected "Scored execution did not require the explicit run switch."

    $tamperedFreezePath = Join-Path $temporary "tampered-freeze.json"
    $tamperedFreeze = Get-Content -Raw -LiteralPath (Join-Path $root "scoring-freeze.json") | ConvertFrom-Json
    $tamperedFreeze.files.'experiments/agent-usability-001/scored-prompt.txt' = "sha256:$('0' * 64)"
    [IO.File]::WriteAllText($tamperedFreezePath, ($tamperedFreeze | ConvertTo-Json -Depth 12), [Text.UTF8Encoding]::new($false))
    $tamperedFreezeRejected = $false
    try {
        & $launcher -Mode Score -TaskId DR01-V1 -Condition C0 -Model fixture-model -ToolDepth ordinary -McpPath $fake `
            -CliPath (Get-Command pwsh).Source -CliPrefixArguments @("-NoProfile", "-File", $fake, "-CapturePath", (Join-Path $temporary "tampered-capture.json")) `
            -OutputPath (Join-Path $temporary "tampered-score") -BatchPath (Join-Path $temporary "tampered-batch") `
            -ScoringFreezePath $tamperedFreezePath -ExecuteScoredRollout *> $null
    }
    catch { $tamperedFreezeRejected = $_.Exception.Message -match "Frozen scoring artifact changed" }
    Assert $tamperedFreezeRejected "A tampered scoring freeze was accepted."

    $scoreCapture = Join-Path $temporary "score-capture.json"
    $scoreOutput = Join-Path $temporary "score-executed"
    $scoreBatch = Join-Path $temporary "score-batch"
    & $launcher -Mode Score -TaskId DR01-V1 -Condition C0 -Model fixture-model -ToolDepth ordinary -McpPath $fake `
        -CliPath (Get-Command pwsh).Source -CliPrefixArguments @("-NoProfile", "-File", $fake, "-CapturePath", $scoreCapture) `
        -OutputPath $scoreOutput -BatchPath $scoreBatch -ExecuteScoredRollout | Out-Null
    $scoreRecord = Get-Content -Raw -LiteralPath (Join-Path $scoreOutput "scored-execution-record.json") | ConvertFrom-Json
    $cellResult = Get-Content -Raw -LiteralPath (Join-Path $scoreOutput "cell-result.json") | ConvertFrom-Json
    $batchCells = @(Get-ChildItem -LiteralPath (Join-Path $scoreBatch "cells") -File)
    Assert ($scoreRecord.scored -and $scoreRecord.status -ceq "scored_cell_complete" -and
        $cellResult.outcome -ceq "incorrect_change" -and $batchCells.Count -eq 1) "Explicit scoring did not produce one deterministic durable result."
    $duplicateRejected = $false
    try {
        & $launcher -Mode Score -TaskId DR01-V1 -Condition C0 -Model fixture-model -ToolDepth ordinary -McpPath $fake `
            -CliPath (Get-Command pwsh).Source -CliPrefixArguments @("-NoProfile", "-File", $fake, "-CapturePath", (Join-Path $temporary "duplicate-capture.json")) `
            -OutputPath (Join-Path $temporary "duplicate-score") -BatchPath $scoreBatch -ExecuteScoredRollout *> $null
    }
    catch { $duplicateRejected = $_.Exception.Message -match "already exists" }
    Assert $duplicateRejected "A scored cell could overwrite its existing durable batch result."

    $slowOutput = Join-Path $temporary "slow"
    & $launcher -Mode Calibrate -TaskId DR01-V1 -Condition C0 -Model fixture-model -CliPath (Get-Command pwsh).Source -CliPrefixArguments @("-NoProfile", "-File", $fake, "-CapturePath", (Join-Path $temporary "slow-capture.json"), "-FixtureMode", "slow") -OutputPath $slowOutput -WallSeconds 1 | Out-Null
    $slow = Get-Content -Raw -LiteralPath (Join-Path $slowOutput "calibration-record.json") | ConvertFrom-Json
    Assert ($slow.status -ceq "wall_budget_exhausted" -and $slow.wall_budget_exhausted) "Wall-time enforcement did not fail closed."

    $cpuOutput = Join-Path $temporary "child-cpu"
    & $launcher -Mode Calibrate -TaskId DR01-V1 -Condition C0 -Model fixture-model -CliPath (Get-Command pwsh).Source -CliPrefixArguments @("-NoProfile", "-File", $fake, "-CapturePath", (Join-Path $temporary "cpu-capture.json"), "-FixtureMode", "child_cpu") -OutputPath $cpuOutput -WallSeconds 10 -CpuSeconds 1 | Out-Null
    $cpu = Get-Content -Raw -LiteralPath (Join-Path $cpuOutput "calibration-record.json") | ConvertFrom-Json
    $cpuHost = Get-Content -Raw -LiteralPath (Join-Path $cpuOutput "host-record.json") | ConvertFrom-Json
    Assert ($cpu.status -ceq "cpu_budget_exhausted" -and $cpu.cpu_budget_exhausted -and
        $cpuHost.enforcement.process_accounting_scope -ceq "windows_job_object_process_tree" -and
        $cpuHost.audit.process_count_peak -ge 2) "Child CPU was not contained and charged to the rollout."

    $memoryOutput = Join-Path $temporary "child-memory"
    & $launcher -Mode Calibrate -TaskId DR01-V1 -Condition C0 -Model fixture-model -CliPath (Get-Command pwsh).Source -CliPrefixArguments @("-NoProfile", "-File", $fake, "-CapturePath", (Join-Path $temporary "memory-capture.json"), "-FixtureMode", "child_memory") -OutputPath $memoryOutput -WallSeconds 10 -PeakWorkingSetMiB 200 | Out-Null
    $memory = Get-Content -Raw -LiteralPath (Join-Path $memoryOutput "calibration-record.json") | ConvertFrom-Json
    $memoryHost = Get-Content -Raw -LiteralPath (Join-Path $memoryOutput "host-record.json") | ConvertFrom-Json
    Assert ($memory.status -ceq "memory_budget_exhausted" -and $memory.memory_budget_exhausted -and
        $memoryHost.audit.process_count_peak -ge 2) "Child memory was not contained and charged to the rollout."
}
finally {
    if (Test-Path -LiteralPath $temporary) { Remove-Item -Recurse -Force -LiteralPath $temporary }
}

Write-Host "M1E-004 Codex launcher tests passed: public-only input, hardened no-tool CLI, scrubbed environment, exact transcript/usage capture, ephemeral cleanup, aggregate process-tree limits, and explicit immutable scored batches."
