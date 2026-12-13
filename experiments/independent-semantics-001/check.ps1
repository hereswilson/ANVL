$ErrorActionPreference = "Stop"
$repoRoot = Split-Path -Parent (Split-Path -Parent $PSScriptRoot)
$root = $PSScriptRoot

function Read-Json([string]$name) {
    Get-Content -Raw -LiteralPath (Join-Path $root $name) | ConvertFrom-Json
}

function Assert([bool]$condition, [string]$message) {
    if (-not $condition) { throw $message }
}

function Get-M1fFrozenSource([string]$Revision, [string]$Name) {
    $start = [Diagnostics.ProcessStartInfo]::new()
    $start.FileName = 'git'
    $start.WorkingDirectory = $repoRoot
    $start.UseShellExecute = $false
    $start.RedirectStandardOutput = $true
    $start.RedirectStandardError = $true
    $start.ArgumentList.Add('show')
    $start.ArgumentList.Add("$Revision`:$Name")
    $process = [Diagnostics.Process]::Start($start)
    $bytes = [IO.MemoryStream]::new()
    try {
        $process.StandardOutput.BaseStream.CopyTo($bytes)
        $errorText = $process.StandardError.ReadToEnd()
        $process.WaitForExit()
        Assert ($process.ExitCode -eq 0) "Cannot read frozen M1F source: $Name ($errorText)"
        $content = $bytes.ToArray()
        [pscustomobject]@{
            hash = "sha256:$([Convert]::ToHexString([Security.Cryptography.SHA256]::HashData($content)).ToLowerInvariant())"
            lines = @([Text.Encoding]::UTF8.GetString($content) -split '\r?\n' |
                Where-Object { $_.Trim() -ne '' -and -not $_.Trim().StartsWith('#') }).Count
            bytes = $content.Length
        }
    } finally { $bytes.Dispose(); $process.Dispose() }
}

function Assert-M1fCurrentMeasurements([string]$RepoRoot, $Record, $Budgets, $CertificateBudgets) {
    $paths = @('semantics/independent/m1f_model.py', 'semantics/independent/m1f_certificate.py',
        'semantics/independent/m1f_suite.py', 'semantics/independent/test_m1f_model.py',
        'experiments/independent-semantics-001/measure-current.py',
        'experiments/independent-semantics-001/production-corpus.json', 'experiments/independent-semantics-001/adapter-smoke.json')
    $python = if ($IsWindows) { 'python' } else { 'python3' }
    $testCount = & $python -B -c "import sys, unittest; sys.path.insert(0, sys.argv[1]); loader=unittest.TestLoader(); suite=loader.loadTestsFromName('semantics.independent.test_m1f_model'); print(suite.countTestCases()); sys.exit(bool(loader.errors))" $RepoRoot
    if ($LASTEXITCODE -ne 0 -or @($testCount).Count -ne 1 -or $testCount -cnotmatch '^[1-9][0-9]*$' -or
        $Record.schema -cne 'anvl-m1f-current-measurements/1' -or @($Record.hosts).Count -ne 2 -or
        (@($Record.hosts.host | Sort-Object) -join '|') -cne 'ubuntu_wsl|windows') {
        throw 'M1F current measurements: record or discovery'
    }
    foreach ($hostRecord in $Record.hosts) {
        if ($hostRecord.measured_on -notmatch '^\d{4}-\d{2}-\d{2}$' -or
            (@($hostRecord.sources.PSObject.Properties.Name | Sort-Object) -join '|') -cne (@($paths | Sort-Object) -join '|')) {
            throw 'M1F current measurements: source inventory'
        }
        foreach ($path in $paths) {
            if ($hostRecord.sources.$path -cne (Get-FileHash -LiteralPath (Join-Path $RepoRoot $path) -Algorithm SHA256).Hash.ToLowerInvariant()) {
                throw 'M1F current measurements: stale source'
            }
        }
        $samples = @($hostRecord.samples)
        if ($samples.Count -ne 5 -or (@($samples.run | Sort-Object) -join '|') -cne '1|2|3|4|5') {
            throw 'M1F current measurements: sample coverage'
        }
        foreach ($sample in $samples) {
            foreach ($name in @('seconds', 'peak_working_set_mib', 'baseline_seconds_per_case', 'check_seconds_per_case')) {
                if ($null -eq $sample.$name -or -not [double]::IsFinite([double]$sample.$name) -or [double]$sample.$name -le 0) {
                    throw 'M1F current measurements: invalid sample'
                }
            }
            if ($null -eq $sample.exit_code -or $sample.exit_code -ne 0 -or $sample.tests -ne [int]$testCount) {
                throw 'M1F current measurements: incomplete suite'
            }
        }
        # Nearest-rank p95 of five observations is their maximum.
        if (($samples.seconds | Measure-Object -Maximum).Maximum -gt $Budgets.single_host_model_seconds_p95 -or
            ($samples.peak_working_set_mib | Measure-Object -Maximum).Maximum -gt $Budgets.single_host_peak_working_set_mib -or
            (($samples.check_seconds_per_case | Measure-Object -Maximum).Maximum /
                ($samples.baseline_seconds_per_case | Measure-Object -Maximum).Maximum) -gt $CertificateBudgets.p95_ratio_limit) {
            throw 'M1F current measurements: resource budget'
        }
    }
    return $Record
}

