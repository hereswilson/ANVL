$ErrorActionPreference = 'Stop'
# Test only gate wiring/error propagation. Actual allocation assertions run
# separately in release mode; these command doubles are not benchmark evidence.
# PowerShell consumes the standalone -- for a function double; the real native
# invocation below this test's scope is separately exercised on both hosts.
$expected = 'test --release --locked --offline -p anvl-elaborate --test reference_inout_return --test reference_call_snapshots --ignored --nocapture --test-threads=1'
foreach ($testExit in @(0, 101)) {
    $calls = [Collections.Generic.List[string]]::new()
    function python { $global:LASTEXITCODE = 0 }
    function python3 { $global:LASTEXITCODE = 0 }
    function cargo {
        $command = $args -join ' '
        if ($args[0] -eq 'test') {
            $calls.Add($command)
            $global:LASTEXITCODE = $testExit
            return
        }
        if ($args[0] -eq 'build') { throw 'stop-before-existing-workload' }
        throw "Unexpected command: $command"
    }
    $observed = try {
        & (Join-Path $PSScriptRoot 'check-live-budget.ps1')
        'unexpected-return'
    } catch { $_.Exception.Message }
    if ($calls.Count -ne 1 -or $calls[0] -cne $expected) {
        throw "Missing or incorrect isolated allocation invocation: $calls"
    }
    $want = if ($testExit -eq 0) { 'stop-before-existing-workload' } else { 'Inout/shared-metadata allocation gate failed.' }
    if ($observed -cne $want) { throw "Gate exit $testExit`: expected '$want', got '$observed'" }
}
$global:LASTEXITCODE = 0
Write-Output 'Inout/shared-metadata gate wiring: exact isolated invocation and failed-test stop pass.'
