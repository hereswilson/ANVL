$ErrorActionPreference = "Stop"
$root = $PSScriptRoot
$repoRoot = Split-Path -Parent (Split-Path -Parent $root)

function Assert([bool]$Condition, [string]$Message) {
    if (-not $Condition) { throw $Message }
}

function Read-Json([string]$Name) {
    $path = Join-Path $root $Name
    Assert (Test-Path -LiteralPath $path -PathType Leaf) "Missing M1E-004 artifact: $Name"
    Get-Content -Raw -LiteralPath $path | ConvertFrom-Json
}

function File-Hash([string]$Name) {
    "sha256:$((Get-FileHash -Algorithm SHA256 -LiteralPath (Join-Path $root $Name)).Hash.ToLowerInvariant())"
}

function Text-Hash([string]$Text) {
    $normalized = $Text.Replace("`r`n", "`n")
    "sha256:$([Convert]::ToHexString([Security.Cryptography.SHA256]::HashData([Text.Encoding]::UTF8.GetBytes($normalized))).ToLowerInvariant())"
}

function Git-File-Hash([string]$Revision, [string]$Name) {
    $start = [Diagnostics.ProcessStartInfo]::new()
    $start.FileName = "git"
    $start.WorkingDirectory = $repoRoot
    $start.UseShellExecute = $false
    $start.RedirectStandardOutput = $true
    $start.RedirectStandardError = $true
    [void]$start.ArgumentList.Add("show")
    [void]$start.ArgumentList.Add("$Revision`:$Name")

    $process = [Diagnostics.Process]::Start($start)
    $bytes = [IO.MemoryStream]::new()
    $process.StandardOutput.BaseStream.CopyTo($bytes)
    $errorText = $process.StandardError.ReadToEnd()
    $process.WaitForExit()
    Assert ($process.ExitCode -eq 0) "Cannot read frozen scoring file from $Revision`: $Name ($errorText)"
    "sha256:$([Convert]::ToHexString([Security.Cryptography.SHA256]::HashData($bytes.ToArray())).ToLowerInvariant())"
}

$manifest = Read-Json "manifest.json"
$audit = Read-Json "audit.json"
$protocol = Read-Json "research-protocol.json"
$research = Read-Json "research.json"
$conditions = Read-Json "conditions.json"
$families = Read-Json "task-families.json"
$corpus = Read-Json "task-corpus.json"
$oracles = Read-Json "oracle-plan.json"
$analysis = Read-Json "analysis-plan.json"
$analysisClarification = Read-Json "analysis-clarification.json"
$reviewRubric = Read-Json "review-rubric.json"
$metadata = Read-Json "preregistration-metadata.json"
$owner = Read-Json "owner-review.json"
$results = Read-Json "results.json"
$runnerTdd = Read-Json "runner-tdd.json"
$analysisTdd = Read-Json "analysis-tdd.json"
$launcherTdd = Read-Json "codex-launcher-tdd.json"
$mcpTdd = Read-Json "codex-mcp-tdd.json"
$calibration = Read-Json "calibration-summary.json"
$executionAmendment = Read-Json "execution-amendment-002.json"
$scoringFreeze = Read-Json "scoring-freeze.json"
$hardeningResearch = Read-Json "hardening-research.json"
$hardeningTdd = Read-Json "pre-scoring-hardening-tdd.json"
$batchControllerTdd = Read-Json "batch-controller-tdd.json"
$scoredAnalysisTdd = Read-Json "scored-analysis-tdd.json"
$postCompletionReplay = Read-Json "post-completion-replay-policy.json"
$platform = Read-Json "platform-conformance.json"
$task = Get-Content -Raw -LiteralPath (Join-Path $repoRoot "tasks/M1E-004.json") | ConvertFrom-Json
$evidence = Get-Content -Raw -LiteralPath (Join-Path $repoRoot "evidence/agent/M1E-004.json") | ConvertFrom-Json
$scoredRoot = Join-Path $root "scored/codex-cli-0.151.0-alpha.7.2/gpt-5.6-luna-low"
$scoredBatch = Join-Path $scoredRoot "batch-v2"
$scoredOutputs = Join-Path $scoredRoot "outputs"
$missingCellsPath = Join-Path $scoredRoot "missing-cells.json"
$scoredResultsPath = Join-Path $scoredRoot "scored-results.json"
$batchSealPath = Join-Path $scoredBatch "batch-complete.json"
$scoredResults = Get-Content -Raw -LiteralPath $scoredResultsPath | ConvertFrom-Json
$batchSeal = Get-Content -Raw -LiteralPath $batchSealPath | ConvertFrom-Json

