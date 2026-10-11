$ErrorActionPreference = 'Stop'
. (Join-Path $PSScriptRoot 'design-check.ps1') -Library

$testRoot = Join-Path (Split-Path -Parent $PSScriptRoot) ('target/process-014/tests/' + [guid]::NewGuid().ToString('N'))
$null = New-Item -ItemType Directory -Path $testRoot

function Write-Fixture([string]$Root, [string]$Name, [string]$Content) {
    $path = Join-Path $Root $Name
    $null = New-Item -ItemType Directory -Force -Path (Split-Path -Parent $path)
    [IO.File]::WriteAllText($path, $Content, [Text.UTF8Encoding]::new($false))
}

function New-Fixture([string]$Root) {
    Write-Fixture $Root 'DESIGN.md' @'
# ANVL design handbook
Non-authoritative navigation; existing authority and evidence remain governing.
## Current baseline
[Authority](spec/spec-graph.json)
## Design dimensions
[Ledger](experiments/design-coverage-001/ledger.json)
[Priorities](spec/conversation-traceability.json)
[Facts](facts.json)
## Evidence gaps and next reviews
Tests do not prove optimality.
## Decision index
[Decision 0001](spec/decisions/0001-demo.md)
## Keeping this current
Review before recording new input hashes.
'@
    Write-Fixture $Root 'spec/spec-graph.json' '{"normative_assets":[{"kind":"decision","path":"spec/decisions/0001-demo.md"}]}'
    Write-Fixture $Root 'spec/decisions/0001-demo.md' '- Status: accepted'
    Write-Fixture $Root 'experiments/design-coverage-001/ledger.json' '{}'
    Write-Fixture $Root 'spec/conversation-traceability.json' '{}'
    Write-Fixture $Root 'facts.json' '{"measured":true}'
    Write-Fixture $Root 'notes/history.md' '# Historical experiment, not current qualification'
    Write-Fixture $Root 'tasks/M0-000.json' '{"id":"M0-000","status":"complete"}'
    Write-Fixture $Root 'design-review.json' ((Get-DesignSnapshot $Root) | ConvertTo-Json -Depth 100)
}

