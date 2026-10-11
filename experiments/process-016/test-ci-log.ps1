$ErrorActionPreference = 'Stop'
$workflow = Get-Content -Raw -LiteralPath .github/workflows/ci.yml
$match = [regex]::Match($workflow, '(?ms)^        run: \|\r?\n(?<body>(?:          [^\r\n]*\r?\n)+)')
if (-not $match.Success) { throw 'Missing foundation log wrapper' }
$body = ($match.Groups['body'].Value -replace '(?m)^          ', '').Trim()
if (-not $body.Contains('exit $LASTEXITCODE')) { throw 'Missing native exit propagation' }
foreach ($code in @(0, 7)) {
    $path = "target/process-016/ci-log-test-$code"
    $child = '& pwsh -NoProfile -Command ''Write-Output stdout-control; [Console]::Error.WriteLine("stderr-control"); exit ' + $code + ''''
    $script = $body.Replace('target/ci-logs', $path).Replace('& pwsh -NoProfile -File ./scripts/check.ps1', $child)
    & pwsh -NoProfile -Command $script
    if ($LASTEXITCODE -ne $code) { throw "Expected native exit $code, got $LASTEXITCODE" }
    $log = Get-Content -Raw -LiteralPath "$path/check.log"
    if (-not $log.Contains('stdout-control') -or -not $log.Contains('stderr-control')) {
        throw 'Missing captured stdout/stderr'
    }
}
foreach ($required in @('if: ${{ always() }}', 'retention-days: 7', 'path: target/ci-logs/check.log')) {
    if (-not $workflow.Contains($required)) { throw "Missing upload configuration: $required" }
}
Write-Output 'CI wrapper preserves success/failure exit codes and both output streams; upload configuration checked locally, not a hosted run.'
