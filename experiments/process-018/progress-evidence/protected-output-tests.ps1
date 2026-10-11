$ErrorActionPreference = 'Stop'
. (Join-Path $PSScriptRoot 'progress.ps1') -Library
# Native temporary storage avoids repeating small fixture I/O across WSL's Windows mount.
$testBase = if ($IsLinux) { Join-Path ([IO.Path]::GetTempPath()) 'anvl-progress-tests' }
    else { Join-Path (Split-Path -Parent $PSScriptRoot) 'target/process-018/progress-tests' }
$testRoot = Join-Path $testBase ([guid]::NewGuid().ToString('N'))

function Put([string]$Name, [string]$Text) {
    $path = Join-Path $testRoot $Name
    $null = New-Item -ItemType Directory -Force -Path (Split-Path -Parent $path)
    [IO.File]::WriteAllText($path, $Text, [Text.UTF8Encoding]::new($false))
}
function Has([string]$Text, [string]$Expected) {
    if (-not $Text.Contains($Expected, [StringComparison]::Ordinal)) { throw "Missing literal: $Expected" }
}
function Reject([scriptblock]$Action, [string]$Expected) {
    try { & $Action } catch { Has $_.Exception.Message $Expected; return }
    throw "Expected rejection: $Expected"
}

Put 'tasks/LOG-001.json' '{"id":"LOG-001","status":"complete","objective":"Freeze input contract","depends_on":[]}'
Put 'tasks/LOG-002.json' '{"id":"LOG-002","status":"in_progress","objective":"Source buffer support","depends_on":["LOG-001","M7-GATE"]}'
Put 'tasks/M1-CLOSE-001.json' '{"id":"M1-CLOSE-001","status":"complete","objective":"Close bounded milestone","depends_on":[]}'
Put 'evidence/quality/LOG-002.json' '{"task_id":"LOG-002","status":"pending","reason":"Current replay needed"}'
Put 'experiments/log-cli-001/plan.md' @'
# Application
## Current execution
Next: execute flush. [Evidence](results.json).
## Historical checkpoint
Old completed statement must not leak into current execution.
'@
Put 'experiments/log-cli-001/results.json' '{}'
Put 'research/language-feature-inventory-2026.md' @'
# Features
## ANVL evidence and status vocabulary
B = bounded, L = layered, D = deferred, U = unassessed.
## Normalized feature coverage
| ID | Programmer capability; useful comparators | ANVL status and evidence | Smallest useful coverage probe |
| --- | --- | --- | --- |
| F01 | Functions | B for scalar calls; L elsewhere | Real source call |
## Other material
Not feature progress.
'@
Put 'experiments/native-backend-001/proposal.md' @'
# Native
## Ordered implementation slices after approval
| Slice | Depends on | Deliverable and exit condition |
| --- | --- | --- |
| M3-001 Native admission | accepted 0044 | Reject stale SDK |
## Revisit
Other notes.
'@
Put 'anvl_unified_development_guide_v0_4.md' @'
# Guide
| Reference program | First bounded slice | Primary proof surface | Earliest stage |
| --- | --- | --- | --- |
| Embedded database | Page store | Durability | M3 |
'@
Put 'experiments/process-018/ecosystem-validation-path.md' @'
# Ecosystem
## Direction and responsibilities
| Project | Intended responsibility | Boundary |
| --- | --- | --- |
| FORGE | Consistent commands | Planned integration |
## Staged path and evidence
1. Finish alpha before [FORGE](../../README.md).
## Self stabilization and bounded recovery
Not part of the staged path.
'@
Put 'README.md' '# Fixture'

$first = Get-ProgressDashboard $testRoot
Has $first '| [LOG-002](tasks/LOG-002.json) | in_progress |'
Has $first '| [M1-CLOSE-001](tasks/M1-CLOSE-001.json) | complete |'
Has $first '| LOG | 1 | 1 | 0 | 0 | 2 |'
Has $first 'Current replay needed'
Has $first 'M7-GATE (no task card)'
Has $first '| F01 | Functions | B for scalar calls; L elsewhere | Real source call |'
Has $first 'Embedded database'
Has $first 'roadmap only (no task card)'
Has $first '[Evidence](experiments/log-cli-001/results.json)'
Has $first '[FORGE](README.md)'
if ($first.Contains('Old completed statement')) { throw 'Historical execution leaked into current view.' }
if ($first -cne (Get-ProgressDashboard $testRoot)) { throw 'Nondeterministic view.' }
Write-ProgressDashboard $testRoot
Assert-ProgressDashboard $testRoot
Put 'PROGRESS.md' ($first + 'tampered')
Reject { Assert-ProgressDashboard $testRoot } 'stale progress dashboard'
Write-ProgressDashboard $testRoot

Put 'tasks/LOG-001.json' '{"id":"LOG-001","status":"in_progress","objective":"Reopened contract","depends_on":[]}'
$changed = Get-ProgressDashboard $testRoot
Has $changed 'LOG-001 (in_progress)'
Reject { Assert-ProgressDashboard $testRoot } 'stale progress dashboard'
Write-ProgressDashboard $testRoot
Assert-ProgressDashboard $testRoot

Put 'tasks/M3-001.json' '{"id":"M3-001","status":"planned","objective":"Native admission","depends_on":[]}'
$changed = Get-ProgressDashboard $testRoot
Has $changed '| [M3-001](tasks/M3-001.json) | planned |'
if ($changed.Contains('roadmap only (no task card)')) { throw 'Roadmap did not pick up new task card.' }