$cases = @(
    @{ name = 'unlinked document changed'; pattern = 'stale design review'; mutate = { param($r) Write-Fixture $r 'notes/history.md' '# Changed historical context' } },
    @{ name = 'document added'; pattern = 'stale design review'; mutate = { param($r) Write-Fixture $r '.github/new.md' '# New guidance' } },
    @{ name = 'document removed'; pattern = 'stale design review'; mutate = { param($r) Move-Item -LiteralPath (Join-Path $r 'notes/history.md') -Destination (Join-Path $r 'notes/history.txt') } },
    @{ name = 'empty link'; pattern = 'invalid design reference'; mutate = { param($r) [IO.File]::AppendAllText((Join-Path $r 'DESIGN.md'), "`n[Empty]()") } },
    @{ name = 'image link'; pattern = 'unsupported design link'; mutate = { param($r) [IO.File]::AppendAllText((Join-Path $r 'DESIGN.md'), "`n![Image](facts.json)") } },
    @{ name = 'handbook bytes'; pattern = 'stale design review'; mutate = { param($r) [IO.File]::AppendAllText((Join-Path $r 'DESIGN.md'), "`nChanged prose.") } },
    @{ name = 'linked evidence'; pattern = 'stale design review'; mutate = { param($r) Write-Fixture $r 'facts.json' '{"measured":false}' } },
    @{ name = 'new task'; pattern = 'stale design review'; mutate = { param($r) Write-Fixture $r 'tasks/M0-001.json' '{"id":"M0-001","status":"in_progress"}' } },
    @{ name = 'task status'; pattern = 'stale design review'; mutate = { param($r) Write-Fixture $r 'tasks/M0-000.json' '{"id":"M0-000","status":"in_progress"}' } },
    @{ name = 'invalid task state'; pattern = 'invalid task'; mutate = { param($r) Write-Fixture $r 'tasks/M0-000.json' '{"id":"M0-000","status":"approved"}' } },
    @{ name = 'task identity'; pattern = 'invalid task'; mutate = { param($r) Write-Fixture $r 'tasks/M0-000.json' '{"id":"M0-999","status":"complete"}' } },
    @{ name = 'unlisted decision'; pattern = 'missing decision link'; mutate = { param($r) Write-Fixture $r 'spec/spec-graph.json' '{"normative_assets":[{"kind":"decision","path":"spec/decisions/0002-demo.md"}]}' } },
    @{ name = 'broken reference'; pattern = 'missing design input'; mutate = { param($r) [IO.File]::AppendAllText((Join-Path $r 'DESIGN.md'), "`n[Missing](missing.json)") } },
    @{ name = 'escaped reference'; pattern = 'invalid design reference'; mutate = { param($r) [IO.File]::AppendAllText((Join-Path $r 'DESIGN.md'), "`n[Escape](../outside.json)") } },
    @{ name = 'absolute reference'; pattern = 'invalid design reference'; mutate = { param($r) [IO.File]::AppendAllText((Join-Path $r 'DESIGN.md'), "`n[Absolute](C:/outside.json)") } },
    @{ name = 'unsupported reference style'; pattern = 'unsupported design link'; mutate = { param($r) [IO.File]::AppendAllText((Join-Path $r 'DESIGN.md'), "`n[Hidden][ref]`n[ref]: facts.json") } },
    @{ name = 'missing section'; pattern = 'missing handbook section'; mutate = { param($r) Write-Fixture $r 'DESIGN.md' '# ANVL design handbook' } },
    @{ name = 'missing review'; pattern = 'missing design input'; mutate = { param($r) Move-Item -LiteralPath (Join-Path $r 'design-review.json') -Destination (Join-Path $r 'old-review.json') } },
    @{ name = 'extra review field'; pattern = 'stale design review'; mutate = { param($r) $v = Get-Content -Raw (Join-Path $r 'design-review.json') | ConvertFrom-Json -AsHashtable; $v.extra = 'ignored?'; Write-Fixture $r 'design-review.json' ($v | ConvertTo-Json -Depth 100) } },
    @{ name = 'missing review input'; pattern = 'stale design review'; mutate = { param($r) $v = Get-Content -Raw (Join-Path $r 'design-review.json') | ConvertFrom-Json -AsHashtable; $v.inputs.Remove('facts.json'); Write-Fixture $r 'design-review.json' ($v | ConvertTo-Json -Depth 100) } },
    @{ name = 'invalid hash type'; pattern = 'stale design review'; mutate = { param($r) $v = Get-Content -Raw (Join-Path $r 'design-review.json') | ConvertFrom-Json -AsHashtable; $v.handbook_sha256 = $true; Write-Fixture $r 'design-review.json' ($v | ConvertTo-Json -Depth 100) } }
)
$valid = Join-Path $testRoot 'valid'
New-Fixture $valid
$null = Assert-DesignReview $valid
$docInputs = Get-DocumentationInputs $valid
if (($docInputs.Keys -join ',') -cne 'DESIGN.md,notes/history.md,spec/decisions/0001-demo.md') {
    throw 'Unexpected Markdown inventory or ordering.'
}
if ($docInputs['notes/history.md'] -cne (Get-FileHash (Join-Path $valid 'notes/history.md')).Hash.ToLowerInvariant()) {
    throw 'Markdown bytes were not bound.'
}
foreach ($excluded in @('target', 'vendor', '.git', '__pycache__', '.lake')) {
    Write-Fixture $valid "$excluded/ignored.md" '# Generated or external input'
}
$null = Assert-DesignReview $valid
$first = Get-DesignSnapshot $valid | ConvertTo-Json -Depth 100 -Compress
$second = Get-DesignSnapshot $valid | ConvertTo-Json -Depth 100 -Compress
if ($first -cne $second) { throw 'Snapshot is not deterministic.' }
foreach ($case in $cases) {
    $root = Join-Path $testRoot ($case.name.Replace(' ', '-'))
    New-Fixture $root
    & $case.mutate $root
    $rejected = $false
    try { $null = Assert-DesignReview $root }
    catch {
        if ($_.Exception.Message -notmatch $case.pattern) { throw }
        $rejected = $true
    }
    if (-not $rejected) { throw "Accepted corrupt design state: $($case.name)" }
}
if (-not $IsWindows) {
    # Use native temporary storage: the repository may be on a case-insensitive WSL mount.
    $caseRoot = Join-Path ([IO.Path]::GetTempPath()) ('anvl-doc-case-' + [guid]::NewGuid().ToString('N'))
    New-Fixture $caseRoot
    Write-Fixture $caseRoot 'notes/A.md' '# Upper-case name'
    Write-Fixture $caseRoot 'notes/a.md' '# Lower-case name'
    $caseInputs = Get-DocumentationInputs $caseRoot
    if ($caseInputs.Count -ne 5 -or $caseInputs['notes/A.md'] -ceq $caseInputs['notes/a.md']) {
        throw 'Distinct case-sensitive Markdown files were collapsed.'
    }
    foreach ($name in @('notes/A.md', 'notes/a.md')) {
        Write-Fixture $caseRoot 'design-review.json' ((Get-DesignSnapshot $caseRoot) | ConvertTo-Json -Depth 100)
        [IO.File]::AppendAllText((Join-Path $caseRoot $name), "`nChanged.")
        $caught = $false
        try { $null = Assert-DesignReview $caseRoot }
        catch { if ($_.Exception.Message -notmatch 'stale design review') { throw }; $caught = $true }
        if (-not $caught) { throw "Undetected case-sensitive Markdown change: $name" }
    }
    Write-Output 'Case-sensitive filesystem: two distinct Markdown names and both drift controls passed.'
    [IO.File]::WriteAllText(($caseRoot + '/notes\a.md'), '# Literal backslash filename')
    $caught = $false
    try { $null = Get-DocumentationInputs $caseRoot }
    catch { if ($_.Exception.Message -notmatch 'nonportable backslash filename') { throw }; $caught = $true }
    if (-not $caught) { throw 'Nonportable filename collision was not rejected.' }
    Write-Output 'Literal backslash filename rejected before binding.'
}
Write-Output "Design handbook tests passed: valid review, exact Markdown inventory/hash/order, five excluded output/dependency directories, deterministic snapshot, $($cases.Count) rejected stale/invalid states."
