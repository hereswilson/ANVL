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
Put 'research/language-matrix/detail-profiles/anvl.md' @'
## Evidence by intent
One selected gap [Calls](../detail-features/f01.md#calls).
## F01
Outside the summary.
<!-- anvl-details.json 44136FA355B3678A1146AD16F7E8649E94FB4FC21FE77E8310C060F61CAAFF8A -->
<!-- subfeatures.json 44136FA355B3678A1146AD16F7E8649E94FB4FC21FE77E8310C060F61CAAFF8A -->
'@
Put 'research/language-matrix/detail-features/f01.md' '## Calls'
Put 'research/language-matrix/subfeatures.json' '{}'
Put 'research/language-matrix/anvl-details.json' '{}'
Put 'experiments/native-backend-001/proposal.md' @'
# Native
## Ordered implementation slices after approval
| Slice | Depends on | Deliverable and exit condition |
| --- | --- | --- |
| M3-001 Native admission | accepted 0044 | Reject stale SDK |
## Revisit
Other notes.
'@
$guide = @'
# Guide
## 65. Milestones and exit gates
| Milestone | Deliverable | Exit gate |
| --- | --- | --- |
| M1A Syntax | Parser | Clean parse equivalence |
## 66. First implementation backlog
| ID | Task |
| --- | --- |
| LOG-001 | Contract |
| LOG-002 | Buffers |
| COMP0 | Compare tools |
## 69. Initial proof applications
| Reference program | First bounded slice | Primary proof surface | Earliest stage |
| --- | --- | --- | --- |
| Embedded database | Page store | Durability | M3 |

| Program | Required pressure |
| --- | --- |
| Hostile-input parser | Bounded recovery |
## 83. Translation and adoption workstreams
```text
COMP0 Compare tools
```
'@
Put 'anvl_unified_development_guide_v0_4.md' $guide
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
Put 'crates/anvl-demo/tests/edit.rs' 'original test'
Put 'crates/anvl-demo/tests/parse.rs' 'parser test'
$register = 'research/feature-comparison-and-prospects-2026.md'
$outcomes = @'
## Product goals
Compare edit time with the [baseline](../README.md).
## Original roadmap
| Outcome | Status | Evidence and limits | Next check or trigger |
| --- | --- | --- | --- |
| M1A Syntax | Demonstrated | [Parser](../crates/anvl-demo/tests/parse.rs) and [Edit](../crates/anvl-demo/tests/edit.rs) | More cases |
| COMP0 Comparison | Planned | No cross-language run | Compare tools |
## AI-native delivery
**Next** — review a real edit.

| Outcome | Status | Evidence and limits | Next check or trigger |
| --- | --- | --- | --- |
| Checked edits | Demonstrated | [Edit](../crates/anvl-demo/tests/edit.rs) in memory | Replay |
| Review | Partial | [Edit](../crates/anvl-demo/tests/edit.rs) covers one file | Test missed callers |
| Model checking | Trial | [Proposal](../README.md) | Compare tools |
## Older research
This earlier finding stays outside the delivery view.
'@
Put $register $outcomes

$first = Get-ProgressDashboard $testRoot
Has $first '## Product goals'
Has $first 'Compare edit time with the [baseline](README.md).'
Has $first '## Original roadmap'
Has $first '1 of 3 first-backlog entries have completed cards'
Has $first '| COMP0 | no task card | Compare tools |'
Has $first '| M1A Syntax | Parser | Clean parse equivalence |'
Has $first 'One selected gap [Calls](research/language-matrix/detail-features/f01.md#calls).'
if ($first.Contains('Outside the summary.')) { throw 'Full feature matrix leaked into summary.' }
Has $first '## AI-native delivery'
Has $first '1 demonstrated, 1 partial, 0 planned, 1 trial, 0 deferred, 0 declined'
Has $first '| Review | Partial | [Edit](crates/anvl-demo/tests/edit.rs) covers one file'
Has $first '**Next** — review a real edit.'
if ($first.Contains('This earlier finding')) { throw 'Historical research leaked into delivery.' }
Has $first '| [LOG-002](tasks/LOG-002.json) | in_progress |'
Has $first '| [M1-CLOSE-001](tasks/M1-CLOSE-001.json) | complete |'
Has $first '| LOG | 1 | 1 | 0 | 0 | 2 |'
Has $first 'Current replay needed'
Has $first 'M7-GATE (no task card)'
Has $first '| F01 | Functions | B for scalar calls; L elsewhere | Real source call |'
Has $first 'Embedded database'
Has $first '| Hostile-input parser | Bounded recovery |'
Has $first '| M3-001 Native admission | no task card |'
Has $first '[Evidence](experiments/log-cli-001/results.json)'
Has $first '[FORGE](README.md)'
if ($first.Contains('Old completed statement')) { throw 'Historical execution leaked into current view.' }
if ($first -cne (Get-ProgressDashboard $testRoot)) { throw 'Nondeterministic view.' }
Write-ProgressDashboard $testRoot
Assert-ProgressDashboard $testRoot
Put $register ($outcomes.Replace('edit time', 'review time'))
Reject { Assert-ProgressDashboard $testRoot } 'stale progress dashboard'
Put $register $outcomes
foreach ($name in 'anvl-details.json', 'subfeatures.json') {
    Put "research/language-matrix/$name" '{"changed":true}'
    Reject { Write-ProgressDashboard $testRoot } "stale feature profile for $name"
    Reject { Assert-ProgressDashboard $testRoot } "stale feature profile for $name"
    if ((Read-ProgressSource $testRoot 'PROGRESS.md') -cne $first) { throw 'A stale profile overwrote the dashboard.' }
    Put "research/language-matrix/$name" '{}'
}
$delivery = Get-ProgressOutcomes $testRoot
if (($delivery.TestArgs -join ' ') -cne '-p anvl-demo --test parse -p anvl-demo --test edit') { throw 'Wrong or repeated test selection.' }
Put $register ($outcomes.Replace('M1A Syntax', 'M1B Types'))
Reject { Get-ProgressDashboard $testRoot } 'roadmap coverage'
Put $register ($outcomes.Replace('COMP0 Comparison', 'M1A Other'))
Reject { Get-ProgressDashboard $testRoot } 'duplicate roadmap ID'
Put $register $outcomes
Put 'anvl_unified_development_guide_v0_4.md' ($guide.Replace('COMP0 Compare tools', "MIG0 Translate`nCOMP0 Compare tools"))
Reject { Get-ProgressDashboard $testRoot } 'roadmap coverage'
Put 'anvl_unified_development_guide_v0_4.md' ($guide.Replace('| COMP0 |', '| LOG-001 |'))
Reject { Get-ProgressDashboard $testRoot } 'duplicate backlog ID'
Put 'anvl_unified_development_guide_v0_4.md' $guide
Put 'crates/anvl-demo/tests/parse.rs' 'changed parser test'
Reject { Assert-ProgressDashboard $testRoot } 'stale progress dashboard'
Put 'crates/anvl-demo/tests/parse.rs' 'parser test'
$passed = 'test result: ok. 3 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.01s'
$empty = 'test result: ok. 0 passed; 0 failed; 2 ignored; 0 measured; 0 filtered out; finished in 0.00s'
Has (Confirm-ProgressSuites @($passed, 'running 4 tests', $passed) 2) '2 linked suites, 6 passed, 2 ignored'
Reject { Confirm-ProgressSuites @($passed, $empty) 2 } 'Empty delivery suite'
Reject { Confirm-ProgressSuites @($passed) 2 } 'Expected 2 passing delivery suites'
Put $register ($outcomes.Replace('| Model checking | Trial |', '| Model checking | Planned |'))
Reject { Assert-ProgressDashboard $testRoot } 'stale progress dashboard'
Has (Get-ProgressDashboard $testRoot) '1 planned, 0 trials'
Put $register ($outcomes.Replace('| Trial |', '| Done |'))
Reject { Get-ProgressDashboard $testRoot } 'invalid delivery status'
Put $register ($outcomes.Replace('| Trial |', '| Demonstrated |'))
Reject { Get-ProgressDashboard $testRoot } 'missing test'
Put $register ($outcomes.Replace('| Review |', '| Checked edits |'))
Reject { Get-ProgressDashboard $testRoot } 'duplicate outcome'
Put $register ($outcomes.Replace('| Replay |', '|  |'))
Reject { Get-ProgressDashboard $testRoot } 'empty delivery field'
Put $register ($outcomes.Replace('| Review |', "`n| Review |"))
Reject { Get-ProgressDashboard $testRoot } 'interrupted delivery table'
Put $register ($outcomes.Replace('edit.rs', 'missing.rs'))
Reject { Get-ProgressDashboard $testRoot } 'missing progress link'
Put $register $outcomes
Put 'crates/anvl-demo/tests/edit.rs' 'new test'
Reject { Assert-ProgressDashboard $testRoot } 'stale progress dashboard'
Put 'crates/anvl-demo/tests/edit.rs' 'original test'
Assert-ProgressDashboard $testRoot
Put 'PROGRESS.md' ($first + 'tampered')
Reject { Assert-ProgressDashboard $testRoot } 'stale progress dashboard'
Write-ProgressDashboard $testRoot

Put 'tasks/LOG-001.json' '{"id":"LOG-001","status":"in_progress","objective":"Reopened contract","depends_on":[]}'
$changed = Get-ProgressDashboard $testRoot
Has $changed 'LOG-001 (in_progress)'
Has $changed '0 of 3 first-backlog entries have completed cards'
Reject { Assert-ProgressDashboard $testRoot } 'stale progress dashboard'
Write-ProgressDashboard $testRoot
Assert-ProgressDashboard $testRoot

Put 'tasks/M3-001.json' '{"id":"M3-001","status":"planned","objective":"Native admission","depends_on":[]}'
$changed = Get-ProgressDashboard $testRoot
Has $changed '| [M3-001](tasks/M3-001.json) | planned |'
Has $changed '| M3-001 Native admission | [planned](tasks/M3-001.json) |'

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

Write-Output 'Progress tests passed for guide coverage, backlog status, shared suite selection, feature evidence, dependency and quality updates, deterministic generation, drift, malformed inputs and link containment. Linux additionally checks symlink write refusal.'