$manifest = Read-Json "manifest.json"
$audit = Read-Json "audit.json"
$protocol = Read-Json "research-protocol.json"
$candidates = Read-Json "candidates.json"
$cases = Read-Json "cases.json"
$holdouts = Read-Json "holdouts.json"
$mutations = Read-Json "mutations.json"
$certificates = Read-Json "certificate-hypotheses.json"
$probes = Read-Json "probe-cases.json"
$amendment = Read-Json "preregistration-amendment-001.json"
$amendment2 = Read-Json "preregistration-amendment-002.json"
$amendment3 = Read-Json "preregistration-amendment-003.json"
$amendment4 = Read-Json "preregistration-amendment-004.json"
$freeze = Read-Json "preregistration-metadata.json"
$research = Read-Json "research.json"
$probeResults = Read-Json "probe-results.json"
$results = Read-Json "results.json"
$owner = Read-Json "owner-review.json"
$productionTdd = Read-Json "production-tdd.json"
$productionCorpus = Read-Json "production-corpus.json"
$productionMutations = Read-Json "production-mutations.json"
$certificateResults = Read-Json "certificate-results.json"
$productionMeasurements = Read-Json "production-measurements.json"
$platformConformance = Read-Json "platform-conformance.json"
$productionResults = Read-Json "production-results.json"
$externalReview = Read-Json "external-review.json"
$releaseTask = Get-Content -Raw -LiteralPath (Join-Path $repoRoot "tasks/RELEASE-001.json") | ConvertFrom-Json
$task = Get-Content -Raw -LiteralPath (Join-Path $repoRoot "tasks/M1F-001R.json") | ConvertFrom-Json
$evidence = Get-Content -Raw -LiteralPath (Join-Path $repoRoot "evidence/agent/M1F-001R.json") | ConvertFrom-Json