Assert ($manifest.schema -ceq "anvl-experiment/0.4.1" -and $manifest.experiment_id -ceq "agent-usability-001" -and $manifest.human_gate -ceq "required") "Manifest identity or owner gate changed."
Assert (@($manifest.hard_constraints).Count -eq 20 -and @($manifest.candidates).Count -eq 4) "Manifest constraints or conditions changed."
Assert ($task.id -ceq "M1E-004") "M1E-004 task identity changed."
Assert ($metadata.status -ceq "protocol_research_exact_generation_oracles_analysis_and_owner_packet_frozen_before_scoring" -and -not $metadata.scoring_started) "Preregistration timing changed."
Assert ($metadata.freeze_revision -eq 4 -and
    $metadata.preapproval_revision_2_reason -match "19.0" -and
    $metadata.preapproval_revision_2_reason -match "No task meaning" -and
    $metadata.preapproval_revision_3_reason -match "review rubric" -and
    $metadata.preapproval_revision_3_reason -match "No task" -and
    $metadata.postapproval_revision_4_reason -match "Execution Amendment 002" -and
    $metadata.postapproval_revision_4_reason -match "No task") "Pre-scoring freeze revisions are not disclosed."
Assert ($metadata.author_contamination.Length -gt 180 -and @($metadata.owner_variables).Count -eq 8 -and $metadata.approval_required) "Owner or contamination boundary is incomplete."

foreach ($name in $metadata.frozen_files) {
    Assert ($metadata.frozen_hashes.$name -ceq (File-Hash $name)) "Frozen input changed: $name"
}

Assert (@($audit.conflicts_resolved).Count -eq 6 -and @($audit.implementation_gaps).Count -eq 6) "Authority audit changed."
Assert (@($protocol.coverage_strata).Count -eq 11 -and @($protocol.hypotheses).Count -eq 6) "Research protocol coverage changed."
Assert (@($research.sources).Count -ge [int]$protocol.source_policy.minimum_sources) "Research source minimum not met."
$external = @($research.sources | Where-Object { $_.locator -match '^https://' })
$mechanized = @($research.sources | Where-Object { $_.kind -in @("research_paper", "official_research", "local_mechanized") })
$contrary = @($research.sources | Where-Object contrary)
Assert ($external.Count -ge [int]$protocol.source_policy.minimum_external_primary_or_official) "External primary/official source minimum not met."
Assert ($mechanized.Count -ge [int]$protocol.source_policy.minimum_research_or_mechanized) "Research/mechanized source minimum not met."
Assert ($contrary.Count -ge [int]$protocol.source_policy.minimum_contrary_findings) "Contrary source minimum not met."
$sourceIds = [Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)
foreach ($source in $research.sources) {
    Assert ($sourceIds.Add([string]$source.id)) "Duplicate research source: $($source.id)"
    foreach ($field in @("title", "locator", "pin", "finding", "caution")) {
        Assert (-not [string]::IsNullOrWhiteSpace([string]$source.$field)) "Source $($source.id) lacks $field."
    }
    Assert (@($source.strata).Count -gt 0) "Source $($source.id) lacks coverage strata."
}
foreach ($stratum in $protocol.coverage_strata) {
    Assert (@($research.sources | Where-Object { $_.strata -contains $stratum }).Count -ge 2) "Under-covered research stratum: $stratum"
}

