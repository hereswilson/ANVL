$ErrorActionPreference = "Stop"
$repoRoot = Split-Path -Parent (Split-Path -Parent $PSScriptRoot)
$executableName = if ($IsWindows) { "anvl-pattern-measure.exe" } else { "anvl-pattern-measure" }
$executablePath = Join-Path $repoRoot "target/release/$executableName"

& cargo build --quiet --release --locked --offline --manifest-path (Join-Path $repoRoot "Cargo.toml") -p anvl-type --bin anvl-pattern-measure
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

$temporaryDirectory = Join-Path ([IO.Path]::GetTempPath()) ("anvl-pattern-measure-" + [Guid]::NewGuid().ToString("N"))
$null = New-Item -ItemType Directory -Path $temporaryDirectory
try {
    $stdoutPath = Join-Path $temporaryDirectory "stdout.json"
    $stderrPath = Join-Path $temporaryDirectory "stderr.txt"
    $process = Start-Process -FilePath $executablePath -NoNewWindow -PassThru -RedirectStandardOutput $stdoutPath -RedirectStandardError $stderrPath
    $peakWorkingSet = 0L
    while (-not $process.HasExited) {
        $process.Refresh()
        $peakWorkingSet = [Math]::Max($peakWorkingSet, [int64]$process.WorkingSet64)
        Start-Sleep -Milliseconds 1
    }
    $process.WaitForExit()
    if ($process.ExitCode -ne 0) { throw (Get-Content -Raw -LiteralPath $stderrPath) }
    $measurement = Get-Content -Raw -LiteralPath $stdoutPath | ConvertFrom-Json
    [ordered]@{
        schema = "anvl-pattern-process-measurement/0.4.1"
        platform = [Environment]::OSVersion.Platform.ToString()
        architecture = [Runtime.InteropServices.RuntimeInformation]::OSArchitecture.ToString()
        release_profile = $true
        locked = $true
        offline = $true
        process_peak_working_set_bytes = $peakWorkingSet
        measurement = $measurement
    } | ConvertTo-Json -Depth 20
}
finally {
    Remove-Item -LiteralPath $temporaryDirectory -Recurse -Force
}