Assert ($manifest.experiment_id -ceq "independent-semantics-001") "M1F manifest identity mismatch."
Assert ($manifest.human_gate -ceq "required") "M1F owner gate must be required."
Assert ($audit.base_revision -ceq "5c86790470dcaee31e1a3751d234430750b36e0f") "M1F audit base revision drifted."
Assert (@($protocol.coverage_strata).Count -ge 12) "M1F research breadth regressed."
Assert ($protocol.source_policy.minimum_sources -ge 28) "M1F source floor regressed."
Assert (@($candidates.candidates).Count -ge 12) "M1F candidate breadth regressed."
Assert (@($cases.fixed_cases).Count -ge 48) "M1F fixed corpus regressed."
Assert (@($cases.metamorphic_relations).Count -ge 8) "M1F metamorphic corpus regressed."
Assert ($cases.generation.minimum_valid_cases -ge 256) "M1F generation floor regressed."
Assert (@($holdouts.holdouts).Count -ge 8) "M1F holdouts regressed."
Assert (@($mutations.mutations).Count -ge 24) "M1F mutation set regressed."
Assert (@($certificates.hypotheses).Count -ge 4) "M1F certificate hypotheses regressed."
Assert (@($probes.cases).Count -eq 16) "M1F probe corpus regressed."
Assert (@($probes.probe_mutations).Count -eq 6) "M1F probe mutation set regressed."
Assert ($amendment.result_state -clike "No Python or PowerShell prototype source*") "M1F pre-result amendment boundary drifted."
Assert ($amendment2.observed_first_run.surviving_equivalent_probe_mutation -ceq "Q02-right-to-left") "M1F probe-fix history drifted."
Assert ($amendment3.status -ceq "recorded_harness_correction" -and
    $amendment3.corrected_command -join " " -ceq "python -m unittest semantics.independent.test_m1f_model" -and
    $amendment3.evidence.red_exit_code -eq 1 -and $amendment3.evidence.green_exit_code -eq 0) "M1F production TDD harness correction is incomplete."
Assert ($amendment4.status -ceq "approved_before_affected_results" -and
    $amendment4.selected_option -ceq "bounded_split" -and
    @($amendment4.change).Count -eq 4 -and
    $amendment4.approval.status -ceq "approved" -and
    $amendment4.approval.reviewer -ceq "hereswilson" -and
    $amendment4.approval.reviewed_on -ceq "2026-09-01" -and
    $amendment4.approval.review_packet_hash -ceq "sha256:$((Get-FileHash -Algorithm SHA256 -LiteralPath (Join-Path $root 'amendment-004-review.md')).Hash.ToLowerInvariant())" -and
    $amendment4.result_state -match "No affected fixed-corpus") "M1F bounded-capacity amendment proposal is incomplete or prematurely approved."
Assert (Test-Path -LiteralPath (Join-Path $root "amendment-004-review.md") -PathType Leaf) "M1F bounded-capacity owner packet is missing."
Assert (@($freeze.frozen_files).Count -eq 9) "M1F freeze file set drifted."
Assert ($task.status -in @("in_progress", "complete")) "M1F research task status is invalid."
Assert (@($task.completion_dependencies.external).Count -eq 0) "M1F research subtask must not claim an external dependency."
Assert (@($evidence.external_validations).Count -eq 0) "M1F research must not claim external validation."

$strata = @($research.sources.strata | ForEach-Object { $_ } | Sort-Object -Unique)
$externalSources = @($research.sources | Where-Object { $_.class -cne "local_authority" -and $_.class -cne "local_evidence" })
$mechanizedSources = @($research.sources | Where-Object { $_.class -ceq "research_or_mechanized" })
$contrarySources = @($research.sources | Where-Object { $_.contrary })
Assert (@($research.sources).Count -ge $protocol.source_policy.minimum_sources) "M1F research source floor failed."
Assert ($externalSources.Count -ge $protocol.source_policy.minimum_external_primary_or_official) "M1F external source floor failed."
Assert ($mechanizedSources.Count -ge $protocol.source_policy.minimum_research_or_mechanized) "M1F research/mechanized source floor failed."
Assert ($contrarySources.Count -ge $protocol.source_policy.minimum_contrary_findings) "M1F contrary source floor failed."
Assert ($strata.Count -eq @($protocol.coverage_strata).Count) "M1F research strata are incomplete."
Assert (@($research.sources | Where-Object { [string]::IsNullOrWhiteSpace($_.locator) -or [string]::IsNullOrWhiteSpace($_.pin) -or [string]::IsNullOrWhiteSpace($_.finding) -or [string]::IsNullOrWhiteSpace($_.caution) }).Count -eq 0) "M1F research source detail is incomplete."