Assert (@($conditions.conditions).Count -eq 4 -and $conditions.coverage.total -match '240' -and
    $conditions.shared.budgets.model_input_tokens -eq 128000 -and
    $conditions.shared.budgets.model_output_tokens -eq 4000 -and
    $conditions.shared.budgets.tool_calls -eq 40 -and
    $conditions.shared.budgets.compiler_invocations -eq 20 -and
    $conditions.shared.budgets.wall_seconds -eq 300 -and
    $conditions.shared.budgets.cpu_seconds -eq 180 -and
    $conditions.shared.budgets.peak_working_set_mib -eq 1024) "Condition or rollout boundary changed."
Assert (@($families.strata).Count -eq 5 -and @($families.strata.families).Count -eq 20 -and @($families.variants).Count -eq 5) "Task-family design changed."
Assert ($corpus.count -eq 100 -and @($corpus.instances).Count -eq 100) "Task corpus must contain 100 identities."
$taskIds = [Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)
foreach ($instance in $corpus.instances) {
    Assert ($taskIds.Add([string]$instance.id)) "Duplicate task id: $($instance.id)"
}
foreach ($stratum in $families.strata.id) {
    Assert (@($corpus.instances | Where-Object stratum -CEQ $stratum).Count -eq 20) "Unbalanced task stratum: $stratum"
}
Assert (@($oracles.oracle_layers).Count -eq 6 -and $oracles.task_audit.mutation_minimum -eq 3) "Oracle layers or mutation floor changed."
Assert ($analysis.primary.outcome -match 'secure_success' -and $analysis.primary.multiplicity -match 'One confirmatory') "Primary analysis changed."
Assert (@($reviewRubric.dimensions).Count -eq 5 -and
    @($reviewRubric.counts).Count -eq 5 -and
    $reviewRubric.decision.not_correctness_authority -and
    $reviewRubric.availability_rule -match "never substitute") "Review rubric is incomplete or has become correctness authority."

$validationA = (& (Join-Path $root "harness.ps1") -Mode Validate | Out-String)
$validationB = (& (Join-Path $root "harness.ps1") -Mode Validate | Out-String)
Assert ($validationA.Replace("`r`n", "`n") -ceq $validationB.Replace("`r`n", "`n")) "Harness validation is nondeterministic."
$validation = $validationA | ConvertFrom-Json
Assert ($validation.tasks -eq 100 -and $validation.primary_cells -eq 200 -and $validation.ablation_cells -eq 40 -and $validation.total_cells -eq 240 -and -not $validation.scored) "Harness validation counts changed."
$generatedCorpus = (& (Join-Path $root "harness.ps1") -Mode Corpus | Out-String)
$generatedSchedule = (& (Join-Path $root "harness.ps1") -Mode Schedule | Out-String)
Assert ((Text-Hash $generatedCorpus) -ceq $metadata.generated_artifacts.corpus_stdout_hash) "Generated corpus changed."
Assert ((Text-Hash $generatedSchedule) -ceq $metadata.generated_artifacts.schedule_stdout_hash) "Generated schedule changed."

$currentScorer = Join-Path $repoRoot "target/debug/anvl.exe"
$currentScorerMatchesFreeze = Test-Path -LiteralPath $currentScorer -PathType Leaf
if ($currentScorerMatchesFreeze) {
    $currentScorerMatchesFreeze = "sha256:$((Get-FileHash -Algorithm SHA256 -LiteralPath $currentScorer).Hash.ToLowerInvariant())" -ceq
        $scoringFreeze.platform_binaries.windows_hidden_oracle.sha256
}
if ($currentScorerMatchesFreeze) {
    $pilot = (& (Join-Path $root "oracle-pilot.ps1") | Out-String) | ConvertFrom-Json
    Assert (-not $pilot.scored -and $pilot.source_change_gold_validated -eq 65 -and $pilot.seeded_source_mutations_killed -eq 195 -and $pilot.structured_answer_tasks -eq 20 -and $pilot.abstention_tasks -eq 15 -and -not $pilot.dependency_change) "Unscored oracle pilot failed."
}
else {
    Assert ($postCompletionReplay.status -ceq "historical_scoring_bundle_immutable" -and
        $results.pre_scoring_validation.source_change_gold_validated -eq 65 -and
        $results.pre_scoring_validation.seeded_source_mutations_killed -eq 195 -and
        $results.pre_scoring_validation.structured_answer_tasks -eq 20 -and
        $results.pre_scoring_validation.required_abstention_tasks -eq 15 -and
        -not $results.pre_scoring_validation.dependency_change) "Recorded unscored oracle-pilot evidence is incomplete after scorer drift."
    Write-Host "M1E-004 frozen oracle pilot is preserved but not replayed against a later compiler binary."
}

