param(
    [string]$TaskId = "refactor-001"
)

$ErrorActionPreference = "Stop"
$repoRoot = Split-Path -Parent $PSScriptRoot
$corpus = Get-Content -Raw -LiteralPath (Join-Path $repoRoot "experiments/verified-change-001/tasks/index.json") | ConvertFrom-Json
$task = @($corpus.tasks | Where-Object id -CEQ $TaskId)
if ($task.Count -ne 1) { throw "Unknown or duplicate review task: $TaskId" }
$task = $task[0]
& cargo build -q -p anvl-change --bin anvl-change
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
$binaryName = if ($IsWindows) { "anvl-change.exe" } else { "anvl-change" }
$binary = Join-Path $repoRoot "target/debug/$binaryName"
$tempBase = [IO.Path]::GetFullPath([IO.Path]::GetTempPath())
$runRoot = [IO.Path]::GetFullPath((Join-Path $tempBase "anvl-change-review-$([Guid]::NewGuid().ToString('N'))"))
if (-not $runRoot.StartsWith($tempBase, [StringComparison]::OrdinalIgnoreCase)) {
    throw "Refusing unsafe review path: $runRoot"
}
$null = New-Item -ItemType Directory -Path $runRoot
$encoding = [Text.UTF8Encoding]::new($false)
try {
    $base = Join-Path $runRoot "base.anvl"
    $candidate = Join-Path $runRoot "candidate.anvl"
    [IO.File]::WriteAllText($base, [string]$task.base, $encoding)
    [IO.File]::WriteAllText($candidate, [string]$task.candidate, $encoding)
    Write-Output "TASK $($task.id): $($task.issue)"
    Write-Output "BASE:`n$($task.base)"
    foreach ($mode in @("text", "semantic")) {
        $proposal = Join-Path $runRoot "$mode-proposal.cap"
        $validation = Join-Path $runRoot "$mode-validation.cap"
        $null = & $binary change propose --admission-budget 100000,10000,128 $mode $task.class $task.expected 1 $task.id $base $candidate agent $proposal
        if ($LASTEXITCODE -ne 0) { throw "Review proposal failed: $($task.id)/$mode" }
        $null = & $binary change validate --admission-budget 100000,10000,128 $task.class $task.expected $task.id 1 $base $proposal 100000 $validation
        if ($LASTEXITCODE -ne 0) { throw "Review validation failed: $($task.id)/$mode" }
        Write-Output "`n=== $($mode.ToUpperInvariant()) VIEW ==="
        & $binary change review $proposal $validation
        if ($LASTEXITCODE -ne 0) { throw "Review view failed: $($task.id)/$mode" }
        Write-Output "RAW CONTEXT (optional): $validation"
    }
}
finally {
    if (Test-Path -LiteralPath $runRoot) {
        Remove-Item -Recurse -Force -LiteralPath $runRoot
    }
}
