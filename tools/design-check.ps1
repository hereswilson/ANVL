param([switch]$RecordReview, [switch]$Library,
    [string]$PythonCommand = $(if ($IsWindows) { 'python' } else { 'python3' }))
$ErrorActionPreference = 'Stop'

function Get-DesignFile([string]$Root, [string]$Name) {
    # This handbook deliberately uses simple, repository-relative file links.
    # It is not a general Markdown parser, URL fetcher or authority validator.
    if ($Name -cnotmatch '^[A-Za-z0-9_-]+(?:[./][A-Za-z0-9_.-]+)*$' -or
        @($Name.Split('/') | Where-Object { $_ -in @('.', '..') }).Count -gt 0) {
        throw "invalid design reference: $Name"
    }
    $path = [IO.Path]::GetFullPath($Root)
    foreach ($part in $Name.Split('/')) {
        $path = Join-Path $path $part
        if (-not (Test-Path -LiteralPath $path)) { throw "missing design input: $Name" }
        if (((Get-Item -Force -LiteralPath $path).Attributes -band [IO.FileAttributes]::ReparsePoint) -ne 0) {
            throw "invalid design reference: symlink/reparse point in $Name"
        }
    }
    if (-not (Test-Path -LiteralPath $path -PathType Leaf)) { throw "missing design input file: $Name" }
    return $path
}

function Get-DesignHash([string]$Path) {
    return (Get-FileHash -LiteralPath $Path -Algorithm SHA256).Hash.ToLowerInvariant()
}

