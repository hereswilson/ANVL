param(
    [switch]$SkipRust
)

$ErrorActionPreference = "Stop"
$repoRoot = Split-Path -Parent $PSScriptRoot
$caseIndex = Get-Content -Raw -LiteralPath (Join-Path $repoRoot "conformance/cases/change/index.json") | ConvertFrom-Json
$tasks = Get-Content -Raw -LiteralPath (Join-Path $repoRoot $caseIndex.task_corpus) | ConvertFrom-Json

if ($caseIndex.schema -cne "anvl-change-conformance-cases/1" -or
    $tasks.schema -cne "anvl-verified-change-tasks/1" -or
    @($tasks.tasks).Count -ne 12 -or
    [int]$caseIndex.accepted_workflows -ne 24) {
    throw "Verified-change conformance corpus is incomplete or has an unknown schema."
}

$ids = [Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)
foreach ($task in $tasks.tasks) {
    if (-not $ids.Add([string]$task.id) -or $task.class -notin @("repair", "refactor", "hole")) {
        throw "Invalid verified-change task: $($task.id)"
    }
}

if (-not $SkipRust) {
    & cargo test -q -p anvl-change
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
    & cargo build -q -p anvl-change --bin anvl-change
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

    $binaryName = if ($IsWindows) { "anvl-change.exe" } else { "anvl-change" }
    $binary = Join-Path $repoRoot "target/debug/$binaryName"
    $tempBase = [IO.Path]::GetFullPath([IO.Path]::GetTempPath())
    $runRoot = [IO.Path]::GetFullPath((Join-Path $tempBase "anvl-change-conformance-$([Guid]::NewGuid().ToString('N'))"))
    if (-not $runRoot.StartsWith($tempBase, [StringComparison]::OrdinalIgnoreCase)) {
        throw "Refusing unsafe verified-change temporary path: $runRoot"
    }
    $null = New-Item -ItemType Directory -Path $runRoot
    $encoding = [Text.UTF8Encoding]::new($false)
    $completed = 0
    $evidenceLines = [Collections.Generic.List[string]]::new()
    try {
        foreach ($task in $tasks.tasks) {
            foreach ($mode in @("text", "semantic")) {
                $caseRoot = Join-Path $runRoot "$($task.id)-$mode"
                $null = New-Item -ItemType Directory -Path $caseRoot
                $base = Join-Path $caseRoot "base.anvl"
                $candidate = Join-Path $caseRoot "candidate.anvl"
                $proposal = Join-Path $caseRoot "proposal.cap"
                $validation = Join-Path $caseRoot "validation.cap"
                $approval = Join-Path $caseRoot "approval.cap"
                $output = Join-Path $caseRoot "generation.anvl"
                $application = Join-Path $caseRoot "application.cap"
                [IO.File]::WriteAllText($base, [string]$task.base, $encoding)
                [IO.File]::WriteAllText($candidate, [string]$task.candidate, $encoding)
                $baseHash = (Get-FileHash -Algorithm SHA256 -LiteralPath $base).Hash

                $proposeResult = (& $binary change propose --admission-budget 100000,10000,128 $mode $task.class $task.expected 1 $task.id $base $candidate agent $proposal | Out-String).Trim()
                if ($LASTEXITCODE -ne 0) { throw "Propose failed: $($task.id)/$mode" }
                $validateResult = (& $binary change validate --admission-budget 100000,10000,128 $task.class $task.expected $task.id 1 $base $proposal 100000 $validation | Out-String).Trim()
                if ($LASTEXITCODE -ne 0) { throw "Validate failed: $($task.id)/$mode" }
                $approveResult = (& $binary change approve $proposal $validation owner $approval | Out-String).Trim()
                if ($LASTEXITCODE -ne 0) { throw "Approve failed: $($task.id)/$mode" }
                $applyResult = (& $binary change apply $base $proposal $validation $approval $output $application | Out-String).Trim()
                if ($LASTEXITCODE -ne 0) { throw "Apply failed: $($task.id)/$mode" }
                $replayed = (& $binary change replay --admission-budget 100000,10000,128 $task.class $task.expected $task.id $base $proposal $validation $approval $application | Out-String).Trim()
                if ($LASTEXITCODE -ne 0 -or $replayed -cne [string]$task.expected) {
                    throw "Replay failed: $($task.id)/$mode"
                }
                if ((Get-FileHash -Algorithm SHA256 -LiteralPath $base).Hash -cne $baseHash -or
                    (Get-Content -Raw -LiteralPath $output) -cne [string]$task.candidate) {
                    throw "Create-only output invariant failed: $($task.id)/$mode"
                }
                $recordHashes = @($proposal, $validation, $approval, $application) | ForEach-Object {
                    (Get-FileHash -Algorithm SHA256 -LiteralPath $_).Hash.ToLowerInvariant()
                }
                $evidenceLines.Add((@(
                    [string]$task.id, $mode, $proposeResult, $validateResult, $approveResult,
                    $applyResult, $replayed, ($recordHashes -join ":")
                ) -join "|"))
                $completed++
            }
        }
    }
    finally {
        if (Test-Path -LiteralPath $runRoot) {
            Remove-Item -Recurse -Force -LiteralPath $runRoot
        }
    }
    if ($completed -ne 24) { throw "Expected 24 verified-change workflows, found $completed." }
    $evidenceText = ($evidenceLines -join "`n")
    $evidenceHash = [Convert]::ToHexString([Security.Cryptography.SHA256]::HashData([Text.Encoding]::UTF8.GetBytes($evidenceText))).ToLowerInvariant()
}

if ($SkipRust) {
    Write-Host "Verified-change corpus metadata verified: 12 tasks, 24 declared workflow cases, $(@($caseIndex.required_rejections).Count) declared rejection classes; no workflow execution."
} else {
    Write-Host "Verified-change conformance verified: 24 frozen task/mode workflows executed; artifact_hash sha256:$evidenceHash."
}
