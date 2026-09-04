param([switch]$LinuxRuntime, [switch]$RecordedEvidenceOnly)
$ErrorActionPreference = 'Stop'
$repo = Split-Path -Parent (Split-Path -Parent $PSScriptRoot)
$wasmTools = Join-Path $repo 'target/m2-gate/tools/wasm-tools/wasm-tools-1.258.0-x86_64-windows/wasm-tools.exe'
$windowsRuntime = Join-Path $repo 'target/m2-gate/tools/wasmtime/wasmtime-v48.0.1-x86_64-windows/wasmtime.exe'
$linuxRelative = 'target/m2-gate/tools/wasmtime-linux/wasmtime-v48.0.1-x86_64-linux/wasmtime'
function Hash([string]$Path) { (Get-FileHash -LiteralPath $Path -Algorithm SHA256).Hash.ToLowerInvariant() }
function Require([bool]$Condition, [string]$Message) { if (-not $Condition) { throw $Message } }
if ($RecordedEvidenceOnly) {
    function Check-Record($Record) {
        $required = @('check.ps1', 'probe.wit', 'probe.wat', 'host-shape.wit', 'research.json', 'proposal.md')
        Require ((@($Record.input_hashes.PSObject.Properties.Name | Sort-Object) -join ',') -ceq (@($required | Sort-Object) -join ',')) 'Incomplete Component preparation input closure.'
        foreach ($path in $required) {
            Require ($Record.input_hashes.$path -ceq ('sha256:' + (Hash (Join-Path $PSScriptRoot $path)))) "Stale Component preparation input: $path"
        }
        Require ($Record.preregistration_hash -ceq ('sha256:' + (Hash (Join-Path $PSScriptRoot 'preregistration.json')))) 'Stale Component protocol.'
        Require ($Record.status -ceq 'owner-review-ready-not-M2-004-complete') 'Preparation is not production completion or owner approval.'
        Require ($Record.executions.Count -eq 2) 'Missing Component platform trial.'
        foreach ($trial in $Record.executions) {
            Require ($trial.cases_passed -eq 6 -and $trial.exit_code -eq 0) 'Incomplete Component trial.'
        }
        Require ($Record.artifact.deterministic_rebuild -and $Record.artifact.component_bytes -eq 2220 -and $Record.artifact.declared_adapter_pages -eq 1) 'Incorrect fixture artifact record.'
        Require ($Record.artifact.sha256 -ceq 'c4778d2d0371d1820fccef36db326f9a7a7dde4f76be0d29a5ec1f2cdd5cc336') 'Wrong fixture artifact.'
    }
    $recordText = Get-Content -LiteralPath (Join-Path $PSScriptRoot 'results.json') -Raw
    Check-Record ($recordText | ConvertFrom-Json)
    foreach ($mutation in @('stale', 'missing', 'incomplete', 'false-completion')) {
        $copy = $recordText | ConvertFrom-Json
        switch ($mutation) {
            'stale' { $copy.input_hashes.'probe.wit' = 'sha256:' + ('0' * 64) }
            'missing' { $copy.input_hashes.PSObject.Properties.Remove('proposal.md') }
            'incomplete' { $copy.executions[1].cases_passed = 5 }
            'false-completion' { $copy.status = 'complete' }
        }
        $rejected = $false
        try { Check-Record $copy } catch { $rejected = $true }
        Require $rejected "Component record mutation escaped: $mutation"
    }
    Write-Output 'Component contract preparation evidence is current; four negative controls rejected. M2-004 production completion is not claimed.'
    exit 0
}
function Run([string]$Executable, [string[]]$Arguments) {
    $start = [Diagnostics.ProcessStartInfo]::new($Executable)
    $start.UseShellExecute = $false
    $start.CreateNoWindow = $true
    $start.RedirectStandardOutput = $true
    $start.RedirectStandardError = $true
    foreach ($argument in $Arguments) { $start.ArgumentList.Add($argument) }
    $process = [Diagnostics.Process]::new()
    $process.StartInfo = $start
    try {
        [void]$process.Start()
        $stdout = $process.StandardOutput.ReadToEndAsync()
        $stderr = $process.StandardError.ReadToEndAsync()
        if (-not $process.WaitForExit(15000)) {
            $process.Kill($true)
            throw 'Disposable probe exceeded the outer 15s process deadline.'
        }
        @{ code = $process.ExitCode; stdout = $stdout.GetAwaiter().GetResult().Trim(); stderr = $stderr.GetAwaiter().GetResult().Trim() }
    } finally { $process.Dispose() }
}
Require ((Hash $wasmTools) -ceq 'c04da4981b66aa92f56d71a5f033f86265273b42f27724fb5a3c3638306fe991') 'wasm-tools pin mismatch.'
Require ((Hash (Join-Path $PSScriptRoot 'preregistration.json')) -ceq '4db9d73036871a72d3895bec8c585c1bc16b299543cb4e540d7e7adc0b8fb2b5') 'Preregistration changed.'
$runtime = $windowsRuntime
$prefix = @()
if ($LinuxRuntime) {
    Require ((Hash (Join-Path $repo $linuxRelative)) -ceq '5a61e28214e31c2a52154103407bae5265a36732b3af502609e5ffe19f249463') 'Linux Wasmtime pin mismatch.'
    $runtime = 'C:/Windows/System32/wsl.exe'
    $prefix = @('-d', 'Ubuntu', '--exec', ('/mnt/' + $repo.Substring(0,1).ToLowerInvariant() + $repo.Substring(2).Replace('\','/') + '/' + $linuxRelative))
} else {
    Require ((Hash $runtime) -ceq '330d446f804341e3c3614c871b928ddb2813a37c37f78039ad10de87c16138c4') 'Windows Wasmtime pin mismatch.'
}
$output = Join-Path $repo ('target/component-contract-001/' + [Guid]::NewGuid().ToString('N'))
[void](New-Item -ItemType Directory -Path $output)
foreach ($build in 1..2) {
    $embedded = Join-Path $output "embedded-$build.wasm"
    $component = Join-Path $output "component-$build.wasm"
    $embeddedRun = Run $wasmTools @('component','embed',(Join-Path $PSScriptRoot 'probe.wit'),(Join-Path $PSScriptRoot 'probe.wat'),'--world','probe','-o',$embedded)
    Require ($embeddedRun.code -eq 0) "Embedding failed: $($embeddedRun.stderr)"
    $encoded = Run $wasmTools @('component','new',$embedded,'-o',$component)
    Require ($encoded.code -eq 0) "Component encoding failed: $($encoded.stderr)"
    $validated = Run $wasmTools @('validate',$component)
    Require ($validated.code -eq 0) "Component validation failed: $($validated.stderr)"
}
Require ((Hash (Join-Path $output 'component-1.wasm')) -ceq (Hash (Join-Path $output 'component-2.wasm'))) 'Non-deterministic Component rebuild.'
$componentPath = Join-Path $output 'component-1.wasm'
$executionPath = $componentPath
if ($LinuxRuntime) { $executionPath = '/mnt/' + $componentPath.Substring(0,1).ToLowerInvariant() + $componentPath.Substring(2).Replace('\','/') }
$expected = @(
    '{outcome: ok(42), updated: 43}',
    '{outcome: err({definition: {a: 1, b: 2, c: 3, d: 4}, owner: {a: 5, b: 6, c: 7, d: 8}, ordinal: 7, payload: overflow}), updated: 44}',
    '{outcome: err({definition: {a: 1, b: 2, c: 3, d: 4}, owner: {a: 5, b: 6, c: 7, d: 8}, ordinal: 8, payload: divide-by-zero}), updated: 45}'
)
$observations = @()
foreach ($mode in 0..5) {
    $run = Run $runtime ($prefix + @('run','-W','fuel=100000','-W','timeout=1s','-S','cli=n','--invoke',"probe($mode)",$executionPath))
    if ($mode -lt 3) {
        Require ($run.code -eq 0) "Mode $mode failed: $($run.stderr)"
        Require (($run.stdout -replace '\s','') -ceq ($expected[$mode] -replace '\s','')) "Mode $mode typed mismatch: $($run.stdout)"
        $observations += $run.stdout
    } else {
        Require ($run.code -ne 0 -and [string]::IsNullOrEmpty($run.stdout)) "Mode $mode must fail without an ANVL observation."
        $reason = @('out.of.bounds','discriminant','unreachable')[$mode - 3]
        Require ($run.stderr -match $reason) "Mode $mode had the wrong failure: $($run.stderr)"
        $observations += "expected trap: $reason"
    }
}
[ordered]@{
    status = 'adapter-fixture-validated-not-compiler-evidence'
    runtime = $(if ($LinuxRuntime) { 'Ubuntu-WSL-x86_64' } else { 'Windows-x86_64' })
    cases = 6
    observations = $observations
    deterministic_rebuild = $true
    component_hash = Hash $componentPath
    component_bytes = (Get-Item -LiteralPath $componentPath).Length
    embedded_core_bytes = (Get-Item -LiteralPath (Join-Path $output 'embedded-1.wasm')).Length
    declared_adapter_pages = 1
    source_hashes = [ordered]@{ wit = Hash (Join-Path $PSScriptRoot 'probe.wit'); wat = Hash (Join-Path $PSScriptRoot 'probe.wat') }
} | ConvertTo-Json -Depth 8
exit 0