$weights = $protocol.candidate_scoring.weights
foreach ($row in $results.weighted_scores) {
    $total = 0
    foreach ($property in $weights.PSObject.Properties) {
        $scoreProperty = $row.scores.PSObject.Properties[$property.Name]
        Assert ($null -ne $scoreProperty) "M1F candidate $($row.candidate) lacks score $($property.Name)."
        $score = [int]$scoreProperty.Value
        Assert ($score -ge 0 -and $score -le 5) "M1F candidate $($row.candidate) score is out of range."
        $total += [int]$property.Value * $score
    }
    Assert ($total -eq [int]$row.weighted_total) "M1F candidate $($row.candidate) weighted total drifted."
}
$winner = @($results.weighted_scores | Sort-Object -Property @{Expression={-[int]$_.weighted_total}}, @{Expression={$_.candidate}})[0]
Assert ($winner.candidate -ceq "C01") "M1F frozen-weight winner drifted."
Assert ($results.selection.production_proposal -clike "C01 Python*") "M1F proposal selection drifted."
Assert (Test-Path -LiteralPath (Join-Path $root "proposal.md") -PathType Leaf) "M1F owner proposal is missing."
Assert (Test-Path -LiteralPath (Join-Path $root "review-packet.md") -PathType Leaf) "M1F owner review packet is missing."
Assert ($owner.approval -ceq "approved" -and $owner.reviewer -ceq "hereswilson" -and $owner.decision -ceq "0036" -and $owner.approved_on -ceq "2026-09-01") "M1F owner approval is missing."
Assert ($owner.proposal_hash -ceq "sha256:$((Get-FileHash -Algorithm SHA256 -LiteralPath (Join-Path $root 'proposal.md')).Hash.ToLowerInvariant())") "M1F proposal hash drifted."
Assert ($owner.review_packet_hash -ceq "sha256:$((Get-FileHash -Algorithm SHA256 -LiteralPath (Join-Path $root 'review-packet.md')).Hash.ToLowerInvariant())") "M1F review packet hash drifted."
Assert (Test-Path -LiteralPath (Join-Path $repoRoot "spec/decisions/0036-independent-executable-core-semantics.md") -PathType Leaf) "Approved Decision 0036 is missing."
$decisionText = Get-Content -Raw -LiteralPath (Join-Path $repoRoot "spec/decisions/0036-independent-executable-core-semantics.md")
Assert ($decisionText -match "Amendment 1: bounded 32-bit capacity evidence" -and
    $decisionText -match "approved this amendment on 2026-09-01") "Decision 0036 does not record Amendment 004 owner authority."

function Canon([object]$value) { $value | ConvertTo-Json -Compress -Depth 30 }
function Run-Probe([string]$implementation, [string]$mutant) {
    if ($implementation -ceq "python") {
        $arguments = @('-B', (Join-Path $root "probe.py"))
        if ($mutant) { $arguments += @("--mutant", $mutant) }
        $python = if ($IsWindows) { 'python' } else { 'python3' }
        $output = & $python @arguments
    }
    else {
        $arguments = @("-NoProfile", "-File", (Join-Path $root "probe.ps1"))
        if ($mutant) { $arguments += @("-Mutant", $mutant) }
        $output = & pwsh @arguments
    }
    if ($LASTEXITCODE -ne 0) { throw "M1F $implementation probe failed: $mutant" }
    $output | ConvertFrom-Json
}

foreach ($implementation in @("python", "powershell")) {
    $baseline = Run-Probe $implementation ""
    Assert (@($baseline.cases).Count -eq @($probes.cases).Count) "M1F $implementation probe case count drifted."
    foreach ($row in $baseline.cases) {
        $expected = @($probes.cases | Where-Object { $_.id -ceq $row.id })[0].expected
        Assert ((Canon $row) -ceq (Canon $expected)) "M1F $implementation baseline mismatch: $($row.id)"
    }
    foreach ($mutation in $probes.probe_mutations) {
        $mutated = Run-Probe $implementation ([string]$mutation.id)
        $changed = 0
        foreach ($row in $mutated.cases) {
            $expected = @($probes.cases | Where-Object { $_.id -ceq $row.id })[0].expected
            if ((Canon $row) -cne (Canon $expected)) { $changed++ }
        }
        Assert ($changed -eq [int]$probeResults.final_run.mutation_changed_case_counts.$implementation.($mutation.id)) "M1F $implementation mutation result drifted: $($mutation.id)"
        Assert ($changed -gt 0) "M1F $implementation mutation survived: $($mutation.id)"
    }
}