Assert ($results.scored -and $results.status -ceq "scored_complete_with_preregistered_missingness" -and
    $results.scores.accounting.expected -eq 240 -and $results.scores.accounting.completed -eq 239 -and
    $results.scores.accounting.missing -eq 1 -and $results.scores.accounting.pending -eq 0 -and
    $results.scores.primary.recommendation -ceq "retain_C0" -and -not $results.scores.transaction_value_attributable) "Scored result summary is missing, incomplete, or overclaimed."
Assert ($scoredResults.schema -ceq "anvl-agent-usability-scored-results/1" -and $scoredResults.scored -and
    $scoredResults.accounting.expected -eq 240 -and $scoredResults.accounting.completed -eq 239 -and
    $scoredResults.accounting.missing -eq 1 -and $scoredResults.accounting.pending -eq 0 -and
    $scoredResults.primary.empirical_counts.minus_one -eq 0 -and $scoredResults.primary.empirical_counts.zero -eq 98 -and
    $scoredResults.primary.empirical_counts.plus_one -eq 2 -and $scoredResults.primary.recommendation -ceq "retain_C0" -and
    -not $scoredResults.secondary.S02_transaction_value_attributable -and
    ($scoredResults.treatment_adherence | Where-Object id -ceq "C2").minimum_depth_observed -eq 0) "Canonical scored result changed or exceeds the evidence."
Assert ($batchSeal.schema -ceq "anvl-agent-usability-batch-complete/2" -and $batchSeal.expected_cells -eq 240 -and
    $batchSeal.completed_cells -eq 239 -and $batchSeal.missing_cells -eq 1 -and @($batchSeal.cells).Count -eq 239 -and
    @($batchSeal.missing).Count -eq 1) "Scored batch seal is incomplete."
Assert ($platform.status -ceq "windows_scored_artifact_and_locked_offline_ubuntu_wsl_pre_scoring_hardening_reproduced" -and
    $platform.corpus_stdout_hash -ceq $metadata.generated_artifacts.corpus_stdout_hash -and
    $platform.ubuntu_wsl.network -ceq "locked_offline" -and
    $platform.windows.source_change_gold_validated -eq 65 -and
    $platform.ubuntu_wsl.source_change_gold_validated -eq 65 -and
    $platform.windows.seeded_source_mutations_killed -eq 195 -and
    $platform.ubuntu_wsl.seeded_source_mutations_killed -eq 195 -and
    $platform.windows.process_tree_enforcement -ceq "windows_job_object_process_tree" -and
    $platform.ubuntu_wsl.network -ceq "locked_offline" -and
    [string]$platform.ubuntu_wsl.hardening_output_hash -cmatch '^sha256:[0-9a-f]{64}$' -and
    $platform.exact_analysis_reproduction.status -ceq "byte_identical_across_powershell_independent_python_and_ubuntu_wsl" -and
    $platform.exact_analysis_reproduction.canonical_output_hash -ceq "sha256:c86d6a5a21a2dfcbe393dc779687c9358753395c2999e0492eef85edc95657f4" -and
    $platform.exact_analysis_reproduction.seed -ceq "not_applicable_exact_enumeration" -and
    $platform.exact_analysis_reproduction.monte_carlo_replicates -eq 0 -and
    $platform.scored_artifact_identity.host -ceq "windows" -and
    $platform.scored_artifact_identity.accounting.completed -eq 239 -and
    $platform.scored_artifact_identity.accounting.missing -eq 1 -and
    $platform.scored_artifact_identity.linux_scored_reproduction -ceq "not_claimed_windows_participant_host_enforcement_only" -and
    $platform.scored_artifact_identity.scored_results_file_hash -ceq ("sha256:$((Get-FileHash -Algorithm SHA256 -LiteralPath $scoredResultsPath).Hash.ToLowerInvariant())")) "Platform reproduction or scored identity is incomplete or overclaimed."
