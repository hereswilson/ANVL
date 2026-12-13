param([switch]$Write, [switch]$Verify, [switch]$Library, [switch]$TestOutcomes,
    [string]$Root = (Split-Path -Parent $PSScriptRoot))
$ErrorActionPreference = 'Stop'

function Get-ProgressPath([string]$Root, [string]$Name) {
    $base = [IO.Path]::GetFullPath($Root)
    $path = [IO.Path]::GetFullPath((Join-Path $base $Name))
    $relative = [IO.Path]::GetRelativePath($base, $path).Replace('\', '/')
    if ([IO.Path]::IsPathRooted($Name) -or $relative -eq '..' -or $relative.StartsWith('../')) {
        throw "escaped progress link/path: $Name"
    }
    $part = $base
    foreach ($component in @('') + @($relative.Split('/'))) {
        if ($component) { $part = [IO.Path]::Combine($part, $component) }
        # Check each component afresh in one lookup. Output paths may not exist yet.
        try { $attributes = [IO.File]::GetAttributes($part) }
        catch [IO.FileNotFoundException], [IO.DirectoryNotFoundException] { continue }
        if ($attributes -band [IO.FileAttributes]::ReparsePoint) {
            throw "reparse progress path: $Name"
        }
    }
    return $path
}

function Read-ProgressSource([string]$Root, [string]$Name) {
    return [IO.File]::ReadAllText((Get-ProgressPath $Root $Name)).Replace("`r`n", "`n")
}

function Get-ProgressSection([string]$Text, [string]$Heading) {
    $pattern = '(?m)^## ' + [regex]::Escape($Heading) + '\s*$'
    $matches = [regex]::Matches($Text, $pattern)
    if ($matches.Count -ne 1) { throw "missing section or duplicate heading: $Heading" }
    $rest = $Text.Substring($matches[0].Index + $matches[0].Length)
    $next = [regex]::Match($rest, '(?m)^## ')
    if ($next.Success) { $rest = $rest.Substring(0, $next.Index) }
    if (-not $rest.Trim()) { throw "missing section content: $Heading" }
    return $rest.Trim()
}

function Get-ProgressTable([string]$Text, [string]$Header) {
    $lines = $Text.Split("`n")
    $starts = @(0..($lines.Count - 1) | Where-Object { $lines[$_].Trim() -ceq $Header })
    if ($starts.Count -ne 1) { throw "missing or duplicate progress table: $Header" }
    $start = $starts[0]
    $columns = @([regex]::Split($Header.Trim('|'), '(?<!\\)\|')).Count
    $rows = [Collections.Generic.List[string]]::new()
    for ($i = $start; $i -lt $lines.Count -and $lines[$i].StartsWith('|'); $i++) {
        $line = $lines[$i].Trim()
        if (-not $line.EndsWith('|') -or
            @([regex]::Split($line.Trim('|'), '(?<!\\)\|')).Count -ne $columns) {
            throw "malformed progress table row: $line"
        }
        if ($i -eq $start + 1 -and $line -notmatch '^\|(?:\s*:?-{3,}:?\s*\|)+$') {
            throw "malformed progress table separator: $line"
        }
        $rows.Add($line)
    }
    if ($rows.Count -lt 3) { throw "missing progress table rows: $Header" }
    return $rows.ToArray()
}

function Convert-ProgressLinks([string]$Root, [string]$Source, [string]$Text) {
    # The owning sections use simple inline Markdown links, as does design-check.
    return [regex]::Replace($Text, '(?<prefix>\]\()(?<target>[^\s)]+)\)', {
        param($match)
        $target = $match.Groups['target'].Value
        if ($target -match '^(https?://|mailto:|#)') { return $match.Value }
        $parts = $target.Split('#', 2)
        $parent = Split-Path -Parent $Source
        $local = if ($parent) { Join-Path $parent $parts[0] } else { $parts[0] }
        $path = Get-ProgressPath $Root $local
        if (-not (Test-Path -LiteralPath $path -PathType Leaf)) { throw "missing progress link: $Source -> $target" }
        $rebased = [IO.Path]::GetRelativePath([IO.Path]::GetFullPath($Root), $path).Replace('\', '/')
        if ($parts.Count -eq 2) { $rebased += '#' + $parts[1] }
        return '](' + $rebased + ')'
    })
}

function Convert-ProgressCell([string]$Text) {
    return $Text.Replace('|', '\|').Replace("`r", '').Replace("`n", ' ')
}

function Get-ProgressRegister([string]$Root, [string]$Heading, $Tests) {
    $owner = 'research/feature-comparison-and-prospects-2026.md'
    $section = Get-ProgressSection (Read-ProgressSource $Root $owner) $Heading
    $text = Convert-ProgressLinks $Root $owner $section
    $table = @(Get-ProgressTable $text '| Outcome | Status | Evidence and limits | Next check or trigger |')
    if (@($text.Split("`n") | Where-Object { $_.TrimStart().StartsWith('|') }).Count -ne $table.Count) {
        throw 'interrupted delivery table: keep all outcomes together'
    }
    $counts = [ordered]@{ Demonstrated=0; Partial=0; Planned=0; Trial=0; Deferred=0; Declined=0 }
    $names = [Collections.Generic.HashSet[string]]::new([StringComparer]::OrdinalIgnoreCase)
    $ids = [Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)
    $checks = [Collections.Generic.List[string]]::new()
    foreach ($row in $table | Select-Object -Skip 2) {
        $name, $status, $evidence, $next = [regex]::Split($row.Trim('|'), '(?<!\\)\|') | ForEach-Object Trim
        if (-not $name -or -not $status -or -not $evidence -or -not $next) { throw "empty delivery field: $row" }
        if (-not $names.Add($name)) { throw "duplicate outcome: $name" }
        if ($Heading -eq 'Original roadmap') {
            $id = $name.Split(' ')[0]
            if (-not $ids.Add($id)) { throw "duplicate roadmap ID: $id" }
        }
        if ($status -cnotin $counts.Keys) { throw "invalid delivery status: $status" }
        $counts[$status]++
        # Select Cargo targets from local integration-test links only. Never execute Markdown.
        $links = [regex]::Matches($evidence, '\]\((crates/(anvl-[a-z0-9-]+)/tests/([a-zA-Z0-9_]+)\.rs)(?:#[^)]*)?\)')
        if ($status -in 'Demonstrated', 'Partial' -and -not $links.Count) {
            throw "missing test: link a Rust integration test for $name in the evidence column"
        }
        foreach ($link in $links) {
            $path = $link.Groups[1].Value
            if ($tests.Contains($path)) { continue }
            $tests[$path] = @('-p', $link.Groups[2].Value, '--test', $link.Groups[3].Value)
            $hash = (Get-FileHash -LiteralPath (Get-ProgressPath $Root $path) -Algorithm SHA256).Hash
            $checks.Add("<!-- test $path $hash -->")
        }
    }
    $summary = ($counts.Keys | ForEach-Object {
        $label = if ($_ -eq 'Trial' -and $counts[$_] -ne 1) { 'trials' } else { $_.ToLowerInvariant() }
        "$($counts[$_]) $label"
    }) -join ', '
    $anchor = $Heading.ToLowerInvariant().Replace(' ', '-')
    return @{ Text = "**$summary.** [Update the comparison register]($owner#$anchor).`n`n$text`n`n$($checks -join "`n")"
        Ids = $ids }
}

function Get-ProgressOutcomes([string]$Root) {
    $guide = Read-ProgressSource $Root 'anvl_unified_development_guide_v0_4.md'
    $milestones = @(Get-ProgressTable (Get-ProgressSection $guide '65. Milestones and exit gates') '| Milestone | Deliverable | Exit gate |')
    $work = Get-ProgressSection $guide '83. Translation and adoption workstreams'
    $block = [regex]::Match($work, '(?ms)^```text\n(.+?)\n```$')
    if (-not $block.Success) { throw 'missing guide workstreams in section 83' }
    $expected = @(
        foreach ($line in $milestones | Select-Object -Skip 2) { $line.Split('|')[1].Trim().Split(' ')[0] }
        foreach ($line in $block.Groups[1].Value.Split("`n")) { ($line.Trim() -split '\s+')[0] }
    )
    $tests = [ordered]@{}
    $roadmap = Get-ProgressRegister $Root 'Original roadmap' $tests
    $diff = Compare-Object $expected @($roadmap.Ids) -CaseSensitive
    if ($diff) { throw "roadmap coverage: reconcile guide sections 65 and 83 with the register for $($diff.InputObject -join ', ')" }
    $ai = Get-ProgressRegister $Root 'AI-native delivery' $tests
    return @{
        Guide = $guide
        Roadmap = $roadmap.Text
        Gates = ($milestones -join "`n") + "`n`n" + $block.Value
        Agent = $ai.Text
        TestArgs = @($tests.Values | ForEach-Object { $_ })
        TestCount = $tests.Count
    }
}

function Get-ProgressBacklog([string]$Guide, $Tasks) {
    $table = Get-ProgressTable (Get-ProgressSection $Guide '66. First implementation backlog') '| ID | Task |'
    $seen = [Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)
    $complete = 0
    $open = @()
    $rows = foreach ($row in $table | Select-Object -Skip 2) {
        $id, $task = [regex]::Split($row.Trim('|'), '(?<!\\)\|') | ForEach-Object Trim
        if ($id -cnotmatch '^[A-Z0-9]+(?:-[A-Z0-9]+)*$' -or -not $task) { throw "invalid backlog entry: $row" }
        if (-not $seen.Add($id)) { throw "duplicate backlog ID: $id" }
        $status = if ($Tasks.Contains($id)) { $Tasks[$id].status } else { 'no task card' }
        if ($status -eq 'complete') { $complete++ } else { $open += "$id ($status)" }
        $label = if ($Tasks.Contains($id)) { "[$id](tasks/$id.json)" } else { $id }
        "| $label | $status | $task |"
    }
    "**$complete of $($seen.Count) first-backlog entries have completed cards.** " +
        $(if ($open.Count) { "Outstanding by exact ID — $($open -join ', ')." }) +
        "`n`n<details>`n<summary>First implementation backlog from guide §66</summary>`n`n" +
        "| ID | Task status | Original task |`n| --- | --- | --- |`n$($rows -join "`n")`n`n</details>"
}

function Confirm-ProgressSuites([string[]]$Results, [int]$Expected) {
    $suites = $passed = $ignored = 0
    foreach ($line in $Results) {
        if ($line -cmatch '^test result: ok\. (\d+) passed; 0 failed; (\d+) ignored;') {
            if ([int]$Matches[1] -eq 0) { throw 'Empty delivery suite. Check feature flags and ignored tests.' }
            $suites++
            $passed += [int]$Matches[1]
            $ignored += [int]$Matches[2]
        }
    }
    if ($suites -ne $Expected) { throw "Expected $Expected passing delivery suites, found $suites. Check target selection." }
    return "$suites linked suites, $passed passed, $ignored ignored. Review scope before changing status."
}

function Get-ProgressDashboard([string]$Root) {
    $tasks = [ordered]@{}
    $taskFiles = [string[]]@(Get-ChildItem -LiteralPath (Get-ProgressPath $Root 'tasks') -Filter '*.json' -File | ForEach-Object Name)
    [Array]::Sort($taskFiles, [StringComparer]::Ordinal)
    if ($taskFiles.Count -eq 0) { throw 'missing progress tasks' }
    foreach ($file in $taskFiles) {
        $task = Read-ProgressSource $Root "tasks/$file" | ConvertFrom-Json -AsHashtable
        if ($task.id -cne [IO.Path]::GetFileNameWithoutExtension($file) -or
            $task.id -cnotmatch '^[A-Z0-9]+(?:-[A-Z0-9]+)+$' -or
            $task.status -cnotin @('planned', 'in_progress', 'blocked', 'complete') -or
            -not ($task.objective -is [string]) -or -not $task.objective.Trim()) {
            throw "invalid task: $file"
        }
        foreach ($dep in $task.depends_on) {
            if ($dep -cnotmatch '^[A-Z0-9]+(?:-[A-Z0-9]+)*$') { throw "invalid task dependency: $file" }
        }
        $tasks[$task.id] = $task
    }
    $quality = @{}
    foreach ($id in $tasks.Keys) {
        $name = "evidence/quality/$id.json"
        if (Test-Path -LiteralPath (Get-ProgressPath $Root $name)) {
            $receipt = Read-ProgressSource $Root $name | ConvertFrom-Json -AsHashtable
            if ($receipt.task_id -cne $id -or $receipt.status -cnotin @('pending', 'qualified')) {
                throw "invalid quality record: $name"
            }
            $quality[$id] = $receipt
        }
    }
    $out = [Collections.Generic.List[string]]::new()
    $out.Add(@'
# ANVL progress

Generated view — edit the owning records, not this file. After reviewing changes,
run `pwsh -NoProfile -File tools/design-check.ps1 -RecordReview` to cascade the
updates into this dashboard and the documentation snapshot. Normal checks are
read-only and reject a stale view; there is no background watcher.

This reports recorded status, not newly executed tests. Task completion is bounded
by its acceptance contract; it is not full-language, native-backend or release
completion. Quality status is reported separately and is not requalified here.
Counts are bookkeeping, not a percentage of a finished language.

Research-to-delivery connections and current-input gaps are in the
[generated trace report](experiments/process-018/traceability.json), with
[owning routes and evidence watchpoints](research/feature-design-evidence-audit-2026.md#executable-trace-routes).
Its code scopes are not function-level test coverage; stale observations stay
unqualified until their owning checks are reconciled.

## At a glance

[Product goals](#product-goals) · [Original roadmap](#original-roadmap) · [AI-native delivery](#ai-native-delivery) · [Current execution](#current-application-execution) · [Task details](#task-details)
· [Features](#language-features) · [Native roadmap](#native-compiler-roadmap)
· [Programs](#proof-program-portfolio) · [FORGE and Performance Lab](#ecosystem-path)

| Task family | Complete | In progress | Blocked | Planned | Total |
| --- | ---: | ---: | ---: | ---: | ---: |
'@)
    $families = [string[]]@($tasks.Keys | ForEach-Object { $_.Split('-')[0] } | Select-Object -Unique)
    [Array]::Sort($families, [StringComparer]::Ordinal)
    foreach ($family in $families) {
        $members = @($tasks.Values | Where-Object { $_.id.Split('-')[0] -ceq $family })
        $counts = foreach ($status in @('complete', 'in_progress', 'blocked', 'planned')) {
            @($members | Where-Object { $_.status -ceq $status }).Count
        }
        $out.Add("| $family | $($counts -join ' | ') | $($members.Count) |")
    }
    $out.Add("`n$($tasks.Count) task cards. Milestone gate completion is not completion of every subsequent implementation slice.")
    $delivery = Get-ProgressOutcomes $Root
    $register = 'research/feature-comparison-and-prospects-2026.md'
    $goals = Get-ProgressSection (Read-ProgressSource $Root $register) 'Product goals'
    $out.Add("`n## Product goals`n`n" + (Convert-ProgressLinks $Root $register $goals))
    $guide = 'anvl_unified_development_guide_v0_4.md'
    $out.Add("`n## Original roadmap`n`n" + (Get-ProgressBacklog $delivery.Guide $tasks))
    $out.Add("`nSee [selected features and remaining gaps](#language-features) for individual language capabilities.")
    $out.Add("`n" + $delivery.Roadmap)
    $out.Add("`n<details>`n<summary>Original milestone exit gates and parallel workstreams from guide §§65 and 83</summary>`n")
    $out.Add((Convert-ProgressLinks $Root $guide $delivery.Gates))
    $out.Add("`n</details>`n`n## AI-native delivery`n`n" + $delivery.Agent)
    $out.Add("`n## Open tasks`n`nStatuses come directly from task cards. Dependency warnings also appear for completed cards below.`n")
    $header = "| Task | Status | Scope | Dependencies not recorded complete | Recorded quality |`n| --- | --- | --- | --- | --- |"
    $rows = @{}
    foreach ($id in $tasks.Keys) {
        $task = $tasks[$id]
        $deps = @(
            foreach ($dep in $task.depends_on) {
                if (-not $tasks.Contains($dep)) { "$dep (no task card)" }
                elseif ($tasks[$dep].status -cne 'complete') { "$dep ($($tasks[$dep].status))" }
            }
        )
        $dependency = if ($deps.Count) { $deps -join '; ' } else { 'none recorded' }
        $receipt = if ($quality.ContainsKey($id)) { "[$($quality[$id].status)](evidence/quality/$id.json)" } else { 'not recorded' }
        $rows[$id] = "| [$id](tasks/$id.json) | $($task.status) | $(Convert-ProgressCell $task.objective) | $dependency | $receipt |"
    }
    $out.Add($header)
    foreach ($id in $tasks.Keys) { if ($tasks[$id].status -cne 'complete') { $out.Add($rows[$id]) } }
    $out.Add("`n## Current application execution`n`nOwner: [LOG delivery plan](experiments/log-cli-001/plan.md#current-execution). Only its current section is reproduced; dated evidence stays dated.`n")
    $plan = 'experiments/log-cli-001/plan.md'
    $out.Add((Convert-ProgressLinks $Root $plan (Get-ProgressSection (Read-ProgressSource $Root $plan) 'Current execution')))
    $out.Add("`n## Task details`n`n<details>`n<summary>All task cards and dependency warnings</summary>`n")
    $out.Add($header)
    foreach ($id in $tasks.Keys) { $out.Add($rows[$id]) }
    $out.Add("`n</details>`n`n<details>`n<summary>Recorded quality reasons (not a fresh qualification run)</summary>`n")
    foreach ($id in $tasks.Keys) {
        if ($quality.ContainsKey($id)) {
            $out.Add("### $id — $($quality[$id].status)`n`n[evidence/quality/$id.json](evidence/quality/$id.json)`n")
            $reason = $quality[$id].reason
            $out.Add($(if ($reason) { [string]$reason } else { 'No summary reason recorded; inspect the receipt for evidence and limits.' }))
            $out.Add('')
        }
    }
    $out.Add("</details>`n`n## Language features`n`nOwner: [feature inventory](research/language-feature-inventory-2026.md#normalized-feature-coverage). Bounded support is not universal support; proposed probes are not executed tests.`n")
    $features = 'research/language-feature-inventory-2026.md'
    $featureText = Read-ProgressSource $Root $features
    $profile = 'research/language-matrix/detail-profiles/anvl.md'
    $profileText = Read-ProgressSource $Root $profile
    $out.Add((Convert-ProgressLinks $Root $profile (Get-ProgressSection $profileText 'Evidence by intent')))
    # The ordinary check reads the profile without rebuilding the full research matrix.
    foreach ($name in 'anvl-details.json', 'subfeatures.json') {
        $path = Get-ProgressPath $Root "research/language-matrix/$name"
        $marker = "<!-- $name $((Get-FileHash -LiteralPath $path -Algorithm SHA256).Hash) -->"
        if (-not $profileText.Contains($marker, [StringComparison]::Ordinal)) {
            throw "stale feature profile for $name. Review the change and run tools/design-check.ps1 -RecordReview."
        }
        $out.Add($marker)
    }
    $out.Add("`n[All individual claims, their scope and sources]($profile)")
    $out.Add("`n### Feature families`n")
    $out.Add((Convert-ProgressLinks $Root $features (Get-ProgressSection $featureText 'ANVL evidence and status vocabulary')))
    $table = @(Get-ProgressTable (Get-ProgressSection $featureText 'Normalized feature coverage') '| ID | Programmer capability; useful comparators | ANVL status and evidence | Smallest useful coverage probe |')
    $seen = [Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)
    foreach ($line in $table | Select-Object -Skip 2) {
        if ($line -cnotmatch '^\| (F[0-9]+) \|') { throw "invalid feature row: $line" }
        if (-not $seen.Add($Matches[1])) { throw "duplicate feature: $($Matches[1])" }
    }
    $out.Add("`n$($seen.Count) tracked capability rows. Prospective ideas and shared experiments remain in the [comparison register](research/feature-comparison-and-prospects-2026.md) and [design audit](research/feature-design-evidence-audit-2026.md).`n")
    $out.Add((Convert-ProgressLinks $Root $features ($table -join "`n")))
    $out.Add("`n## Native compiler roadmap`n`nThe [original proposal](experiments/native-backend-001/proposal.md#ordered-implementation-slices-after-approval) supplies these exit conditions. Task status tracks exact card IDs only. See M3 above for working code, revised backend choices and remaining qualification.`n")
    $native = 'experiments/native-backend-001/proposal.md'
    $table = @(Get-ProgressTable (Get-ProgressSection (Read-ProgressSource $Root $native) 'Ordered implementation slices after approval') '| Slice | Depends on | Deliverable and exit condition |')
    $out.Add("| Slice | Task status | Depends on | Deliverable and exit condition |`n| --- | --- | --- | --- |")
    $seen.Clear()
    foreach ($line in $table | Select-Object -Skip 2) {
        if ($line -cnotmatch '^\| (M3-[0-9]+) ') { throw "invalid native row: $line" }
        $id = $Matches[1]
        if (-not $seen.Add($id)) { throw "duplicate native slice: $id" }
        $rebased = Convert-ProgressLinks $Root $native $line
        $cells = [regex]::Split($rebased.Trim('|'), '(?<!\\)\|')
        $status = if ($tasks.Contains($id)) { "[$($tasks[$id].status)](tasks/$id.json)" } else { 'no task card' }
        $out.Add("| $($cells[0].Trim()) | $status | $($cells[1].Trim()) | $($cells[2].Trim()) |")
    }
    $out.Add("`n## Proof-program portfolio`n`nOwner: [guide portfolio](anvl_unified_development_guide_v0_4.md). These are intended validation workloads and earliest eligible stages, not implemented-program counts. Active application status is above; later applications need their own scoped tasks.`n")
    $table = @(Get-ProgressTable $delivery.Guide '| Reference program | First bounded slice | Primary proof surface | Earliest stage |')
    $out.Add((Convert-ProgressLinks $Root $guide ($table -join "`n")))
    $out.Add("`n### Focused conformance programs`n")
    $table = @(Get-ProgressTable $delivery.Guide '| Program | Required pressure |')
    $out.Add((Convert-ProgressLinks $Root $guide ($table -join "`n")))
    $out.Add("`n## Ecosystem path`n`nOwner: [ANVL / FORGE / Performance Lab path](experiments/process-018/ecosystem-validation-path.md). Planned integration is not an implemented product or authorization to change other repositories.`n")
    $ecosystem = 'experiments/process-018/ecosystem-validation-path.md'
    $ecoText = Read-ProgressSource $Root $ecosystem
    foreach ($heading in @('Direction and responsibilities', 'Staged path and evidence')) {
        $out.Add((Convert-ProgressLinks $Root $ecosystem (Get-ProgressSection $ecoText $heading)))
        $out.Add('')
    }
    $out.Add("## Ownership and limits`n`nUse [DESIGN.md](DESIGN.md) for the full document map, accepted decisions and research. Update status, scope and evidence in the linked owners, then review and regenerate. This generator does not approve decisions, infer completion from test counts, execute programs, reconcile contradictory claims or prove evidence remains valid. Those remain explicit review and qualification duties.`n")
    return ($out -join "`n").Replace("`r`n", "`n")
}

function Write-ProgressDashboard([string]$Root) {
    $path = Get-ProgressPath $Root 'PROGRESS.md'
    $text = Get-ProgressDashboard $Root
    [IO.File]::WriteAllText($path, $text, [Text.UTF8Encoding]::new($false))
}

function Assert-ProgressDashboard([string]$Root) {
    $path = Get-ProgressPath $Root 'PROGRESS.md'
    if (-not (Test-Path -LiteralPath $path) -or
        [IO.File]::ReadAllText($path) -cne (Get-ProgressDashboard $Root)) {
        throw 'stale progress dashboard: review changed records and linked tests with tools/progress.ps1 -TestOutcomes, then run tools/design-check.ps1 -RecordReview'
    }
}

if ($Library) { return }
if ($TestOutcomes) {
    if ($Write -or $Verify) { throw 'Run TestOutcomes separately from Write or Verify.' }
    $delivery = Get-ProgressOutcomes $Root
    if (-not $delivery.TestCount) { throw 'No delivery tests selected.' }
    $testArgs = $delivery.TestArgs
    Push-Location -LiteralPath $Root
    try {
        & cargo test --locked --features anvl-elaborate/cli @testArgs -- --color never | Tee-Object -Variable results
        if ($LASTEXITCODE -ne 0) { throw 'Delivery tests failed. Review affected outcomes.' }
        Confirm-ProgressSuites $results $delivery.TestCount
    } finally { Pop-Location }
    return
}
if ($Write -and $Verify) { throw 'Choose Write or Verify, not both.' }
if ($Write) { Write-ProgressDashboard $Root }
if ($Write -or $Verify) { Assert-ProgressDashboard $Root; Write-Output 'Progress dashboard verified.' }
else { Get-ProgressDashboard $Root }
