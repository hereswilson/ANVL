param(
    [ValidateRange(1, 20)]
    [int]$Iterations = 3
)

$ErrorActionPreference = "Stop"
$repoRoot = Split-Path -Parent $PSScriptRoot
$tasks = Get-Content -Raw -LiteralPath (Join-Path $repoRoot "experiments/verified-change-001/tasks/index.json") | ConvertFrom-Json
& cargo build -q -p anvl-change --bin anvl-change
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
$binaryName = if ($IsWindows) { "anvl-change.exe" } else { "anvl-change" }
$binary = Join-Path $repoRoot "target/debug/$binaryName"
$tempBase = [IO.Path]::GetFullPath([IO.Path]::GetTempPath())
$runRoot = [IO.Path]::GetFullPath((Join-Path $tempBase "anvl-change-measure-$([Guid]::NewGuid().ToString('N'))"))
if (-not $runRoot.StartsWith($tempBase, [StringComparison]::OrdinalIgnoreCase)) {
    throw "Refusing unsafe verified-change measurement path: $runRoot"
}
$null = New-Item -ItemType Directory -Path $runRoot
$encoding = [Text.UTF8Encoding]::new($false)
$observations = @()

function Median([long[]]$Values) {
    $ordered = @($Values | Sort-Object)
    $ordered[[int][Math]::Floor($ordered.Count / 2)]
}

try {
    for ($iteration = 0; $iteration -lt $Iterations; $iteration++) {
        foreach ($task in $tasks.tasks) {
            foreach ($mode in @("text", "semantic")) {
                $caseRoot = Join-Path $runRoot "$iteration-$($task.id)-$mode"
                $null = New-Item -ItemType Directory -Path $caseRoot
                $base = Join-Path $caseRoot "base.anvl"
                $candidate = Join-Path $caseRoot "candidate.anvl"
                $proposal = Join-Path $caseRoot "proposal.cap"
                $validation = Join-Path $caseRoot "validation.cap"
                $approval = Join-Path $caseRoot "approval.cap"
                $output = Join-Path $caseRoot "task.anvl"
                $application = Join-Path $caseRoot "application.cap"
                [IO.File]::WriteAllText($base, [string]$task.base, $encoding)
                [IO.File]::WriteAllText($candidate, [string]$task.candidate, $encoding)
                $watch = [Diagnostics.Stopwatch]::StartNew()
                $null = & $binary change propose --admission-budget 100000,10000,128 $mode $task.class $task.expected 1 $task.id $base $candidate agent $proposal
                if ($LASTEXITCODE -ne 0) { throw "Measurement proposal failed: $($task.id)/$mode" }
                $null = & $binary change validate --admission-budget 100000,10000,128 $task.class $task.expected $task.id 1 $base $proposal 100000 $validation
                if ($LASTEXITCODE -ne 0) { throw "Measurement validation failed: $($task.id)/$mode" }
                $null = & $binary change approve $proposal $validation owner $approval
                if ($LASTEXITCODE -ne 0) { throw "Measurement approval failed: $($task.id)/$mode" }
                $null = & $binary change apply $base $proposal $validation $approval $output $application
                if ($LASTEXITCODE -ne 0) { throw "Measurement application failed: $($task.id)/$mode" }
                $replayed = (& $binary change replay --admission-budget 100000,10000,128 $task.class $task.expected $task.id $base $proposal $validation $approval $application | Out-String).Trim()
                $watch.Stop()
                if ($LASTEXITCODE -ne 0 -or $replayed -cne [string]$task.expected) {
                    throw "Measurement workflow failed: $($task.id)/$mode"
                }
                $inspection = (& $binary change inspect $validation | Out-String).Trim()
                if ($inspection -notmatch 'context_bytes=(\d+) semantic_nodes=(\d+) runtime_transitions=(\d+)') {
                    throw "Validation inspection is incomplete: $inspection"
                }
                $recordBytes = (Get-Item $proposal).Length + (Get-Item $validation).Length +
                    (Get-Item $approval).Length + (Get-Item $application).Length
                $observations += [ordered]@{
                    task = [string]$task.id
                    class = [string]$task.class
                    mode = $mode
                    iteration = $iteration
                    elapsed_microseconds = [long]($watch.ElapsedTicks * 1000000 / [Diagnostics.Stopwatch]::Frequency)
                    source_bytes = (Get-Item $candidate).Length
                    context_bytes = [long]$Matches[1]
                    semantic_nodes = [long]$Matches[2]
                    runtime_transitions = [long]$Matches[3]
                    private_record_bytes = [long]$recordBytes
                    round_trips = 5
                }
            }
        }
    }
}
finally {
    if (Test-Path -LiteralPath $runRoot) {
        Remove-Item -Recurse -Force -LiteralPath $runRoot
    }
}

$modeResults = @()
foreach ($mode in @("text", "semantic")) {
    $values = @($observations | Where-Object mode -ceq $mode)
    $modeResults += [ordered]@{
        mode = $mode
        successful_workflows = $values.Count
        failed_workflows = 0
        median_elapsed_microseconds = Median @($values.elapsed_microseconds)
        median_source_bytes = Median @($values.source_bytes)
        median_context_bytes = Median @($values.context_bytes)
        median_private_record_bytes = Median @($values.private_record_bytes)
        maximum_semantic_nodes = ($values.semantic_nodes | Measure-Object -Maximum).Maximum
        maximum_runtime_transitions = ($values.runtime_transitions | Measure-Object -Maximum).Maximum
        round_trips_per_workflow = 5
    }
}

$duplicates = (& cargo tree -d -p anvl-change | Out-String).Trim()
[ordered]@{
    schema = "anvl-verified-change-measurement-run/1"
    task_corpus_hash = "sha256:$((Get-FileHash -Algorithm SHA256 -LiteralPath (Join-Path $repoRoot 'experiments/verified-change-001/tasks/index.json')).Hash.ToLowerInvariant())"
    iterations = $Iterations
    tasks = @($tasks.tasks).Count
    workflow_observations = $observations.Count
    modes = $modeResults
    debug_cli_bytes = (Get-Item $binary).Length
    duplicate_dependency_versions = if ([string]::IsNullOrEmpty($duplicates)) { 0 } else { @($duplicates -split "`n" | Where-Object { $_ -match ' v\d' }).Count }
    peak_memory = "not_measured_portably; semantic node counts, runtime transitions, source/context/record bytes, binary bytes, and process elapsed time are reported as bounded proxies"
    timing_scope = "five fresh CLI processes per workflow on one development machine; includes process startup and file IO; not a compiler or language performance claim"
} | ConvertTo-Json -Compress -Depth 8
