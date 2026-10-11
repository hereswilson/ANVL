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
$report = Get-TraceabilityReport $testRoot
Check ($report.research.Count -eq 3) 'Research inventory must contain three reachable files.'
Check ($report.routes.Count -eq 1 -and $report.routes[0].batch -ceq 'B1') 'Missing batch route.'
Check ($report.capabilities -ccontains 'F01' -and $report.prospects -ccontains 'P01') 'Missing capability/prospect.'
Check ($report.code.Count -eq 2) 'Missing code inventory.'
Check ($report.code[0].exact_evidence -ccontains 'LOG-001') 'Exact change evidence lost.'
Check ($report.code[1].declared_outputs -ccontains 'LOG-001') 'Declared output scope lost.'
Check ($report.evidence[0].stale.Count -eq 0) 'Known literal hash should match.'
Check (($report | ConvertTo-Json -Depth 30) -ceq ((Get-TraceabilityReport $testRoot) | ConvertTo-Json -Depth 30)) 'Nondeterministic report.'
Put 'crates/demo/src/lib.rs' 'abcd'
$changed = Get-TraceabilityReport $testRoot
Check ($changed.evidence[0].stale.Count -eq 1 -and $changed.evidence[0].stale[0].path -ceq 'crates/demo/src/lib.rs') 'Changed code must be flagged stale.'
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
Put 'research/orphan.md' 'Unlinked research'
Reject { Get-TraceabilityReport $testRoot } 'unreachable research'
Put 'research/orphan.md' '[Back](language-feature-inventory-2026.md)'
Put 'DESIGN.md' (([IO.File]::ReadAllText((Join-Path $testRoot 'DESIGN.md'))) + ' [New research](research/orphan.md)')
Check ((Get-TraceabilityReport $testRoot).research.Count -eq 4) 'New linked research missing.'
Put 'tools/unowned.ps1' 'not owned by permission alone'
Reject { Get-TraceabilityReport $testRoot } 'unowned code'
Put 'evidence/agent/LOG-001.json' '{"task_id":"LOG-001","changes":{"files":["crates/demo/src/lib.rs","tools/unowned.ps1"]}}'
Check ((Get-TraceabilityReport $testRoot).code.Count -eq 3) 'New owned code missing.'
Put 'DESIGN.md' '[Escape](../escape.md)'
Reject { Get-TraceabilityReport $testRoot } 'escaped progress link/path'
Write-Output 'Traceability tests passed: independent hash anchor, changed code, ID/route/owner gaps, unreachable research, permission-only non-ownership, newly linked files, deterministic report and path containment.'
