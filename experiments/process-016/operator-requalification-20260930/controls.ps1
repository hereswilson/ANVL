param([Parameter(Mandatory)][string]$RunRoot)
$ErrorActionPreference = 'Stop'
$repo = (Resolve-Path (Join-Path $PSScriptRoot '../../..')).Path
if (Test-Path -LiteralPath $RunRoot) { throw 'Control RunRoot must be new; retain earlier runs.' }
$null = New-Item -ItemType Directory -Path $RunRoot
$run = (Resolve-Path -LiteralPath $RunRoot).Path
$cases = @('valid', 'stale-fixture', 'stale-expected', 'old-matrix', 'wrong-left-result', 'wrong-diagnostic', 'missing-failure')
foreach ($case in $cases) {
    $root = Join-Path $run $case
    $fixtures = Join-Path $root 'semantics/independent/fixtures'
    $null = New-Item -ItemType Directory -Path $fixtures, (Join-Path $root 'spec')
    Copy-Item -LiteralPath (Join-Path $repo 'semantics/independent/operator-model.ps1') -Destination (Join-Path $root 'semantics/independent/operator-model.ps1')
    Copy-Item -LiteralPath (Join-Path $repo 'spec/operators.json') -Destination (Join-Path $root 'spec/operators.json')
    foreach ($name in @('operators.json', 'operators.expected.json', 'operators.current-0048.json', 'operators.current-0048.expected.json')) {
        Copy-Item -LiteralPath (Join-Path $repo "semantics/independent/fixtures/$name") -Destination (Join-Path $fixtures $name)
    }
    $fixturePath = Join-Path $fixtures 'operators.current-0048.json'
    $expectedPath = Join-Path $fixtures 'operators.current-0048.expected.json'
    if ($case -eq 'stale-fixture') {
        $fixture = Get-Content -Raw -LiteralPath $fixturePath | ConvertFrom-Json
        $fixture.operator_registry_hash = 'sha256:' + ('0' * 64)
        $fixture | ConvertTo-Json -Depth 40 | Set-Content -LiteralPath $fixturePath
    }
    elseif ($case -ne 'valid') {
        $expected = Get-Content -Raw -LiteralPath $expectedPath | ConvertFrom-Json
        switch ($case) {
            'stale-expected' { $expected.operator_registry_hash = 'sha256:' + ('0' * 64) }
            'old-matrix' { $expected.primitive_matrix.accepted = 229; $expected.primitive_matrix.rejected = 5657 }
            'wrong-left-result' { ($expected.results | Where-Object id -EQ 'shift-wide-unsigned-count').result = 'u128' }
            'wrong-diagnostic' { ($expected.results | Where-Object id -EQ 'shift-float-count').diagnostic = 'T3003' }
            'missing-failure' { ($expected.results | Where-Object id -EQ 'shift-signed-count').failures = @() }
        }
        $expected | ConvertTo-Json -Depth 40 | Set-Content -LiteralPath $expectedPath
    }
    $log = Join-Path $root 'model.log'
    & (Join-Path $PSHOME $(if ($IsWindows) { 'pwsh.exe' } else { 'pwsh' })) -NoProfile -File (Join-Path $root 'semantics/independent/operator-model.ps1') *> $log
    $exit = $LASTEXITCODE
    $output = Get-Content -Raw -LiteralPath $log
    if ($case -eq 'valid') {
        if ($exit -ne 0 -or $output -notmatch 'verified: 18 fixed cases and 5886 primitive combinations') { throw "Valid current control failed (exit $exit); see $log" }
    }
    else {
        $message = if ($case -eq 'stale-fixture') { 'Independent operator fixture uses stale authority.' } else { 'Independent operator model mismatch.' }
        if ($exit -eq 0 -or -not $output.Contains($message)) { throw "Negative control $case did not reject for its intended reason (exit $exit); see $log" }
    }
    Write-Output "PASS $case exit=$exit"
}
Write-Output 'Operator controls passed: one valid current run and six isolated freshness/output corruptions rejected.'
