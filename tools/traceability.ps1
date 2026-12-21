param([switch]$Write, [switch]$Verify, [switch]$RequireFresh, [switch]$Library,
    [string]$Root = (Split-Path -Parent $PSScriptRoot))
$ErrorActionPreference = 'Stop'
$traceOptions = @{ Write=$Write; Verify=$Verify; RequireFresh=$RequireFresh; Library=$Library; Root=$Root }
. (Join-Path $PSScriptRoot 'progress.ps1') -Library

function Get-TraceLinks([string]$Root, [string]$Source, [string]$Text) {
    $validated = [Collections.Generic.Dictionary[string,string]]::new([StringComparer]::Ordinal)
    $parent = Split-Path -Parent $Source
    foreach ($match in [regex]::Matches($Text, '\[[^\]\r\n]+\]\(([^)\r\n]*)\)')) {
        $target = $match.Groups[1].Value
        if ($target -match '^(#|https?://|mailto:)') { continue }
        $name = $target.Split('#', 2)[0]
        # Reuse only exact spellings in this call; keep every edge and its order.
        if (-not $validated.ContainsKey($name)) {
            $local = if ($parent) { Join-Path $parent $name } else { $name }
            $path = Get-ProgressPath $Root $local
            if (-not (Test-Path -LiteralPath $path -PathType Leaf)) { throw "missing trace link: $Source -> $target" }
            $validated.Add($name, [IO.Path]::GetRelativePath([IO.Path]::GetFullPath($Root), $path).Replace('\', '/'))
        }
        $validated[$name]
    }
}

function Get-TraceIds([string]$Text, [string]$Pattern, [string]$Label) {
    $ids = @([regex]::Matches($Text, $Pattern) | ForEach-Object { $_.Groups[1].Value })
    if (-not $ids.Count -or @($ids | Select-Object -Unique).Count -ne $ids.Count) { throw "missing or duplicate $Label" }
    return $ids
}

function Assert-TraceSet($Expected, $Actual, [string]$Label) {
    if (@(Compare-Object -CaseSensitive @($Expected) @($Actual)).Count) { throw "$Label mismatch" }
}

function Get-TraceabilityReport([string]$Root) {
    $Root = [IO.Path]::GetFullPath($Root)
    $tasks = [ordered]@{}
    foreach ($file in Get-ChildItem -LiteralPath (Get-ProgressPath $Root 'tasks') -Filter '*.json' -File | Sort-Object Name) {
        $task = Read-ProgressSource $Root "tasks/$($file.Name)" | ConvertFrom-Json -AsHashtable
        if ($task.id -cne $file.BaseName) { throw "invalid trace task: $($file.Name)" }
        $tasks[$task.id] = $task
    }
    $agents = @{}
    $agentDir = Get-ProgressPath $Root 'evidence/agent'
    if (Test-Path -LiteralPath $agentDir) {
        foreach ($file in Get-ChildItem -LiteralPath $agentDir -Filter '*.json' -File) {
            $agent = Read-ProgressSource $Root "evidence/agent/$($file.Name)" | ConvertFrom-Json -AsHashtable
            if ($agent.task_id -cne $file.BaseName -or -not $tasks.Contains($agent.task_id)) { throw "orphan trace evidence: $($file.Name)" }
            $agents[$agent.task_id] = $agent
        }
    }
    $seen = [Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)
    $visited = [Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)
    $queue = [Collections.Generic.Queue[string]]::new()
    $queue.Enqueue('DESIGN.md')
    while ($queue.Count) {
        $name = $queue.Dequeue()
        if (-not $visited.Add($name)) { continue }
        $null = $seen.Add($name)
        foreach ($target in Get-TraceLinks $Root $name (Read-ProgressSource $Root $name)) {
            $null = $seen.Add($target)
            if ($target.EndsWith('.md', [StringComparison]::Ordinal)) { $queue.Enqueue($target) }
        }
    }
    $research = @(Get-ChildItem -LiteralPath (Get-ProgressPath $Root 'research') -Recurse -File | ForEach-Object {
        [IO.Path]::GetRelativePath($Root, $_.FullName).Replace('\', '/')
    } | Sort-Object -CaseSensitive)
    foreach ($name in $research) {
        $null = Get-ProgressPath $Root $name
        if (-not $seen.Contains($name)) { throw "unreachable research: $name" }
    }
    $auditPath = 'research/feature-design-evidence-audit-2026.md'
    $audit = Read-ProgressSource $Root $auditPath
    $features = @(Get-TraceIds (Read-ProgressSource $Root 'research/language-feature-inventory-2026.md') '(?m)^\| (F\d+) \|' 'capabilities')
    $prospects = @(Get-TraceIds (Read-ProgressSource $Root 'research/feature-comparison-and-prospects-2026.md') '(?m)^\| (P\d+):' 'prospects')
    Assert-TraceSet $features @(Get-TraceIds $audit '(?m)^\| (F\d+) \|' 'audited capabilities') 'capability inventory'
    Assert-TraceSet $prospects @(Get-TraceIds $audit '(?m)^\| (P\d+) \|' 'audited prospects') 'prospect inventory'
    $batches = @(Get-TraceIds $audit '(?m)^\| (B\d+) [^|]' 'batches')
    $routes = @(
        foreach ($row in @(Get-ProgressTable (Get-ProgressSection $audit 'Executable trace routes') '| Batch | Delivery owner and boundary | Authority | Implementation witness | Test witness | Evidence and limits |') | Select-Object -Skip 2) {
            $cells = @([regex]::Split($row.Trim('|'), '(?<!\\)\|') | ForEach-Object Trim)
            $batch = $cells[0]
            $owners = @(Get-TraceLinks $Root $auditPath $cells[1] | Where-Object { $_ -match '^tasks/[^/]+\.json$' })
            if (-not $owners.Count) { throw "missing delivery owner: $batch" }
            foreach ($owner in $owners) {
                if (-not $tasks.Contains([IO.Path]::GetFileNameWithoutExtension($owner))) { throw "unknown delivery owner: $owner" }
            }
            $authority = @(Get-TraceLinks $Root $auditPath $cells[2] | Where-Object { $_.StartsWith('spec/') })
            $implementation = @(Get-TraceLinks $Root $auditPath $cells[3] | Where-Object { $_ -match '\.(rs|ps1|py|anvl|lean|c|h)$' })
            $tests = @(Get-TraceLinks $Root $auditPath $cells[4] | Where-Object { $_ -match '(test|conformance|cases|check)' })
            $evidence = @(Get-TraceLinks $Root $auditPath $cells[5] | Where-Object { $_ -match '^(experiments|evidence)/' })
            if (-not $authority.Count -or -not $implementation.Count -or -not $tests.Count -or -not $evidence.Count) { throw "incomplete trace route: $batch" }
            [ordered]@{ batch=$batch; owners=$owners; boundary=$cells[1]; authority=$authority; implementation=$implementation; tests=$tests; evidence=$evidence; limits=$cells[5] }
        }
    )
    if (@($routes.batch | Select-Object -Unique).Count -ne $routes.Count) { throw 'duplicate batch route' }
    Assert-TraceSet $batches @($routes.batch) 'batch route'
    $capabilityRoutes = [ordered]@{}
    foreach ($row in [regex]::Matches($audit, '(?m)^\| ([FP]\d+) \|[^\r\n]+')) {
        $id = $row.Groups[1].Value
        $cells = [regex]::Split($row.Value.Trim('|'), '(?<!\\)\|')
        $cell = if ($id.StartsWith('F')) { $cells[2] } else { $cells[1] }
        $refs = @([regex]::Matches($cell, '\bB\d+\b') | ForEach-Object Value | Select-Object -Unique)
        if (-not $refs.Count -or @($refs | Where-Object { $_ -cnotin $batches }).Count) { throw "unknown or missing capability route: $id" }
        $capabilityRoutes[$id] = $refs
    }
    # Index this report's rules by literal path. PowerShell string equality is
    # invariant and case-sensitive here. The directory check below stays ordinal.
    $rules = [Collections.Generic.List[object]]::new()
    $byPath = [Collections.Generic.Dictionary[string,object]]::new([StringComparer]::InvariantCulture)
    foreach ($id in $tasks.Keys) {
        foreach ($change in $true, $false) {
            $patterns = $change ? $agents[$id].changes.files : $tasks[$id].required_outputs
            foreach ($pattern in $patterns) {
                if (-not $pattern) { continue }
                $stem = $pattern.TrimEnd('/')
                # Escapes can change even a literal spelling. Always try these rules.
                $key = $pattern.IndexOfAny([char[]]'*?[]`') -ge 0 ? '' : $stem
                if (-not $byPath.ContainsKey($key)) { $byPath[$key] = [Collections.Generic.List[int]]::new() }
                $byPath[$key].Add($rules.Count)
                $matcher = [System.Management.Automation.WildcardPattern]::Get($pattern, [System.Management.Automation.WildcardOptions]::None)
                $rules.Add(@{ id=$id; change=$change; pattern=$pattern; prefix=$stem + '/'; matcher=$matcher })
            }
        }
    }
    $code = @(
        foreach ($dir in @('crates', 'tools', 'scripts', 'examples', 'semantics')) {
            $base = Get-ProgressPath $Root $dir
            if (-not (Test-Path -LiteralPath $base)) { continue }
            foreach ($file in Get-ChildItem -LiteralPath $base -Recurse -File -Force | Sort-Object FullName) {
                $name = [IO.Path]::GetRelativePath($Root, $file.FullName).Replace('\', '/')
                # bench.py writes generated source copies here for each local run.
                if ($name -clike 'examples/basics/bench/work/*') { continue }
                if ($name -match '/(target|vendor|__pycache__|\.lake)/' -or $file.Extension -cnotin @('.rs','.py','.ps1','.anvl','.lean','.c','.h')) { continue }
                $null = Get-ProgressPath $Root $name
                # Merge the file, its ancestors and wildcard rules in task and pattern order.
                $candidates = [Collections.Generic.SortedSet[int]]::new()
                $key = $name
                while ($true) {
                    if ($byPath.ContainsKey($key)) { $candidates.UnionWith($byPath[$key]) }
                    if (-not $key) { break }
                    $key = $key.Substring(0, [Math]::Max(0, $key.LastIndexOf('/')))
                }
                $mentions = [ordered]@{}
                $changes = [ordered]@{}
                $outputs = [ordered]@{}
                foreach ($index in $candidates) {
                    $rule = $rules[$index]
                    if ($rule.change -and $name -ceq $rule.pattern) {
                        $mentions[$rule.id] = $true
                        continue
                    }
                    $owners = $rule.change ? $changes : $outputs
                    if (-not $owners.Contains($rule.id) -and
                        ($rule.matcher.IsMatch($name) -or $name.StartsWith($rule.prefix, [StringComparison]::Ordinal))) {
                        $owners[$rule.id] = $true
                    }
                }
                $exact = @($mentions.Keys)
                $declaredChanges = @($changes.Keys)
                $declared = @($outputs.Keys)
                if (-not $exact.Count -and -not $declared.Count -and -not $declaredChanges.Count) { throw "unowned code: $name (allowed_paths is permission, not delivery evidence)" }
                [ordered]@{ path=$name; exact_evidence=$exact; declared_outputs=$declared; declared_changes=$declaredChanges }
            }
        }
    )
    $pending = @(
        foreach ($id in $tasks.Keys) {
            $path = Get-ProgressPath $Root "evidence/quality/$id.json"
            if (Test-Path -LiteralPath $path) {
                $quality = Read-ProgressSource $Root "evidence/quality/$id.json" | ConvertFrom-Json -AsHashtable
                if ($quality.status -ceq 'pending') { [ordered]@{ task=$id; reason=$quality.reason } }
            }
        }
    )
    $hashes = @{}
    $watchpoints = @(
        foreach ($row in @(Get-ProgressTable (Get-ProgressSection $audit 'Evidence freshness watchpoints') '| Record | Hash map | Owner | Required before |') | Select-Object -Skip 2) {
            $cells = @([regex]::Split($row.Trim('|'), '(?<!\\)\|') | ForEach-Object Trim)
            $record = @(Get-TraceLinks $Root $auditPath $cells[0])
            $owners = @(Get-TraceLinks $Root $auditPath $cells[2] | Where-Object { $_ -match '^tasks/[^/]+\.json$' })
            if ($record.Count -ne 1 -or -not $owners.Count) { throw 'invalid evidence watchpoint owner/record' }
            if ($cells[1] -cne '$' -and $cells[1] -cnotmatch '^[A-Za-z_][A-Za-z0-9_]*(\.[A-Za-z_][A-Za-z0-9_]*)*$') { throw 'invalid evidence selector' }
            $map = Read-ProgressSource $Root $record[0] | ConvertFrom-Json -AsHashtable
            if ($cells[1] -cne '$') { foreach ($field in $cells[1].Split('.')) { $map = $map[$field] } }
            if (-not ($map -is [Collections.IDictionary]) -or -not $map.Count) { throw "missing evidence hash map: $($record[0]) $($cells[1])" }
            $unverified = [Collections.Generic.List[string]]::new()
            $stale = @(
                foreach ($name in $map.Keys | Sort-Object -CaseSensitive) {
                    $expected = $map[$name]
                    if ($expected -cnotmatch '^(sha256:)?[0-9a-f]{64}$') { throw "invalid evidence hash: $($record[0]) -> $name" }
                    # Existing producers also use bare binary/runner identities, not file names.
                    if ($name -cin @('binary', 'runner') -or $name.StartsWith('binary:', [StringComparison]::Ordinal)) { $unverified.Add($name); continue }
                    if (-not $hashes.ContainsKey($name)) {
                        $path = Get-ProgressPath $Root $name
                        $hashes[$name] = if (Test-Path -LiteralPath $path -PathType Leaf) { (Get-FileHash -LiteralPath $path -Algorithm SHA256).Hash.ToLowerInvariant() } else { $null }
                    }
                    $expected = $expected -creplace '^sha256:', ''
                    # Check the live bytes every time. Once stale, a second edit
                    # does not change the obligation to rerun this experiment.
                    if ($expected -cne $hashes[$name]) {
                        [ordered]@{ path=$name; expected=$expected; missing=($null -eq $hashes[$name]) }
                    }
                }
            )
            [ordered]@{ record=$record[0]; selector=$cells[1]; owners=$owners; required_before=$cells[3]; inputs=$map.Count; stale=$stale; unverified=$unverified.ToArray(); status=$(if ($stale.Count) { 'stale_before_reuse' } elseif ($unverified.Count) { 'source_inputs_match_host_artifacts_unverified' } else { 'inputs_match_not_requalified' }) }
        }
    )
    return [ordered]@{
        schema='anvl-traceability/1'
        summary=[ordered]@{
            research_files=$research.Count; capabilities=$features.Count; prospects=$prospects.Count; batch_routes=$routes.Count
            code_files=$code.Count; exact_change_mentions=@($code | Where-Object { $_.exact_evidence.Count }).Count
            declared_scope_only=@($code | Where-Object { -not $_.exact_evidence.Count }).Count
            pending_quality_tasks=$pending.Count; evidence_watchpoints=$watchpoints.Count
            stale_watchpoints=@($watchpoints | Where-Object { $_.stale.Count }).Count
            unverified_host_artifacts=@($watchpoints | ForEach-Object unverified).Count
        }
        scope='Structural links and recorded delivery scopes, not function-level semantic coverage. Research is all research/ files; implementation is selected source suffixes under crates/tools/scripts/examples/semantics. Markdown traversal follows inline local file links; JSON and source are endpoints. Fragments, websites and scientific adequacy are not validated. Explicit freshness watchpoints do not supersede slice_receipt.py, task_closure.py or experiment validators. Historical mismatches are not corrupt evidence; requalify before reuse.'
        markdown_pages=$visited.Count; linked_files=$seen.Count; research=$research
        capabilities=$features; prospects=$prospects; capability_routes=$capabilityRoutes; routes=$routes
        code=$code; pending_quality=$pending; evidence=$watchpoints
    }
}

if ($traceOptions.Library) { return }
$report = Get-TraceabilityReport $traceOptions.Root
$json = ($report | ConvertTo-Json -Depth 30).Replace("`r`n", "`n") + "`n"
$path = Get-ProgressPath $traceOptions.Root 'experiments/process-018/traceability.json'
if ($traceOptions.Write -and $traceOptions.Verify) { throw 'Choose Write or Verify, not both.' }
if ($traceOptions.Write) { [IO.File]::WriteAllText($path, $json, [Text.UTF8Encoding]::new($false)) }
if ($traceOptions.Verify -and (-not (Test-Path -LiteralPath $path) -or [IO.File]::ReadAllText($path) -cne $json)) { throw 'stale traceability report: review owners, then run tools/design-check.ps1 -RecordReview' }
if ($traceOptions.RequireFresh -and @($report.evidence | Where-Object { $_.stale.Count -or $_.unverified.Count }).Count) { throw 'trace evidence requires requalification' }
if ($traceOptions.Write -or $traceOptions.Verify) { Write-Output "Traceability view verified: $($report.research.Count) research files, $($report.routes.Count) routes, $($report.code.Count) code files; $(@($report.evidence | Where-Object { $_.stale.Count }).Count) stale watchpoints. Link coverage is not behavioral qualification." }
else { $json }
