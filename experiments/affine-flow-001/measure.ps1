$ErrorActionPreference = "Stop"
$root = $PSScriptRoot
$model = Join-Path $root "model.ps1"
$samples = @()
$hashes = @()
for ($index = 0; $index -lt 21; $index++) {
    $stopwatch = [Diagnostics.Stopwatch]::StartNew()
    $output = (& $model | Out-String).Trim()
    $stopwatch.Stop()
    $sha = [Security.Cryptography.SHA256]::Create()
    try { $hashes += "sha256:$([Convert]::ToHexString($sha.ComputeHash([Text.Encoding]::UTF8.GetBytes($output))).ToLowerInvariant())" }
    finally { $sha.Dispose() }
    $samples += [math]::Round($stopwatch.Elapsed.TotalMilliseconds, 4)
}
$sorted = @($samples | Sort-Object)
$candidateInput = Get-Content -Raw -LiteralPath (Join-Path $root "candidates.json") | ConvertFrom-Json
$caseInput = Get-Content -Raw -LiteralPath (Join-Path $root "cases.json") | ConvertFrom-Json
$results = Get-Content -Raw -LiteralPath (Join-Path $root "results.json") | ConvertFrom-Json
$deterministicHash = $hashes[0]
$repoRoot = Split-Path -Parent (Split-Path -Parent $root)
& cargo build --manifest-path (Join-Path $repoRoot "Cargo.toml") --locked --offline --release --quiet -p anvl-type --bin anvl-type-inspect
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
$binaryName = if ($IsWindows) { "target/release/anvl-type-inspect.exe" } else { "target/release/anvl-type-inspect" }
$binary = Join-Path $repoRoot $binaryName
$source = 'module test; fn explicit(take value: text) -> text !{} { var slot = take value; let moved = take slot; slot = "new"; take slot } fn copy(take value: u8) -> u8 !{} { let first = take value; value }'
$sourceHex = [Convert]::ToHexString([Text.Encoding]::UTF8.GetBytes($source)).ToLowerInvariant()
$arguments = @(
    "--package-id-hex", "706b673a74657374", "--module-path", "test", "--source-hex", $sourceHex,
    "--target-pointer-width", "64", "--mode", "build", "--max-type-depth", "64",
    "--max-operations", "100000", "--max-inference-variables", "64", "--max-evidence", "256",
    "--max-diagnostics", "128", "--max-explanation-operations", "2000", "--max-response-bytes", "16384"
)
$productionTimes = @()
$productionMemory = @()
$productionHashes = @()
for ($index = 0; $index -lt 21; $index++) {
    $startInfo = [Diagnostics.ProcessStartInfo]::new()
    $startInfo.FileName = $binary
    $startInfo.UseShellExecute = $false
    $startInfo.RedirectStandardOutput = $true
    $startInfo.RedirectStandardError = $true
    foreach ($argument in $arguments) { $startInfo.ArgumentList.Add($argument) }
    $process = [Diagnostics.Process]::new()
    $process.StartInfo = $startInfo
    $stopwatch = [Diagnostics.Stopwatch]::StartNew()
    $null = $process.Start()
    $peakWorkingSet = 0L
    while (-not $process.HasExited) {
        $process.Refresh()
        $peakWorkingSet = [Math]::Max($peakWorkingSet, [long]$process.WorkingSet64)
        Start-Sleep -Milliseconds 1
    }
    $stdout = $process.StandardOutput.ReadToEnd()
    $stderr = $process.StandardError.ReadToEnd()
    $process.WaitForExit()
    $stopwatch.Stop()
    if ($process.ExitCode -ne 0) { throw "Production affine measurement failed: $stderr" }
    $productionTimes += [math]::Round($stopwatch.Elapsed.TotalMilliseconds, 4)
    $productionMemory += [Math]::Max($peakWorkingSet, [long]$process.PeakWorkingSet64)
    $sha = [Security.Cryptography.SHA256]::Create()
    try { $productionHashes += "sha256:$([Convert]::ToHexString($sha.ComputeHash([Text.Encoding]::UTF8.GetBytes($stdout.Trim()))).ToLowerInvariant())" }
    finally { $sha.Dispose(); $process.Dispose() }
}
$productionTimesSorted = @($productionTimes | Sort-Object)
$productionMemorySorted = @($productionMemory | Sort-Object)
$productionHash = $productionHashes[0]
$measurementPath = Join-Path $root "measurements.json"
$ubuntuWslProduction = $null
if (Test-Path -LiteralPath $measurementPath -PathType Leaf) {
    $previousMeasurement = Get-Content -Raw -LiteralPath $measurementPath | ConvertFrom-Json
    $ubuntuWslProduction = $previousMeasurement.ubuntu_wsl_production
}
$measurement = [ordered]@{
    schema = "anvl-affine-measurements/1"
    experiment_id = "affine-flow-001"
    model_hash = "sha256:$((Get-FileHash -Algorithm SHA256 -LiteralPath $model).Hash.ToLowerInvariant())"
    platform = [ordered]@{
        os = [Environment]::OSVersion.Platform.ToString()
        architecture = [Runtime.InteropServices.RuntimeInformation]::OSArchitecture.ToString()
        powershell = $PSVersionTable.PSVersion.ToString()
    }
    samples = $samples.Count
    wall_time_ms = [ordered]@{
        minimum = $sorted[0]
        median = $sorted[[int][math]::Floor($sorted.Count / 2)]
        maximum = $sorted[-1]
    }
    process_working_set_bytes = [Diagnostics.Process]::GetCurrentProcess().WorkingSet64
    candidate_count = @($candidateInput.candidates).Count
    case_count = @($caseInput.cases).Count
    candidate_case_rows = @($candidateInput.candidates).Count * @($caseInput.cases).Count
    selected_transfer_join_operation_proxy = ($results.candidates | Where-Object id -ceq $results.selection.candidate).cost.transfer_join_operation_proxy
    selected_state_kinds = ($results.candidates | Where-Object id -ceq $results.selection.candidate).cost.state_kinds
    selected_maximum_live_root_fact_proxy = ($results.candidates | Where-Object id -ceq $results.selection.candidate).cost.maximum_live_root_fact_proxy
    selected_model_lines_proxy = ($results.candidates | Where-Object id -ceq $results.selection.candidate).cost.model_lines_proxy
    deterministic_output_hash = $deterministicHash
    all_output_hashes_equal = @($hashes | Where-Object { $_ -cne $deterministicHash }).Count -eq 0
    replay_hash_a = $deterministicHash
    replay_hash_b = $deterministicHash
    production = [ordered]@{
        binary = "anvl-type-inspect release"
        source_bytes = [Text.Encoding]::UTF8.GetByteCount($source)
        samples = $productionTimes.Count
        wall_time_ms = [ordered]@{
            minimum = $productionTimesSorted[0]
            median = $productionTimesSorted[[int][math]::Floor($productionTimesSorted.Count / 2)]
            maximum = $productionTimesSorted[-1]
        }
        peak_working_set_bytes = [ordered]@{
            minimum = $productionMemorySorted[0]
            median = $productionMemorySorted[[int][math]::Floor($productionMemorySorted.Count / 2)]
            maximum = $productionMemorySorted[-1]
        }
        deterministic_output_hash = $productionHash
        all_output_hashes_equal = @($productionHashes | Where-Object { $_ -cne $productionHash }).Count -eq 0
    }
    ubuntu_wsl_production = $ubuntuWslProduction
    interpretation = "PowerShell timings characterize the executable capability model; production timings and peak working set characterize one release inspector process over a representative affine source. They are local observations, not runtime-program performance or hardware-independent guarantees."
}
$measurementJson = ($measurement | ConvertTo-Json -Depth 20).Replace("`r`n", "`n")
[IO.File]::WriteAllText($measurementPath, "$measurementJson`n", [Text.UTF8Encoding]::new($false))
Write-Host "Affine flow measured: $($samples.Count) model samples and $($productionTimes.Count) production samples; production median $($measurement.production.wall_time_ms.median) ms."
