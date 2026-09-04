$ErrorActionPreference = 'Stop'
$repoRoot = Split-Path -Parent (Split-Path -Parent $PSScriptRoot)
Set-Location $repoRoot
$reports = @()
foreach ($name in @('validation', 'campaign')) {
    $artifacts = & cargo test --locked --offline -p anvl-wasm --test $name --no-run --message-format=json
    if ($LASTEXITCODE -ne 0) { throw 'Measurement build failed.' }
    $binary = @($artifacts | ForEach-Object { $_ | ConvertFrom-Json } | Where-Object { $_.reason -ceq 'compiler-artifact' -and $_.target.name -ceq $name -and $_.executable })
    if ($binary.Count -ne 1) { throw 'Expected exactly one test executable.' }
    $samples = @()
    foreach ($sample in 1..5) {
        $info = [Diagnostics.ProcessStartInfo]::new($binary[0].executable)
        $info.ArgumentList.Add('--test-threads=1')
        $info.UseShellExecute = $false
        $info.CreateNoWindow = $true
        $info.RedirectStandardOutput = $true
        $info.RedirectStandardError = $true
        $info.Environment.Remove('ANVL_WASM_VALIDATION_CORPUS') | Out-Null
        $process = [Diagnostics.Process]::new()
        $process.StartInfo = $info
        $timer = [Diagnostics.Stopwatch]::StartNew()
        try {
            $null = $process.Start()
            $stdout = $process.StandardOutput.ReadToEndAsync()
            $stderr = $process.StandardError.ReadToEndAsync()
            $peak = 0L
            while (-not $process.WaitForExit(10)) {
                $process.Refresh()
                $observed = $process.PeakWorkingSet64
                if ($null -ne $observed) { $peak = [Math]::Max($peak, $observed) }
                if ($timer.Elapsed.TotalSeconds -gt 30) { $process.Kill($true); $process.WaitForExit(); throw 'Measurement deadline exceeded.' }
            }
            $timer.Stop()
            if ($process.ExitCode -ne 0) { throw ($stdout.Result + $stderr.Result) }
            $ceiling = if ($name -ceq 'validation') { 128MB } else { 256MB }
            $seconds = if ($name -ceq 'validation') { 5 } else { 30 }
            if ($peak -le 0 -or $peak -gt $ceiling -or $timer.Elapsed.TotalSeconds -gt $seconds) { throw "Experiment resource ceiling exceeded or unavailable: $name peak=$peak elapsed=$($timer.Elapsed.TotalSeconds)." }
            $samples += [ordered]@{ elapsed_ms = [Math]::Round($timer.Elapsed.TotalMilliseconds, 3); sampled_peak_working_set_bytes = $peak }
        } finally { $process.Dispose() }
    }
    $reports += [ordered]@{ suite = $name; samples = $samples; scope = 'Windows debug test process, including startup; OS high-water mark sampled every 10ms while alive (post-exit metric unavailable); may miss final growth; excludes cargo and external engines; no production performance claim' }
}
$reports | ConvertTo-Json -Depth 8
exit 0
