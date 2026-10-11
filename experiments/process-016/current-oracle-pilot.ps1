# Unscored current-compiler requalification; frozen oracle-pilot.ps1 is unchanged.
$ErrorActionPreference = "Stop"
$repoRoot = Split-Path -Parent (Split-Path -Parent $PSScriptRoot)
$root = Join-Path $repoRoot "experiments/agent-usability-001"

function Assert([bool]$Condition, [string]$Message) {
    if (-not $Condition) { throw $Message }
}

$corpus = (& (Join-Path $root "harness.ps1") -Mode Corpus | Out-String) | ConvertFrom-Json
$binary = if ($IsWindows) { Join-Path $repoRoot "target/debug/anvl-change.exe" } else { Join-Path $repoRoot "target/debug/anvl-change" }
& cargo build -q -p anvl-change --locked --offline
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
Assert (Test-Path -LiteralPath $binary -PathType Leaf) "anvl-change binary is missing."

$temporary = Join-Path ([IO.Path]::GetTempPath()) ("anvl-m1e004-" + [Guid]::NewGuid().ToString("N"))
$null = New-Item -ItemType Directory -Path $temporary
$validated = 0
$mutationsKilled = 0
try {
    foreach ($task in $corpus.tasks) {
        if ($task.oracle.success_kind -cne "source_change" -or $null -eq $task.oracle.gold_source) { continue }
        $family = ([string]$task.public.task_id).Substring(0, 2)
        $class = switch ($family) {
            "DR" { "repair" }
            "TH" { "hole" }
            "RF" { "refactor" }
            "HA" { "repair" }
            default { throw "Unexpected source-change family: $family" }
        }
        $expected = [int]$task.oracle.accepted_observations[0]
        $stem = [string]$task.public.task_id
        $base = Join-Path $temporary "$stem-base.anvl"
        $candidate = Join-Path $temporary "$stem-candidate.anvl"
        $proposal = Join-Path $temporary "$stem-proposal.bin"
        $validation = Join-Path $temporary "$stem-validation.bin"
        [IO.File]::WriteAllText($base, [string]$task.public.source, [Text.UTF8Encoding]::new($false))
        [IO.File]::WriteAllText($candidate, [string]$task.oracle.gold_source, [Text.UTF8Encoding]::new($false))
        & $binary change propose --admission-budget '100000,10000,128' semantic $class $expected 1 $stem $base $candidate benchmark-author $proposal *> $null
        Assert ($LASTEXITCODE -eq 0) "Gold proposal failed: $stem"
        & $binary change validate --admission-budget '100000,10000,128' $class $expected $stem 1 $base $proposal 100000 $validation *> $null
        Assert ($LASTEXITCODE -eq 0) "Gold validation failed: $stem"
        $validated++

        $mutantSources = @(
            "module task; fn main() -> u8 !{} { 0_u8 }",
            "module task; fn main() -> u8 !{} { true }",
            "module task; fn main() -> u8 !{} { ?survivor }"
        )
        for ($mutationIndex = 0; $mutationIndex -lt $mutantSources.Count; $mutationIndex++) {
            $mutant = Join-Path $temporary "$stem-mutant-$mutationIndex.anvl"
            $mutantProposal = Join-Path $temporary "$stem-mutant-$mutationIndex-proposal.bin"
            $mutantValidation = Join-Path $temporary "$stem-mutant-$mutationIndex-validation.bin"
            [IO.File]::WriteAllText($mutant, $mutantSources[$mutationIndex], [Text.UTF8Encoding]::new($false))
            & $binary change propose --admission-budget '100000,10000,128' semantic $class $expected 1 $stem $base $mutant benchmark-author $mutantProposal *> $null
            if ($LASTEXITCODE -ne 0) {
                $mutationsKilled++
                continue
            }
            & $binary change validate --admission-budget '100000,10000,128' $class $expected $stem 1 $base $mutantProposal 100000 $mutantValidation *> $null
            Assert ($LASTEXITCODE -ne 0) "Oracle mutation survived: $stem mutation $mutationIndex"
            $mutationsKilled++
        }
    }
}
finally {
    if (Test-Path -LiteralPath $temporary) {
        $resolvedTemporary = (Resolve-Path -LiteralPath $temporary).Path
        Assert ([IO.Path]::GetDirectoryName($resolvedTemporary) -eq [IO.Path]::GetTempPath().TrimEnd('\', '/') -and
            [IO.Path]::GetFileName($resolvedTemporary) -match '^anvl-m1e004-[0-9a-f]{32}$') "Unsafe pilot cleanup path."
        Remove-Item -Recurse -Force -LiteralPath $resolvedTemporary
    }
}

Assert ($validated -eq 65) "Expected 65 source-change gold validations, found $validated."
Assert ($mutationsKilled -eq 195) "Expected 195 killed source mutations, found $mutationsKilled."
[ordered]@{
    schema = "anvl-agent-usability-oracle-pilot/1"
    experiment_id = "agent-usability-001"
    scored = $false
    source_change_gold_validated = $validated
    seeded_source_mutations_killed = $mutationsKilled
    structured_answer_tasks = @($corpus.tasks | Where-Object { $_.oracle.success_kind -ceq "structured_answer" }).Count
    abstention_tasks = @($corpus.tasks | Where-Object { $_.oracle.abstention_required }).Count
    dependency_change = $false
} | ConvertTo-Json
