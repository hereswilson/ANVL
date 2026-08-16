[CmdletBinding()]
param()

$ErrorActionPreference = "Stop"
$experimentRoot = Split-Path -Parent $MyInvocation.MyCommand.Path
$samples = 21
$times = [Collections.Generic.List[double]]::new()
$workingSets = [Collections.Generic.List[long]]::new()
$probeHashes = [Collections.Generic.List[string]]::new()
$probe = $null

function Text-Hash([string]$Text) {
    $bytes = [Text.Encoding]::UTF8.GetBytes($Text)
    "sha256:$([Convert]::ToHexString([Security.Cryptography.SHA256]::HashData($bytes)).ToLowerInvariant())"
}

for ($i = 0; $i -lt $samples; $i++) {
    $timer = [Diagnostics.Stopwatch]::StartNew()
    $probe = & (Join-Path $experimentRoot "model.ps1") -NoWrite
    $timer.Stop()
    $times.Add($timer.Elapsed.TotalMilliseconds)
    $workingSets.Add([Diagnostics.Process]::GetCurrentProcess().WorkingSet64)
    $probeHashes.Add((Text-Hash ($probe | ConvertTo-Json -Compress -Depth 20)))
}

$sorted = @($times | Sort-Object)
$artifactNames = @("manifest.json","audit.json","research-protocol.json","candidates.json","workloads.json","holdouts.json","research.json","model.ps1","formal-model.ps1","check.ps1")
$artifactBytes = 0L
foreach ($name in $artifactNames) { $artifactBytes += (Get-Item -LiteralPath (Join-Path $experimentRoot $name)).Length }
$contextBytes = 0L
foreach ($name in @("manifest.json","audit.json","candidates.json","workloads.json","holdouts.json")) { $contextBytes += (Get-Item -LiteralPath (Join-Path $experimentRoot $name)).Length }
$results = Get-Content -Raw -LiteralPath (Join-Path $experimentRoot "results.json") | ConvertFrom-Json
$formal = Get-Content -Raw -LiteralPath (Join-Path $experimentRoot "formal-results.json") | ConvertFrom-Json
$costs = @($results.candidates.cost_proxies)
$compilerStates = $costs.compiler_state_kinds | Measure-Object -Sum -Maximum
$runtimeComponents = $costs.runtime_components | Measure-Object -Sum -Maximum
$dependencySurface = $costs.new_dependency_surface | Measure-Object -Sum -Maximum
$annotationBytes = $costs.annotation_bytes_per_representative_boundary | Measure-Object -Sum -Maximum
$explanationBytes = $costs.explanation_bytes_per_representative_boundary | Measure-Object -Sum -Maximum
$explanationFacts = $costs.explanation_fact_kinds | Measure-Object -Sum -Maximum
$uniqueProbeHashes = @($probeHashes | Sort-Object -Unique)

$result = [ordered]@{
    schema = "anvl-memory-measurements/1"
    experiment_id = "memory-model-001"
    measured_on = "2026-08-15"
    samples = $samples
    wall_time_ms = [ordered]@{ minimum=[Math]::Round($sorted[0],4); median=[Math]::Round($sorted[[int][Math]::Floor($samples/2)],4); maximum=[Math]::Round($sorted[-1],4) }
    process_working_set_bytes = [ordered]@{ minimum=($workingSets | Measure-Object -Minimum).Minimum; maximum=($workingSets | Measure-Object -Maximum).Maximum; note="PowerShell host working set, not retained candidate-model state" }
    evaluated_rows = [ordered]@{ candidates=$probe.candidate_count; workload_candidate_pairs=$probe.workload_rows; mutations=$probe.mutation_count }
    operation_proxies = $probe.operation_proxies
    bounded_state = [ordered]@{
        traces_explored = $formal.traces_explored
        maximum_reachable_states = $formal.maximum_reachable_states
        mechanism_count = @($formal.mechanism_results).Count
        note = "Finite abstract states and transition attempts, not live production heap objects or unbounded proof"
    }
    burden_proxies = [ordered]@{
        annotation_utf8_bytes = [ordered]@{ total=$annotationBytes.Sum; maximum=$annotationBytes.Maximum }
        explanation_utf8_bytes = [ordered]@{ total=$explanationBytes.Sum; maximum=$explanationBytes.Maximum }
        explanation_fact_kinds = [ordered]@{ total=$explanationFacts.Sum; maximum=$explanationFacts.Maximum }
        note = "Exact UTF-8 bytes of the frozen representative annotation and risk-explanation strings, not a human or agent productivity measurement"
    }
    complexity_proxies = [ordered]@{
        compiler_state_kinds = [ordered]@{ total=$compilerStates.Sum; maximum=$compilerStates.Maximum }
        runtime_components = [ordered]@{ total=$runtimeComponents.Sum; maximum=$runtimeComponents.Maximum }
        new_dependency_surface = [ordered]@{ total=$dependencySurface.Sum; maximum=$dependencySurface.Maximum }
        model_script_lines = @(Get-Content -LiteralPath (Join-Path $experimentRoot "model.ps1")).Count
        formal_script_lines = @(Get-Content -LiteralPath (Join-Path $experimentRoot "formal-model.ps1")).Count
        checker_script_lines = @(Get-Content -LiteralPath (Join-Path $experimentRoot "check.ps1")).Count
    }
    deterministic_probe_replay = [ordered]@{
        samples = $probeHashes.Count
        unique_hashes = $uniqueProbeHashes.Count
        replay_hash = $uniqueProbeHashes[0]
    }
    artifact_bytes = $artifactBytes
    frozen_agent_context_bytes = $contextBytes
    agent_context_proxy = [ordered]@{
        frozen_utf8_bytes = $contextBytes
        rough_four_utf8_bytes_per_token = [Math]::Ceiling($contextBytes / 4.0)
        note = "Bytes are exact; the token figure is a deliberately rough provider-independent planning proxy, not tokenizer output or task performance"
    }
    claim_scope = "model_and_script_only_not_production_performance"
    limitations = @("Wall time includes PowerShell startup, JSON parsing, and object construction.","Working set is the shared PowerShell process and cannot isolate the model's retained heap.","Operation weights compare declared architecture work only and are not CPU instructions, allocations, energy, binary size, or runtime pauses.","Annotation, explanation, context, state-kind, component, line, and token figures are transparent architecture proxies and do not establish comprehension, implementation effort, or optimized behavior.")
}
[IO.File]::WriteAllText((Join-Path $experimentRoot "measurements.json"), (($result | ConvertTo-Json -Depth 20) + [Environment]::NewLine), [Text.UTF8Encoding]::new($false))
Write-Host "Memory model measured: $samples samples, median $($result.wall_time_ms.median) ms, $($probe.workload_rows) candidate/workload rows."
