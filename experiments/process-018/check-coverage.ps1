# PROCESS-018 dated documentation audit; run from the repository root.
# Record coverage only, not a new CI gate or scientific-adequacy validator.
$ErrorActionPreference = 'Stop'
$featureAudit = Get-Content -Raw research/feature-design-evidence-audit-2026.md
function Assert-AuditRows([string]$Text, [string]$Prefix, [int]$Count) {
    $rows = @([regex]::Matches($Text, "(?m)^\| ($Prefix\d{2}) \|") | ForEach-Object { $_.Groups[1].Value })
    $expected = @(1..$Count | ForEach-Object { '{0}{1:00}' -f $Prefix, $_ })
    if (($rows -join ',') -cne ($expected -join ',')) { throw "incorrect $Prefix coverage" }
}
Assert-AuditRows $featureAudit 'F' 34
Assert-AuditRows $featureAudit 'P' 9
$inventory = Get-Content -Raw research/language-feature-inventory-2026.md
Assert-AuditRows $inventory 'F' 34
foreach ($badAudit in @(
    ($featureAudit -replace '(?m)^\| F04 \|[^\r\n]*\r?\n', ''),
    ($featureAudit -replace '(?m)^(\| F04 \|[^\r\n]*)', ('$1' + [Environment]::NewLine + '$1'))
)) {
    $caught = $false
    try { Assert-AuditRows $badAudit 'F' 34 } catch {
        if ($_.Exception.Message -cne 'incorrect F coverage') { throw }
        $caught = $true
    }
    if (-not $caught) { throw 'coverage control survived' }
}
$batchIds = @([regex]::Matches($featureAudit, '(?m)^\| (B\d+) [^|]+\|') | ForEach-Object { $_.Groups[1].Value })
if (($batchIds -join ',') -cne ((1..10 | ForEach-Object { "B$_" }) -join ',')) { throw 'batch inventory' }
$dimensions = @([regex]::Matches($featureAudit, '(?m)^\| (\d+) [^|]+\|') | ForEach-Object { [int]$_.Groups[1].Value })
if (($dimensions -join ',') -cne ((1..14) -join ',')) { throw 'dimension inventory' }
function Assert-Fields($Rows, [int]$Count, [string[]]$Fields, [string]$Label) {
    if (@($Rows).Count -ne $Count -or @($Rows.id | Sort-Object -Unique).Count -ne $Count) { throw "$Label count or identity" }
    foreach ($row in $Rows) {
        foreach ($field in $Fields) {
            if ($null -eq $row.$field -or @($row.$field).Count -eq 0 -or [string]::IsNullOrWhiteSpace(($row.$field -join ''))) { throw "$Label $($row.id) missing $field" }
        }
    }
}
$hc = Get-Content -Raw research/historical-concepts-2026.json | ConvertFrom-Json
Assert-Fields $hc.concepts 19 @('assumptions','failure_modes','owners','sources','evidence_test','decision') 'HC'
$ri = Get-Content -Raw research/recovered-ideas-portfolio-2026.json | ConvertFrom-Json
Assert-Fields $ri.ideas 51 @('owners','source_ids','falsifiable_trial','disposition') 'RI'
Assert-Fields $ri.synthesized_experiments 13 @('owners','ingredients','earliest_gate','hypothesis','conservative_baseline','success','kill','evidence') 'RX'
$ai = Get-Content -Raw research/ai-native-positioning-2025-2026.json | ConvertFrom-Json
Assert-Fields $ai.cross_ecosystem_findings 11 @('finding','anvl_owner') 'AI'
$ledger = Get-Content -Raw experiments/design-coverage-001/ledger.json | ConvertFrom-Json
Assert-Fields $ledger.frontiers 34 @('scope','review_state','earliest_review_point','latest_safe_point','activation_tasks','evidence_trigger','review_depth','owner_gate','source_ids','alternatives_to_compare','migration_and_rollback') 'frontier'
foreach ($concept in $hc.concepts) { foreach ($source in $concept.sources) { if ($source -cnotin $hc.sources.id) { throw "unknown HC source $source" } } }
foreach ($idea in $ri.ideas) { foreach ($source in $idea.source_ids) { if ($source -cnotin $ri.sources.id) { throw "unknown RI source $source" } } }
foreach ($bundle in $ri.synthesized_experiments) { foreach ($ingredient in $bundle.ingredients) { if ($ingredient -cnotin $ri.ideas.id) { throw "unknown RX ingredient $ingredient" } } }
foreach ($frontier in $ledger.frontiers) { foreach ($source in $frontier.source_ids) { if ($source -cnotin $ledger.sources.id) { throw "unknown frontier source $source" } } }
if (-not (Test-Json -LiteralPath tasks/PROCESS-018.json -SchemaFile spec/schemas/task.schema.json)) { throw 'task schema' }
'PASS: exact F01-F34 coverage in audit and inventory; P01-P09; ten shared batches; fourteen design dimensions.'
'PASS: missing and duplicate F04 controls rejected by the unchanged coverage assertion.'
'PASS: 19 HC, 51 RI, 13 RX, 11 AI findings and 34 frontier records have the reviewed planning fields and valid source/ingredient references.'
'PASS: task schema. These checks establish record coverage, not research adequacy, feature execution or safety.'