Assert ((Get-FileHash -Algorithm SHA256 -LiteralPath (Join-Path $root "probe-cases.json")).Hash.ToLowerInvariant() -ceq $probeResults.corpus.sha256) "M1F probe corpus hash drifted."
Assert ((Get-FileHash -Algorithm SHA256 -LiteralPath (Join-Path $root "probe.py")).Hash.ToLowerInvariant() -ceq $probeResults.implementation.python.sha256) "M1F Python probe hash drifted."
Assert ((Get-FileHash -Algorithm SHA256 -LiteralPath (Join-Path $root "probe.ps1")).Hash.ToLowerInvariant() -ceq $probeResults.implementation.powershell.sha256) "M1F PowerShell probe hash drifted."

$ids = @($cases.fixed_cases.id) + @($cases.metamorphic_relations.id) + @($holdouts.holdouts.id) + @($mutations.mutations.id) + @($certificates.hypotheses.id)
Assert (@($ids | Sort-Object -Unique).Count -eq $ids.Count) "M1F frozen identifiers must be unique across case classes."

$productionTask = Join-Path $repoRoot "tasks/M1F-001.json"
if (Test-Path -LiteralPath $productionTask -PathType Leaf) {
    $productionTaskRecord = Get-Content -Raw -LiteralPath $productionTask | ConvertFrom-Json
    # The frozen TDD run hashed a CRLF checkout. Require the exact repository
    # bytes first, then reconstruct only that historical newline convention.
    $corpusPath = Join-Path $root 'production-corpus.json'
    $bytes = [IO.File]::ReadAllBytes($corpusPath)
    Assert ([Convert]::ToHexString([Security.Cryptography.SHA256]::HashData($bytes)) -eq '3dbaa25b0fd358cc9d0dac5a8d42ae82a5a5e5bda1507f6f0a316f05b06de64d') "M1F tracked production corpus changed."
    $historical = [Text.Encoding]::UTF8.GetString($bytes).Replace("`n", "`r`n")
    $digest = [Security.Cryptography.SHA256]::HashData([Text.Encoding]::UTF8.GetBytes($historical))
    $corpusHash = "sha256:$([Convert]::ToHexString($digest).ToLowerInvariant())"
    Assert ($productionCorpus.schema -ceq "anvl-m1f-production-corpus/1" -and $productionCorpus.seed -eq 36001001) "M1F production corpus identity drifted."
    Assert (@($productionCorpus.fixed).Count -eq 48 -and @($productionCorpus.holdouts).Count -eq 8 -and @($productionCorpus.generated).Count -ge 256 -and @($productionCorpus.metamorphics).Count -eq 8) "M1F production corpus counts regressed."
    Assert ((@($productionCorpus.fixed.program.id) -join "|") -ceq (@($cases.fixed_cases.id) -join "|")) "M1F fixed production identifiers drifted."
    Assert ((@($productionCorpus.holdouts.program.id) -join "|") -ceq (@($holdouts.holdouts.id) -join "|")) "M1F holdout production identifiers drifted."
    Assert ((@($productionCorpus.metamorphics.id) -join "|") -ceq (@($cases.metamorphic_relations.id) -join "|")) "M1F metamorphic production identifiers drifted."
    Assert ($productionTdd.current_green.corpus_hash -ceq $corpusHash -and $productionTdd.current_green.three_way_disagreements -eq 0) "M1F production corpus evidence hash drifted."
    Assert ((@($productionMutations.mutants.id) -join "|") -ceq (@($mutations.mutations.id) -join "|") -and $productionMutations.baseline.killed -eq 23 -and (@($productionMutations.baseline.survived) -join "|") -ceq "U19") "M1F non-certificate mutation baseline drifted."
    Assert ($productionMutations.total_portfolio.killed -eq 24 -and $productionMutations.total_portfolio.kill_percent -eq 100 -and @($productionMutations.total_portfolio.survived).Count -eq 0) "M1F mandatory mutation portfolio has a survivor."
    Assert ((@($certificateResults.hypotheses.id) -join "|") -ceq (@($certificates.hypotheses.id) -join "|") -and (@($certificateResults.hypotheses | Where-Object { $_.decision -ceq "retain" }).id -join "|") -ceq "K04") "M1F certificate decision drifted."
    $capacityArtifact = Join-Path $root "capacity-certificate.json"
    $checkerPath = Join-Path $repoRoot "semantics/independent/m1f_certificate.py"
    Assert ($certificateResults.k04.artifact_hash -ceq "sha256:$((Get-FileHash -Algorithm SHA256 -LiteralPath $capacityArtifact).Hash.ToLowerInvariant())" -and $certificateResults.k04.artifact_bytes -eq (Get-Item -LiteralPath $capacityArtifact).Length -and $certificateResults.k04.artifact_bytes -le $certificateResults.k04.artifact_bytes_per_case_p95_limit) "M1F K04 certificate artifact budget or hash drifted."
    # These immutable bytes bind the original measurements, not today's repaired source.
    $measurementRevision = 'ec9216086f957bfa0d928dbeb66aa6242f1b96db'
    & (Join-Path $repoRoot 'tools/immutable-revision-check.ps1') -Revision $measurementRevision
    $frozenModel = Get-M1fFrozenSource $measurementRevision 'semantics/independent/m1f_model.py'
    $frozenChecker = Get-M1fFrozenSource $measurementRevision 'semantics/independent/m1f_certificate.py'
    $frozenTool = Get-M1fFrozenSource $measurementRevision 'tools/independent-semantics.ps1'
    Assert ($certificateResults.k04.checker_hash -ceq $frozenChecker.hash -and $certificateResults.k04.python_model_witness -ceq $frozenModel.hash -and $certificateResults.k04.new_dependencies -eq 0 -and $certificateResults.k04.p95_check_over_baseline_ratio -le $certificateResults.k04.p95_ratio_limit) "M1F historical K04 checker identity or budget drifted."
    function Count-Code([string]$path, [string]$commentPrefix) {
        @((Get-Content -LiteralPath $path) | Where-Object { $_.Trim() -ne "" -and -not $_.Trim().StartsWith($commentPrefix) }).Count
    }
    $modelLines = Count-Code (Join-Path $repoRoot "semantics/independent/m1f_model.py") "#"
    $testLines = (Count-Code (Join-Path $repoRoot "semantics/independent/m1f_suite.py") "#") +
        (Count-Code (Join-Path $repoRoot "semantics/independent/test_m1f_model.py") "#") +
        (Count-Code (Join-Path $repoRoot "crates/anvl-ssa/tests/m1f_adapter.rs") "//") +
        (Count-Code (Join-Path $repoRoot "crates/anvl-ssa/tests/independent_semantics.rs") "//")
    Assert ($frozenModel.lines -eq $productionTdd.model_nonblank_noncomment_lines -and $modelLines -le $productionTdd.frozen_model_line_budget) "M1F historical model accounting or current line budget drifted."
    . (Join-Path $root 'current-accounting.ps1')
    & (Join-Path $root 'current-accounting.tests.ps1')
    $currentAccounting = Assert-M1fCurrentAccounting $repoRoot (Read-Json 'current-accounting.json')
    Assert ($testLines -eq $currentAccounting.test_and_adapter_lines) "M1F current test/adapter accounting drifted."
    $checkerLines = Count-Code $checkerPath "#"
    Assert ($frozenChecker.lines -eq $certificateResults.k04.trusted_checker_nonblank_noncomment_lines -and $checkerLines -le $certificateResults.k04.trusted_checker_line_limit) "M1F historical checker accounting or current line budget drifted."
    $toolPath = Join-Path $repoRoot "tools/independent-semantics.ps1"
    $dossierPath = Join-Path $root "overlap-and-assumptions.md"
    Assert ((Test-Path -LiteralPath $toolPath -PathType Leaf) -and (Test-Path -LiteralPath $dossierPath -PathType Leaf)) "M1F aggregate tool or overlap dossier is missing."
    Assert ($productionMeasurements.result -ceq "within_all_frozen_budgets" -and
        "sha256:$($productionMeasurements.implementation.python_model.sha256)" -ceq $frozenModel.hash -and
        "sha256:$($productionMeasurements.implementation.aggregate_tool.sha256)" -ceq $frozenTool.hash -and
        $productionMeasurements.implementation.python_model.source_bytes -eq $frozenModel.bytes -and
        $productionMeasurements.implementation.aggregate_tool.source_bytes -eq $frozenTool.bytes -and
        $productionMeasurements.implementation.python_model.nonblank_noncomment_lines -eq $frozenModel.lines -and
        $productionMeasurements.implementation.test_and_adapter.nonblank_noncomment_lines -eq $currentAccounting.historical_lines -and
        $productionMeasurements.windows_model_p95_nearest_rank.seconds -le $productionMeasurements.budgets.single_host_model_seconds_p95 -and
        $productionMeasurements.windows_model_p95_nearest_rank.peak_working_set_mib -le $productionMeasurements.budgets.single_host_peak_working_set_mib -and
        $productionMeasurements.generated.valid_yield_percent -ge $productionMeasurements.budgets.generated_valid_yield_percent_minimum) "M1F historical production measurements or source bindings drifted."
    $currentMeasurements = Assert-M1fCurrentMeasurements $repoRoot (Read-Json 'current-measurements.json') $productionMeasurements.budgets $certificateResults.k04
    $python = if ($IsWindows) { 'python' } else { 'python3' }
    $summary = (& $python -B -m semantics.independent.m1f_suite --summary) | ConvertFrom-Json
    Assert ($LASTEXITCODE -eq 0 -and $summary.canonical_corpus_hash -ceq $platformConformance.canonical_summary.canonical_corpus_hash -and
        $summary.canonical_observations_hash -ceq $platformConformance.canonical_summary.canonical_observations_hash -and
        $platformConformance.result -ceq "passed" -and $platformConformance.byte_identical_between_hosts -and
        @($platformConformance.hosts).Count -eq 2 -and @($platformConformance.hosts | Where-Object { $_.exit_code -ne 0 }).Count -eq 0) "M1F canonical replay or two-host evidence drifted."
    Assert ($productionResults.status -ceq "internally_complete_external_review_deferred_to_public_release" -and
        $productionResults.comparison.exact_three_implementation_matches -eq 328 -and
        $productionResults.comparison.complete_agreement_eligible -eq 316 -and
        $productionResults.comparison.invalid_classifications_excluded_from_agreement -eq 8 -and
        $productionResults.comparison.incomplete_classifications_excluded_from_agreement -eq 4 -and
        @($productionResults.comparison.valid_three_way_disagreements).Count -eq 0 -and
        $productionResults.mutations.total_portfolio_killed -eq 24 -and
        $productionResults.metamorphic_and_reduction.seeded_reducer_probe.repeat_byte_identical) "M1F production result accounting drifted."
    Assert ($productionTaskRecord.status -ceq "complete" -and
        $externalReview.status -ceq "deferred_to_public_release" -and
        $null -eq $externalReview.reviewer -and
        $releaseTask.status -ceq "in_progress" -and
        @($releaseTask.completion_dependencies.external) -ccontains "independent_review") "M1F completion did not preserve the public-release independent-review gate."
    & $python -B -m unittest semantics.independent.test_m1f_model
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
    & cargo test --locked --offline -q -p anvl-ssa --test independent_semantics
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
}

Write-Host "M1F-001 research verified: $(@($research.sources).Count) sources, $(@($candidates.candidates).Count) candidates, $(@($cases.fixed_cases).Count) fixed cases, $(@($cases.metamorphic_relations).Count) metamorphics, $(@($holdouts.holdouts).Count) holdouts, $(@($mutations.mutations).Count) mutations, two 16-case/six-mutant probes, and owner-approved Decision 0036."