Put 'tasks/LOG-001.json' '{"id":"LOG-001","status":"approved","objective":"Bad state"}'
Reject { Get-ProgressDashboard $testRoot } 'invalid task'
Put 'tasks/LOG-001.json' '{"id":"LOG-999","status":"complete","objective":"Wrong identity"}'
Reject { Get-ProgressDashboard $testRoot } 'invalid task'
Put 'tasks/LOG-001.json' '{"id":"LOG-001","status":"complete","objective":"Freeze input contract"}'

$features = [IO.File]::ReadAllText((Join-Path $testRoot 'research/language-feature-inventory-2026.md'))
Put 'research/language-feature-inventory-2026.md' ($features.Replace('| F01 |', '| F02 |'))
Has (Get-ProgressDashboard $testRoot) '| F02 | Functions |'
Put 'research/language-feature-inventory-2026.md' ($features.Replace('## Other material', "| F01 | Duplicate | U | Missing |`n## Other material"))
Reject { Get-ProgressDashboard $testRoot } 'duplicate feature'
Put 'research/language-feature-inventory-2026.md' $features
Put 'experiments/log-cli-001/plan.md' "## Current execution`nNext: run source buffers.`n## History`nOld"
Has (Get-ProgressDashboard $testRoot) 'Next: run source buffers.'
Put 'experiments/log-cli-001/plan.md' '## Removed current heading'
Reject { Get-ProgressDashboard $testRoot } 'missing section'
Put 'experiments/log-cli-001/plan.md' "## Current execution`n[Escape](../../../outside.md)`n"
Reject { Get-ProgressDashboard $testRoot } 'escaped progress link'
Put 'experiments/log-cli-001/plan.md' "## Current execution`n[Missing](missing.json)`n"
Reject { Get-ProgressDashboard $testRoot } 'missing progress link'
Put 'experiments/log-cli-001/plan.md' "## Current execution`nNext: flush.`n## Current execution`nDuplicate."
Reject { Get-ProgressDashboard $testRoot } 'duplicate heading'
Put 'experiments/log-cli-001/plan.md' "## Current execution`nNext: flush.`n"

Put 'evidence/quality/LOG-002.json' '{"task_id":"LOG-002","status":"pending","reason":"Reopened current-input qualification"}'
Has (Get-ProgressDashboard $testRoot) 'Reopened current-input qualification'
Put 'evidence/quality/LOG-002.json' '{"task_id":"LOG-001","status":"pending"}'
Reject { Get-ProgressDashboard $testRoot } 'invalid quality record'
Put 'evidence/quality/LOG-002.json' '{"task_id":"LOG-002","status":"approved"}'
Reject { Get-ProgressDashboard $testRoot } 'invalid quality record'
Put 'evidence/quality/LOG-002.json' '{"task_id":"LOG-002","status":"pending","reason":"Current replay needed"}'
Write-ProgressDashboard $testRoot
$before = [IO.File]::ReadAllText((Join-Path $testRoot 'PROGRESS.md'))
Put 'research/language-feature-inventory-2026.md' ($features.Replace('| Real source call |', '| Extra | Real source call |'))
Reject { Write-ProgressDashboard $testRoot } 'malformed progress table'
if ([IO.File]::ReadAllText((Join-Path $testRoot 'PROGRESS.md')) -cne $before) { throw 'Failed generation overwrote prior output.' }
Put 'research/language-feature-inventory-2026.md' $features
$taskBefore = [IO.File]::ReadAllText((Join-Path $testRoot 'tasks/LOG-002.json'))
Write-ProgressDashboard $testRoot
Assert-ProgressDashboard $testRoot
if ([IO.File]::ReadAllText((Join-Path $testRoot 'tasks/LOG-002.json')) -cne $taskBefore) { throw 'Generator modified a task.' }
Reject { Get-ProgressPath $testRoot '../outside.md' } 'escaped progress link/path'
if ($IsLinux) {
    # A fixture-only link must not redirect writes to another file.
    Put 'protected.md' 'do not overwrite'
    $link = Join-Path $testRoot 'linked'
    $null = New-Item -ItemType Directory -Path $link
    $null = New-Item -ItemType SymbolicLink -Path (Join-Path $link 'PROGRESS.md') -Target (Join-Path $testRoot 'protected.md')
    Reject { Write-ProgressDashboard $link } 'reparse progress path'
    Has ([IO.File]::ReadAllText((Join-Path $testRoot 'protected.md'))) 'do not overwrite'
    $dangling = Join-Path $testRoot 'dangling'
    $null = New-Item -ItemType Directory -Path $dangling
    $null = New-Item -ItemType SymbolicLink -Path (Join-Path $dangling 'PROGRESS.md') -Target (Join-Path $testRoot 'missing.md')
    Reject { Write-ProgressDashboard $dangling } 'reparse progress path'
    if (Test-Path -LiteralPath (Join-Path $testRoot 'missing.md')) { throw 'Generator followed a dangling output link.' }
}

Write-Output 'Progress tests passed: literal task/feature/program/native anchors and counts, compound task IDs, dependency and quality propagation, deterministic generation, stale/tampered rejection, new tasks, invalid identity/status, duplicate features/headings, changed execution, malformed tables, preserved inputs/output and link containment. Linux additionally checks symlink write refusal.'
