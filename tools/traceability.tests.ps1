$ErrorActionPreference = 'Stop'
. (Join-Path $PSScriptRoot 'traceability.ps1') -Library
$testRoot = Join-Path ([IO.Path]::GetTempPath()) ('anvl-trace-' + [guid]::NewGuid().ToString('N'))
function Put([string]$Name, [string]$Text) {
    $path = Join-Path $testRoot $Name
    $null = New-Item -ItemType Directory -Force -Path (Split-Path -Parent $path)
    [IO.File]::WriteAllText($path, $Text, [Text.UTF8Encoding]::new($false))
}
function Check([bool]$Condition, [string]$Message) { if (-not $Condition) { throw $Message } }
function Reject([scriptblock]$Action, [string]$Expected) {
    try { & $Action } catch { Check ($_.Exception.Message.Contains($Expected)) "Wrong rejection: $_"; return }
    throw "Expected rejection: $Expected"
}
Put 'DESIGN.md' '[Research](research/language-feature-inventory-2026.md) [Audit](research/feature-design-evidence-audit-2026.md) [Prospects](research/feature-comparison-and-prospects-2026.md)'
Put 'research/language-feature-inventory-2026.md' "| F01 | Source functions | B bounded | Literal result |`n"
Put 'research/feature-comparison-and-prospects-2026.md' '| P01: semantic assistance | Future, not implemented |'
$audit = @'
| B1 Core | A versus B | Before promotion |
| F01 | Bounded execution | B1 | Source comparison |
| P01 | B1: future | Not implemented |
## Executable trace routes
| Batch | Delivery owner and boundary | Authority | Implementation witness | Test witness | Evidence and limits |
| --- | --- | --- | --- | --- | --- |
| B1 | [LOG-001](../tasks/LOG-001.json); bounded only | [Decision](../spec/decisions/0001.md) | [Compiler](../crates/demo/src/lib.rs) | [Test](../crates/demo/tests/behavior.rs) | [Result](../experiments/demo/results.json); not full support |
## Evidence freshness watchpoints
| Record | Hash map | Owner | Required before |
| --- | --- | --- | --- |
| [Result](../experiments/demo/results.json) | inputs | [LOG-001](../tasks/LOG-001.json) | Reusing this bounded result |
'@
Put 'research/feature-design-evidence-audit-2026.md' $audit
Put 'spec/decisions/0001.md' '# Frozen contract'
Put 'tasks/LOG-001.json' '{"id":"LOG-001","status":"in_progress","required_outputs":["crates/demo"],"allowed_paths":["tools/**"]}'
Put 'evidence/agent/LOG-001.json' '{"task_id":"LOG-001","changes":{"files":["crates/demo/src/lib.rs"]}}'
Put 'crates/demo/src/lib.rs' 'abc'
Put 'crates/demo/tests/behavior.rs' 'literal independent answer'
# Independently known SHA-256("abc"), not the implementation's digest routine.
Put 'experiments/demo/results.json' '{"inputs":{"crates/demo/src/lib.rs":"ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"}}'
# Count real path validation, not a replacement for its containment/reparse checks.
$validatePath = ${function:Get-ProgressPath}
$script:traceValidationCalls = 0
function Get-ProgressPath([string]$Root, [string]$Name) {
    $script:traceValidationCalls++
    & $validatePath $Root $Name
}
try {
    $linksText = '[First](DESIGN.md#one) [Research](research/language-feature-inventory-2026.md) [Again](DESIGN.md#two) [Fragment](#local) [Web](https://example.invalid/) [Mail](mailto:nobody@example.invalid) [Alias](./DESIGN.md) [Research again](research/language-feature-inventory-2026.md#three)'
    $links = @(Get-TraceLinks $testRoot 'DESIGN.md' $linksText)
    $calls = $script:traceValidationCalls
    Check (($links -join '|') -ceq 'DESIGN.md|research/language-feature-inventory-2026.md|DESIGN.md|DESIGN.md|research/language-feature-inventory-2026.md') 'Literal link graph lost duplicate edges, order or anchor stripping.'
    $safe = '[Safe](DESIGN.md#one) [Duplicate](DESIGN.md#two) '
    Reject { $null = Get-TraceLinks $testRoot 'DESIGN.md' ($safe + '[Escape](../outside.md)') } 'escaped progress link/path'
    $absolute = (Join-Path $testRoot 'DESIGN.md').Replace('\', '/')
    Reject { $null = Get-TraceLinks $testRoot 'DESIGN.md' ($safe + "[Absolute]($absolute)") } 'escaped progress link/path'
    Reject { $null = Get-TraceLinks $testRoot 'DESIGN.md' ($safe + '[Missing](missing.md#one) [Duplicate missing](missing.md#two)') } 'missing trace link'
    Reject { $null = Get-TraceLinks $testRoot 'DESIGN.md' ($safe + '[Empty]()') } 'missing trace link'
    Reject { $null = Get-TraceLinks $testRoot 'DESIGN.md' ($safe + '[Directory](research)') } 'missing trace link'
    Reject { $null = Get-TraceLinks $testRoot 'DESIGN.md' ($safe + "[Invalid](bad$([char]0).md)") } 'Null character in path'
    $linkType = if ($IsWindows) { 'Junction' } else { 'SymbolicLink' }
    $null = New-Item -ItemType $linkType -Path (Join-Path $testRoot 'linked-spec') -Target (Join-Path $testRoot 'spec')
    Reject { $null = Get-TraceLinks $testRoot 'DESIGN.md' '[Safe](spec/decisions/0001.md) [Reparse](linked-spec/decisions/0001.md)' } 'reparse progress path'
    Put 'ephemeral.json' '{}'
    $null = Get-TraceLinks $testRoot 'DESIGN.md' '[Present](ephemeral.json)'
    Rename-Item -LiteralPath (Join-Path $testRoot 'ephemeral.json') -NewName 'moved.json'
    Reject { $null = Get-TraceLinks $testRoot 'DESIGN.md' '[Gone](ephemeral.json)' } 'missing trace link'
    Reject { $null = Get-TraceLinks $testRoot 'research/page.md' '[Different source](DESIGN.md)' } 'missing trace link'
    Reject { $null = Get-TraceLinks (Join-Path $testRoot 'research') 'DESIGN.md' '[Different root](DESIGN.md)' } 'missing trace link'
    Put 'case-target.json' '{}'
    Put 'CASE-target.json' '{}'
    $script:traceValidationCalls = 0
    $caseLinks = @(Get-TraceLinks $testRoot 'DESIGN.md' '[Lower](case-target.json) [Upper](CASE-target.json)')
    Check (($caseLinks -join '|') -ceq 'case-target.json|CASE-target.json' -and $script:traceValidationCalls -eq 2) 'Case-distinct spellings must retain their own validation and graph edges.'
    $script:traceValidationCalls = 0
    $null = Get-TraceLinks $testRoot 'DESIGN.md' $linksText
    Check ($script:traceValidationCalls -eq $calls) 'Each document call must validate its own targets again.'
    Check ($calls -eq 3) "Expected three independently validated file spellings; got $calls."
} finally {
    Set-Item Function:Get-ProgressPath $validatePath
}
$report = Get-TraceabilityReport $testRoot
Check ($report.research.Count -eq 3) 'Research inventory must contain three reachable files.'
Check ($report.routes.Count -eq 1 -and $report.routes[0].batch -ceq 'B1') 'Missing batch route.'
Check ($report.capabilities -ccontains 'F01' -and $report.prospects -ccontains 'P01') 'Missing capability/prospect.'
Check ($report.code.Count -eq 2) 'Missing code inventory.'
Check ($report.code[0].exact_evidence -ccontains 'LOG-001') 'Exact change evidence lost.'
Check ($report.code[1].declared_outputs -ccontains 'LOG-001') 'Declared output scope lost.'
Put 'evidence/agent/LOG-001.json' '{"task_id":"LOG-001","changes":{"files":["crates/demo/**"]}}'
$broad = Get-TraceabilityReport $testRoot
Check ($broad.code[0].exact_evidence.Count -eq 0 -and $broad.code[0].declared_changes -ccontains 'LOG-001') 'Broad change declarations must not masquerade as exact file evidence.'
Put 'evidence/agent/LOG-001.json' '{"task_id":"LOG-001","changes":{"files":["crates/demo/src/lib.rs"]}}'
Check ($report.evidence[0].stale.Count -eq 0) 'Known literal hash should match.'
Put 'experiments/process-018/traceability.json' '{}'
$traceScript = Join-Path $PSScriptRoot 'traceability.ps1'
& pwsh -NoProfile -File $traceScript -Root $testRoot -Write
Check ($LASTEXITCODE -eq 0) 'CLI write failed.'
$saved = [IO.File]::ReadAllText((Join-Path $testRoot 'experiments/process-018/traceability.json'))
Check (($saved | ConvertFrom-Json).research.Count -eq 3) 'CLI must write the fixture report, not silently return.'
& pwsh -NoProfile -File $traceScript -Root $testRoot -Verify
Check ($LASTEXITCODE -eq 0) 'CLI verify failed.'
Check ([IO.File]::ReadAllText((Join-Path $testRoot 'experiments/process-018/traceability.json')) -ceq $saved) 'Verify changed the report.'
Put 'research/feature-design-evidence-audit-2026.md' ($audit.Replace('| inputs |', '| $ |'))
Put 'experiments/demo/results.json' '{"crates/demo/src/lib.rs":"ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"}'
Check ((Get-TraceabilityReport $testRoot).evidence[0].stale.Count -eq 0) 'Root input map was not checked.'
Put 'experiments/demo/results.json' '{"crates/demo/src/lib.rs":"ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad","binary":"ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad","runner":"ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"}'
$metadata = (Get-TraceabilityReport $testRoot).evidence[0]
Check ($metadata.stale.Count -eq 0 -and $metadata.unverified.Count -eq 2) 'Producer artifact identities must not become missing source files.'
Put 'research/feature-design-evidence-audit-2026.md' $audit
Put 'experiments/demo/results.json' '{"inputs":{"crates/demo/src/lib.rs":"ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"}}'
Check (($report | ConvertTo-Json -Depth 30) -ceq ((Get-TraceabilityReport $testRoot) | ConvertTo-Json -Depth 30)) 'Nondeterministic report.'
Put 'experiments/demo/results.json' '{"inputs":{"crates/demo/src/lib.rs":"ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad","binary:/old-host/tool":"ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"}}'
Check ((Get-TraceabilityReport $testRoot).evidence[0].unverified -ccontains 'binary:/old-host/tool') 'Host artifact inputs must stay explicitly unverified.'
Put 'experiments/demo/results.json' '{"inputs":{"crates/demo/src/lib.rs":"ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"}}'
Put 'crates/demo/src/lib.rs' 'abcd'
$changed = Get-TraceabilityReport $testRoot
Check ($changed.evidence[0].stale.Count -eq 1 -and $changed.evidence[0].stale[0].path -ceq 'crates/demo/src/lib.rs') 'Changed code must be flagged stale.'
Put 'crates/demo/src/lib.rs' 'another edit'
$again = (Get-TraceabilityReport $testRoot).evidence[0]
Check (($again | ConvertTo-Json -Depth 8) -ceq ($changed.evidence[0] | ConvertTo-Json -Depth 8)) 'Further edits to stale inputs should not churn the report.'
Put 'crates/demo/src/lib.rs' 'abc'
Check ((Get-TraceabilityReport $testRoot).evidence[0].stale.Count -eq 0) 'Restoring the actual bytes must clear the mismatch.'
Put 'crates/demo/src/lib.rs' 'abcd'
$strictOutput = & pwsh -NoProfile -File $traceScript -Root $testRoot -RequireFresh 2>&1
Check ($LASTEXITCODE -ne 0 -and ($strictOutput -join "`n").Contains('trace evidence requires requalification')) 'Strict mode must reject stale inputs.'
$staleOutput = & pwsh -NoProfile -File $traceScript -Root $testRoot -Verify 2>&1
Check ($LASTEXITCODE -ne 0 -and ($staleOutput -join "`n").Contains('stale traceability report')) 'Verify must reject changed input accounting.'
Check ([IO.File]::ReadAllText((Join-Path $testRoot 'experiments/process-018/traceability.json')) -ceq $saved) 'Failing read-only check changed the saved report.'
Put 'experiments/demo/results.json' '{"inputs":{"crates/demo/src/lib.rs":"bogus"}}'
Reject { Get-TraceabilityReport $testRoot } 'invalid evidence hash'
Put 'experiments/demo/results.json' '{"inputs":{"crates/demo/src/lib.rs":"ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"}}'
Put 'research/feature-design-evidence-audit-2026.md' ($audit.Replace('| F01 |','| F99 |'))
Reject { Get-TraceabilityReport $testRoot } 'capability inventory mismatch'
Put 'research/feature-design-evidence-audit-2026.md' ($audit.Replace('| B1 | [LOG-001]', '| B9 | [LOG-001]'))
Reject { Get-TraceabilityReport $testRoot } 'batch route mismatch'
Put 'research/feature-design-evidence-audit-2026.md' ($audit.Replace('../tasks/LOG-001.json','../tasks/LOG-999.json'))
Reject { Get-TraceabilityReport $testRoot } 'missing trace link'
Put 'research/feature-design-evidence-audit-2026.md' $audit
Put 'research/feature-design-evidence-audit-2026.md' ($audit + "`n| F01 | Duplicate | B1 | Bad |")
Reject { Get-TraceabilityReport $testRoot } 'duplicate audited capabilities'
Put 'research/feature-design-evidence-audit-2026.md' ($audit.Replace('[Test](../crates/demo/tests/behavior.rs)', 'no test witness'))
Reject { Get-TraceabilityReport $testRoot } 'incomplete trace route'
Put 'research/feature-design-evidence-audit-2026.md' ($audit.Replace('| F01 | Bounded execution | B1 |', '| F01 | Bounded execution | B99 |'))
Reject { Get-TraceabilityReport $testRoot } 'unknown or missing capability route'
Put 'research/feature-design-evidence-audit-2026.md' $audit
Put 'research/orphan.md' 'Unlinked research'
Reject { Get-TraceabilityReport $testRoot } 'unreachable research'
Put 'research/orphan.md' '[Back](language-feature-inventory-2026.md)'
Put 'DESIGN.md' (([IO.File]::ReadAllText((Join-Path $testRoot 'DESIGN.md'))) + ' [New research](research/orphan.md)')
Check ((Get-TraceabilityReport $testRoot).research.Count -eq 4) 'New linked research missing.'
Put 'tools/unowned.ps1' 'not owned by permission alone'
Reject { Get-TraceabilityReport $testRoot } 'unowned code'
Put 'tasks/LOG-002.json' '{"id":"LOG-002","required_outputs":["crates/demo/src/lib.rs","crates/demo/src/","crates/demo/tes"]}'
Put 'evidence/agent/LOG-001.json' '{"task_id":"LOG-001","changes":{"files":["crates/demo/src/lib.rs","tools/unowned.ps1","crates/demo/src/l?b.rs","crates/demo/src/lib.rs"]}}'
Put 'evidence/agent/LOG-002.json' '{"task_id":"LOG-002","changes":{"files":["crates/demo/src/","crates/demo/src/lib.rs","crates/demo/Tests/**"]}}'
$owned = (Get-TraceabilityReport $testRoot).code
Check ($owned.Count -eq 3) 'New owned code missing.'
Check (($owned[0].exact_evidence -join ',') -ceq 'LOG-001,LOG-002') 'Exact owners must appear once in task order.'
Check (($owned[0].declared_changes -join ',') -ceq 'LOG-001,LOG-002') 'Wildcard and directory owners must survive overlapping exact mentions.'
Check (($owned[0].declared_outputs -join ',') -ceq 'LOG-001,LOG-002') 'Overlapping outputs must retain task order without duplicates.'
Check (($owned[1].declared_outputs -join ',') -ceq 'LOG-001' -and $owned[1].declared_changes.Count -eq 0) 'Neither tes nor Tests/** should match tests/behavior.rs.'
Check (($owned[2].exact_evidence -join ',') -ceq 'LOG-001' -and $owned[2].declared_changes.Count -eq 0) 'tools/unowned.ps1 must have only its exact owner.'
Put 'examples/basics/bench/work/anvl-interp/fib-small/main.anvl' 'generated benchmark'
Check ((Get-TraceabilityReport $testRoot).code.Count -eq 3) 'Benchmark work files changed the source inventory.'
Put 'examples/basics/bench/workloads/main.anvl' 'source outside the generated work directory'
Reject { Get-TraceabilityReport $testRoot } 'unowned code: examples/basics/bench/workloads/main.anvl'
Put 'DESIGN.md' '[Escape](../escape.md)'
Reject { Get-TraceabilityReport $testRoot } 'escaped progress link/path'
Write-Output 'Traceability tests passed: literal hash/inventories, root maps, scoped versus exact ownership, duplicate/missing IDs and test/owner routes, unreachable research, changed code and unverified artifacts, strict/stale read-only CLI checks, new files, determinism and path containment.'