function Get-DocumentationInputs([string]$Root) {
    # Repository Markdown, including hidden guidance, but not dependencies/build output.
    # This detects drift; it deliberately does not claim to interpret Markdown/prose.
    $pending = [Collections.Generic.Stack[string]]::new()
    $pending.Push([IO.Path]::GetFullPath($Root))
    $found = [Collections.Generic.Dictionary[string,string]]::new([StringComparer]::Ordinal)
    while ($pending.Count -gt 0) {
        foreach ($item in Get-ChildItem -Force -LiteralPath $pending.Pop()) {
            if ($item.PSIsContainer -and $item.Name -in @('.git', 'target', 'vendor', '__pycache__', '.lake')) { continue }
            if (($item.Attributes -band [IO.FileAttributes]::ReparsePoint) -ne 0) {
                throw "invalid documentation input: symlink/reparse point $($item.FullName)"
            }
            if ($item.PSIsContainer) { $pending.Push($item.FullName) }
            elseif ($item.Extension -ieq '.md') {
                if ($item.Name.Contains('\')) { throw "invalid documentation input: nonportable backslash filename $($item.Name)" }
                $name = [IO.Path]::GetRelativePath($Root, $item.FullName).Replace([IO.Path]::DirectorySeparatorChar, [char]'/')
                $found[$name] = Get-DesignHash $item.FullName
            }
        }
    }
    $inputs = [Collections.Specialized.OrderedDictionary]::new([StringComparer]::Ordinal)
    [string[]]$names = @($found.Keys)
    [Array]::Sort($names, [StringComparer]::Ordinal)
    foreach ($name in $names) { $inputs[$name] = $found[$name] }
    return $inputs
}

function Get-DesignSnapshot([string]$Root) {
    $handbookPath = Get-DesignFile $Root 'DESIGN.md'
    $handbook = [IO.File]::ReadAllText($handbookPath)
    foreach ($section in @('# ANVL design handbook', 'Non-authoritative navigation', '## Current baseline',
        '## Design dimensions', '## Evidence gaps and next reviews', '## Decision index', '## Keeping this current')) {
        if (-not $handbook.Contains($section, [StringComparison]::Ordinal)) { throw "missing handbook section: $section" }
    }
    if ($handbook -match '!\[' -or $handbook -match '\]\s*\[' -or $handbook -match '(?m)^\s*\[[^\]]+\]:') {
        throw 'unsupported design link: use inline repository-relative file links'
    }
    [string[]]$links = @([regex]::Matches($handbook, '\[[^\]\r\n]+\]\(([^)\r\n]*)\)') |
        ForEach-Object { $_.Groups[1].Value } | Sort-Object -Unique)
    [Array]::Sort($links, [StringComparer]::Ordinal)
    foreach ($required in @('spec/spec-graph.json', 'experiments/design-coverage-001/ledger.json', 'spec/conversation-traceability.json')) {
        if ($required -cnotin $links) { throw "missing handbook section reference: $required" }
    }
    $graph = Get-Content -Raw -LiteralPath (Get-DesignFile $Root 'spec/spec-graph.json') | ConvertFrom-Json
    [string[]]$decisions = @($graph.normative_assets | Where-Object { $_.kind -ceq 'decision' } | ForEach-Object { $_.path })
    [Array]::Sort($decisions, [StringComparer]::Ordinal)
    foreach ($path in $decisions) {
        if ($path -cnotin $links) { throw "missing decision link: $path" }
    }
    $inputs = [ordered]@{}
    foreach ($link in $links) {
        if ($link -cin @('DESIGN.md', 'design-review.json')) { throw "invalid design reference: circular review input $link" }
        $inputs[$link] = Get-DesignHash (Get-DesignFile $Root $link)
    }
    $tasks = [ordered]@{}
    [string[]]$names = @(Get-ChildItem -File -LiteralPath (Join-Path $Root 'tasks') -Filter '*.json' | ForEach-Object { $_.Name })
    [Array]::Sort($names, [StringComparer]::Ordinal)
    foreach ($name in $names) {
        $task = Get-Content -Raw -LiteralPath (Get-DesignFile $Root "tasks/$name") | ConvertFrom-Json
        if ($task.id -cne [IO.Path]::GetFileNameWithoutExtension($name) -or
            $task.status -cnotin @('planned', 'in_progress', 'blocked', 'complete')) { throw "invalid task: $name" }
        $tasks[$task.id] = $task.status
    }
    return [ordered]@{
        schema = 'anvl-design-review/2'
        scope = 'Documentation freshness only; no semantic, owner, independent-review or optimality approval.'
        handbook_sha256 = Get-DesignHash $handbookPath
        inputs = $inputs
        documentation_inputs = Get-DocumentationInputs $Root
        decisions = $decisions
        task_statuses = $tasks
    }
}

function Assert-DesignReview([string]$Root) {
    $current = Get-DesignSnapshot $Root
    $recorded = Get-Content -Raw -LiteralPath (Get-DesignFile $Root 'design-review.json') | ConvertFrom-Json -AsHashtable
    # Exact shape/types/order are intentional: only the deterministic recorder writes this local snapshot.
    if (($current | ConvertTo-Json -Depth 100 -Compress) -cne ($recorded | ConvertTo-Json -Depth 100 -Compress)) {
        throw 'stale design review: review changed documentation, DESIGN.md inputs and task status, then run tools/design-check.ps1 -RecordReview'
    }
    return $current
}

if ($Library) { return }
$designRoot = Split-Path -Parent $PSScriptRoot
# Join the existing feature owners and research records before binding their views.
$matrixMode = if ($RecordReview) { '--write' } else { '--check' }
& $PythonCommand -B (Join-Path $PSScriptRoot 'language_matrix.py') $matrixMode
if ($LASTEXITCODE -ne 0) { throw 'language matrix validation/generation failed' }
if ($RecordReview) {
    & (Join-Path $PSScriptRoot 'progress.ps1') -Root $designRoot -Write
    & (Join-Path $PSScriptRoot 'traceability.ps1') -Root $designRoot -Write
    $snapshot = Get-DesignSnapshot $designRoot
    $json = ($snapshot | ConvertTo-Json -Depth 100).Replace("`r`n", "`n") + "`n"
    [IO.File]::WriteAllText((Join-Path $designRoot 'design-review.json'), $json, [Text.UTF8Encoding]::new($false))
    Write-Output 'Recorded documentation input snapshot; this does not verify prose or grant approval.'
}
else {
    & (Join-Path $PSScriptRoot 'progress.ps1') -Root $designRoot -Verify
    & (Join-Path $PSScriptRoot 'traceability.ps1') -Root $designRoot -Verify
}
$snapshot = Assert-DesignReview $designRoot
Write-Output "Design handbook verified: $($snapshot.inputs.Count) local references, $($snapshot.documentation_inputs.Count) Markdown files, $($snapshot.decisions.Count) decisions, $($snapshot.task_statuses.Count) task states. Prose correctness remains a review obligation."