Assert ($evidence.results.schema_valid) "Evidence schema status is stale."
Assert ($owner.proposal_hash -ceq (File-Hash "proposal.md") -and $owner.review_packet_hash -ceq (File-Hash "review-packet.md")) "Owner packet hash changed."

$decision = Join-Path $repoRoot "spec/decisions/0035-causal-agent-benchmark.md"
if ($owner.approval -ceq "pending") {
    Assert (-not (Test-Path -LiteralPath $decision)) "Decision 0035 exists before owner approval."
    Assert ($null -eq $owner.reviewed_on) "Pending owner review has a date."
    Assert ($task.status -ceq "blocked_on_owner_decision" -and
        $task.development.strategy -ceq "validation_first" -and
        -not $task.development.behavior_change) "Pre-approval task state changed."
    Assert ($results.status -ceq "preregistered_owner_gate_unscored" -and
        $evidence.review.status -ceq "pending_owner_decision_0035") "Pre-approval evidence state changed."
    $scoredRejected = $false
    try { & (Join-Path $root "harness.ps1") -Mode Scored *> $null } catch { $scoredRejected = $_.Exception.Message -match "forbidden before owner approval" }
    Assert $scoredRejected "Pre-approval scored execution did not fail closed."
}
else {
    Assert ($owner.approval -ceq "approved" -and $owner.reviewer -ceq "hereswilson" -and $owner.reviewed_on -ceq "2026-08-20") "Unknown owner disposition."
    Assert (Test-Path -LiteralPath $decision -PathType Leaf) "Approved Decision 0035 is missing."
    $decisionText = Get-Content -Raw -LiteralPath $decision
    Assert ($decisionText -match "Status: accepted" -and
        $decisionText -match 'Repository owner `hereswilson` approved this decision on 2026-08-20' -and
        $decisionText -match 'approved this pre-scoring amendment on\s+2026-08-21' -and
        $decisionText -match 'approved this pre-scoring amendment on\s+2026-09-01') "Decision 0035 does not record exact owner authority."
    Assert ($task.status -ceq "complete" -and
        $task.development.strategy -ceq "tdd" -and
        $task.development.behavior_change) "Approved task is not complete in its post-approval TDD state."
    Assert ($results.status -ceq "scored_complete_with_preregistered_missingness" -and
        $evidence.review.status -ceq "approved_execution_completed_with_preregistered_missingness") "Completed result or evidence state is stale."
    Assert ($executionAmendment.status -ceq "approved_pre_scoring" -and
        $executionAmendment.approval.status -ceq "approved" -and
        $executionAmendment.approval.reviewer -ceq "hereswilson" -and
        $executionAmendment.approval.reviewed_on -ceq "2026-09-01" -and
        $executionAmendment.proposed_changes[0].from -eq 12000 -and
        $executionAmendment.proposed_changes[0].to -eq 128000 -and
        @($executionAmendment.unchanged).Count -eq 8 -and
        @($executionAmendment.completed_pre_scoring_work).Count -eq 7 -and
        @($executionAmendment.pre_scoring_work_still_required).Count -eq 0) "Execution Amendment 002 is missing, approved prematurely, or incomplete."
    Assert ($scoringFreeze.schema -ceq "anvl-agent-usability-scoring-freeze/1" -and
        $scoringFreeze.status -ceq "ready_unscored" -and -not $scoringFreeze.scored -and
        $scoringFreeze.freeze_revision -eq 2 -and $scoringFreeze.revision_reason -match "BatchPrepare" -and
        $scoringFreeze.authority.owner -ceq "hereswilson" -and
        $scoringFreeze.neutral_prompt.one_template_for_all_conditions -and
        -not $scoringFreeze.neutral_prompt.treatment_recommendations -and
        @($scoringFreeze.tool_facade.C0).Count -eq 2 -and
        @($scoringFreeze.tool_facade.C1).Count -eq 5 -and
        @($scoringFreeze.tool_facade.C2).Count -eq 10 -and
        @($scoringFreeze.tool_facade.C3).Count -eq 0) "Scoring freeze identity, prompt neutrality, or tool facade is incomplete."
    foreach ($property in $scoringFreeze.files.PSObject.Properties) {
        $frozenPath = Join-Path $repoRoot $property.Name
        $actualHash = if (Test-Path -LiteralPath $frozenPath -PathType Leaf) {
            "sha256:$((Get-FileHash -Algorithm SHA256 -LiteralPath $frozenPath).Hash.ToLowerInvariant())"
        }
        else {
            $null
        }
        if ($actualHash -cne [string]$property.Value) {
            $historicalHash = Git-File-Hash $postCompletionReplay.historical_repository_revision $property.Name
            Assert ($historicalHash -ceq [string]$property.Value) "Frozen scoring file changed in the historical completion revision: $($property.Name)"
        }
    }
    Assert ($hardeningResearch.schema -ceq "anvl-agent-usability-hardening-research/1" -and
        @($hardeningResearch.sources).Count -eq 3 -and
        $hardeningResearch.decision.windows_mechanism -ceq "job_object" -and
        $hardeningResearch.decision.failure_policy -match "abort") "Process-tree hardening research is incomplete."
    Assert (@($hardeningTdd.red).Count -eq 3 -and @($hardeningTdd.green).Count -eq 3 -and
        @($hardeningTdd.red | Where-Object exit_code -eq 1).Count -eq 3 -and
        @($hardeningTdd.green | Where-Object exit_code -eq 0).Count -eq 3 -and
        @($hardeningTdd.coverage).Count -eq 10) "Pre-scoring hardening TDD evidence is incomplete."
    Assert ($batchControllerTdd.red.exit_code -eq 1 -and $batchControllerTdd.green.exit_code -eq 0 -and
        $batchControllerTdd.safe_default_change.red.exit_code -eq 1 -and
        $batchControllerTdd.safe_default_change.green.exit_code -eq 0 -and
        $batchControllerTdd.safe_default_change.rationale -match "Twelve cells" -and
        $batchControllerTdd.missing_cell_continuation.red.exit_code -eq 1 -and
        $batchControllerTdd.missing_cell_continuation.green.exit_code -eq 0 -and
        @($batchControllerTdd.coverage).Count -eq 11 -and @($batchControllerTdd.dependencies_added).Count -eq 0) "Batch-controller TDD evidence is incomplete."
    Assert ($scoredAnalysisTdd.initial_analysis.red.exit_code -eq 1 -and $scoredAnalysisTdd.initial_analysis.green.exit_code -eq 0 -and
        $scoredAnalysisTdd.treatment_adherence_change.red.exit_code -eq 1 -and $scoredAnalysisTdd.treatment_adherence_change.green.exit_code -eq 0 -and
        $scoredAnalysisTdd.production.canonical_stdout_hash -ceq "sha256:70c70d2597bafc7c44b7fe44ed5f28d6b15ba2ac6b55748ce0fdc4aac768b45d" -and
        @($scoredAnalysisTdd.coverage).Count -eq 7 -and @($scoredAnalysisTdd.dependencies_added).Count -eq 0) "Scored-analysis TDD evidence is incomplete."
    Assert ($calibration.status -ceq "unscored_pre_amendment_calibration_complete" -and
        -not $calibration.scored -and @($calibration.runs).Count -eq 9 -and
        $calibration.recommendation.reported_model_input_tokens_per_rollout -eq 128000 -and
        @($calibration.runs | Where-Object { $_.adapter -ceq "complete_candidate_v2" -and $_.status -ceq "complete_over_old_budget" }).Count -eq 2) "No-key calibration evidence is incomplete or overclaimed."
    Assert ($analysisClarification.status -ceq "approved_pre_scoring_amendment" -and
        $analysisClarification.approval.status -ceq "approved" -and
        $analysisClarification.approval.reviewer -ceq "hereswilson" -and
        $analysisClarification.approval.reviewed_on -ceq "2026-08-21" -and
        $analysisClarification.options[0].id -ceq "exact_discrete_task_bootstrap" -and
        $analysisClarification.options[0].recommended -and
        $analysisClarification.timing -match "before any participant rollout or score") "Pre-scoring analysis clarification is missing or stale."
    $ownerEvidence = @($evidence.external_validations | Where-Object {
        $_.class -ceq "owner_decision" -and $_.status -ceq "satisfied" -and
        $_.attested_by -ceq "hereswilson" -and $_.artifact -ceq "spec/decisions/0035-causal-agent-benchmark.md"
    })
    Assert ($ownerEvidence.Count -eq 1) "Owner approval evidence is missing or ambiguous."
    $scoredRejected = $false
    try { & (Join-Path $root "harness.ps1") -Mode Scored *> $null } catch { $scoredRejected = $_.Exception.Message -match "intentionally not implemented before fail-first post-approval TDD" }
    Assert $scoredRejected "Direct unbound harness scoring did not remain fail-closed."
    Assert ($runnerTdd.red.exit_code -eq 1 -and $runnerTdd.green.exit_code -eq 0 -and @($runnerTdd.coverage).Count -eq 10) "Runner TDD evidence is incomplete."
    Assert ($analysisTdd.red.exit_code -eq 1 -and $analysisTdd.green.exit_code -eq 0 -and @($analysisTdd.coverage).Count -eq 6) "Exact-analysis TDD evidence is incomplete."
    Assert ($launcherTdd.red.exit_code -eq 1 -and $launcherTdd.green.exit_code -eq 0 -and @($launcherTdd.coverage).Count -eq 10) "Codex launcher TDD evidence is incomplete."
    Assert ($mcpTdd.red.exit_code -eq 1 -and $mcpTdd.green.exit_code -eq 0 -and @($mcpTdd.coverage).Count -eq 10 -and @($mcpTdd.dependencies_added).Count -eq 0) "Codex MCP TDD evidence is incomplete."
    Assert ($postCompletionReplay.schema -ceq "anvl-agent-usability-post-completion-replay-policy/1" -and
        $postCompletionReplay.status -ceq "historical_scoring_bundle_immutable" -and
        [string]$postCompletionReplay.historical_repository_revision -cmatch '^[0-9a-f]{40}$' -and
        $postCompletionReplay.frozen_scoring_freeze_hash -ceq (File-Hash "scoring-freeze.json") -and
        $postCompletionReplay.frozen_windows_scorer_hash -ceq $scoringFreeze.platform_binaries.windows_hidden_oracle.sha256 -and
        @($postCompletionReplay.claims).Count -eq 4) "Post-completion scorer replay policy is incomplete or stale."
    if ($currentScorerMatchesFreeze) {
        & (Join-Path $root "runner-tests.ps1")
        Assert ($LASTEXITCODE -eq 0) "Post-approval runner tests failed."
    }
    else {
        Assert ($results.status -ceq "scored_complete_with_preregistered_missingness") "Live scorer fixtures may be skipped only after scored completion."
        $global:LASTEXITCODE = 0
        Write-Host "M1E-004 frozen scorer differs from the current compiler; immutable scored evidence is validated without rebinding or rescoring."
    }
    & (Join-Path $root "exact-bootstrap-tests.ps1")
    Assert ($LASTEXITCODE -eq 0) "Exact bootstrap tests failed."
    if ($currentScorerMatchesFreeze) {
        & (Join-Path $root "codex-launcher-tests.ps1")
        Assert ($LASTEXITCODE -eq 0) "Codex launcher tests failed."
    }
    else {
        $global:LASTEXITCODE = 0
        Write-Host "M1E-004 frozen launcher fixtures are preserved but not replayed against a later compiler binary."
    }
    if ($currentScorerMatchesFreeze) {
        & (Join-Path $root "codex-mcp-tests.ps1")
    } else {
        # Decision 0045 changes live envelopes; preserve the old test with its captured profile.
        & (Join-Path $repoRoot "experiments/recovery-closure-001/adapter-current-tests.ps1")
    }
    Assert ($LASTEXITCODE -eq 0) "Codex MCP tests failed."
    if ($currentScorerMatchesFreeze) {
        & (Join-Path $root "batch-controller-tests.ps1")
        Assert ($LASTEXITCODE -eq 0) "Batch controller tests failed."
    }
    else {
        $global:LASTEXITCODE = 0
        Write-Host "M1E-004 frozen batch-controller fixtures are preserved but not replayed against a later compiler binary."
    }
    & (Join-Path $root "scored-analysis-tests.ps1")
    Assert ($LASTEXITCODE -eq 0) "Scored analysis tests failed."
    Assert ($currentScorerMatchesFreeze -or $postCompletionReplay.status -ceq "historical_scoring_bundle_immutable") "Current scorer drift lacks a post-completion preservation policy."
    # The frozen launcher checks its host before checking the execution switch.
    $rejection = if ($IsWindows) {
        'Score mode requires the explicit -ExecuteScoredRollout switch.'
    } else {
        'The Codex scored host requires Windows Job Object enforcement.'
    }
    $launcherError = $null
    try { & (Join-Path $root "codex-launcher.ps1") -Mode Score -TaskId DR01-V1 -Condition C0 -Model fixture -OutputPath (Join-Path $root "forbidden-score") *> $null }
    catch { $launcherError = $_.Exception.Message }
    Assert ($launcherError -ceq $rejection) "Expected Score mode rejection: $rejection Got: $launcherError"
    $exactAnalysis = (& (Join-Path $root "exact-bootstrap.ps1") -Minus 20 -Zero 60 -Plus 20 | Out-String)
    Assert ((Text-Hash $exactAnalysis) -ceq $platform.exact_analysis_reproduction.canonical_output_hash) "Exact bootstrap canonical bytes changed."
    Assert (Test-Path -LiteralPath (Join-Path $root "linux-exact-bootstrap.py") -PathType Leaf) "Independent exact-bootstrap implementation is missing."
    $scoredAnalysisA = [string](& (Join-Path $root "scored-analysis.ps1") -BatchPath $scoredBatch -MissingCellsPath $missingCellsPath -ExecutionOutputPath $scoredOutputs)
    $scoredAnalysisB = [string](& (Join-Path $root "scored-analysis.ps1") -BatchPath $scoredBatch -MissingCellsPath $missingCellsPath -ExecutionOutputPath $scoredOutputs)
    Assert ($scoredAnalysisA -ceq $scoredAnalysisB) "Production scored analysis is not byte-deterministic."
    Assert ((Text-Hash $scoredAnalysisA) -ceq $scoredAnalysisTdd.production.canonical_stdout_hash) "Production scored analysis bytes changed."
    Assert (("sha256:$((Get-FileHash -Algorithm SHA256 -LiteralPath $scoredResultsPath).Hash.ToLowerInvariant())") -ceq $scoredAnalysisTdd.production.result_file_hash) "Published scored-results file changed."
}

Write-Host "M1E-004 verified: 100 tasks, 46 sources, 65 gold validations, 195 killed mutations, and 240 scheduled cells accounted as 239 scored plus one preregistered missing cell; owner status $($owner.approval), recommendation=$($results.scores.primary.recommendation)."
exit 0
