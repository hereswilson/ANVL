param([string]$ImportUbuntuWslJson = "")

$ErrorActionPreference = "Stop"
$root = $PSScriptRoot
$measurementPath = Join-Path $root "measurements.json"

if (-not [string]::IsNullOrWhiteSpace($ImportUbuntuWslJson)) {
    if (-not (Test-Path -LiteralPath $measurementPath -PathType Leaf)) {
        throw "Run the Windows access-model measurement before importing Ubuntu/WSL data."
    }
    $measurement = Get-Content -Raw -LiteralPath $measurementPath | ConvertFrom-Json -AsHashtable
    $measurement.ubuntu_wsl_model = $ImportUbuntuWslJson | ConvertFrom-Json -AsHashtable
    $measurement | ConvertTo-Json -Depth 20 | Set-Content -LiteralPath $measurementPath -Encoding utf8NoBOM
    Write-Host "Imported Ubuntu/WSL access-model measurements."
    exit 0
}

function Hash-Text([string]$Text) {
    $bytes = [Text.Encoding]::UTF8.GetBytes($Text)
    "sha256:$([Convert]::ToHexString([Security.Cryptography.SHA256]::HashData($bytes)).ToLowerInvariant())"
}

$model = Join-Path $root "model.ps1"
$formalModel = Join-Path $root "formal-model.ps1"
$times = @()
$workingSets = @()
$hashes = @()
for ($index = 0; $index -lt 21; $index++) {
    $stopwatch = [Diagnostics.Stopwatch]::StartNew()
    $output = (& $model | Out-String).Trim()
    $stopwatch.Stop()
    $times += [Math]::Round($stopwatch.Elapsed.TotalMilliseconds, 4)
    $workingSets += [Diagnostics.Process]::GetCurrentProcess().WorkingSet64
    $hashes += Hash-Text $output
}

$formalStopwatch = [Diagnostics.Stopwatch]::StartNew()
$formalOutput = (& $formalModel | Out-String).Trim()
$formalStopwatch.Stop()
$formal = Get-Content -Raw -LiteralPath (Join-Path $root "formal-results.json") | ConvertFrom-Json
$candidates = Get-Content -Raw -LiteralPath (Join-Path $root "candidates.json") | ConvertFrom-Json
$cases = Get-Content -Raw -LiteralPath (Join-Path $root "cases.json") | ConvertFrom-Json
$results = Get-Content -Raw -LiteralPath (Join-Path $root "results.json") | ConvertFrom-Json
$selected = @($results.candidates | Where-Object id -CEQ $results.selection.candidate)[0]
$sortedTimes = @($times | Sort-Object)
$sortedMemory = @($workingSets | Sort-Object)
$deterministicHash = $hashes[0]
$ubuntu = $null
if (Test-Path -LiteralPath $measurementPath -PathType Leaf) {
    $previous = Get-Content -Raw -LiteralPath $measurementPath | ConvertFrom-Json
    $ubuntu = $previous.ubuntu_wsl_model
}

$measurement = [ordered]@{
    schema = "anvl-access-measurements/1"
    experiment_id = "access-model-001"
    model_hash = "sha256:$((Get-FileHash -Algorithm SHA256 -LiteralPath $model).Hash.ToLowerInvariant())"
    formal_model_hash = "sha256:$((Get-FileHash -Algorithm SHA256 -LiteralPath $formalModel).Hash.ToLowerInvariant())"
    platform = [ordered]@{
        os = [Environment]::OSVersion.Platform.ToString()
        architecture = [Runtime.InteropServices.RuntimeInformation]::OSArchitecture.ToString()
        powershell = $PSVersionTable.PSVersion.ToString()
    }
    samples = $times.Count
    wall_time_ms = [ordered]@{
        minimum = $sortedTimes[0]
        median = $sortedTimes[[int][Math]::Floor($sortedTimes.Count / 2)]
        maximum = $sortedTimes[-1]
    }
    process_working_set_bytes = [ordered]@{
        minimum = $sortedMemory[0]
        median = $sortedMemory[[int][Math]::Floor($sortedMemory.Count / 2)]
        maximum = $sortedMemory[-1]
    }
    deterministic_output_hash = $deterministicHash
    all_output_hashes_equal = @($hashes | Where-Object { $_ -cne $deterministicHash }).Count -eq 0
    candidate_count = @($candidates.candidates).Count
    case_count = @($cases.cases).Count
    candidate_case_rows = @($candidates.candidates).Count * @($cases.cases).Count
    selected_candidate = [string]$results.selection.candidate
    selected_state_kinds = [int]$selected.state_kinds
    selected_modeled_branches = [int]$selected.modeled_branches
    selected_maximum_private_state_bytes = [int]$selected.maximum_private_state_bytes
    formal = [ordered]@{
        one_run_wall_time_ms = [Math]::Round($formalStopwatch.Elapsed.TotalMilliseconds, 4)
        deterministic_output_hash = Hash-Text $formalOutput
        states = [int]$formal.states_reached
        transitions = [int]$formal.transitions_explored
        safety_violations = [int]$formal.safety_violations
    }
    ubuntu_wsl_model = $ubuntu
    production = $null
    interpretation = "These timings and process working-set samples characterize only the dependency-free candidate script and one bounded formal-explorer run. Production access checking does not exist before owner approval and is intentionally unmeasured here; no runtime-program or hardware-independent performance claim follows."
}
$measurement | ConvertTo-Json -Depth 20 | Set-Content -LiteralPath $measurementPath -Encoding utf8NoBOM
Write-Host "Access model measured: $($times.Count) Windows samples; median $($measurement.wall_time_ms.median) ms; formal run $($measurement.formal.one_run_wall_time_ms) ms."
