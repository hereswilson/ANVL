$ErrorActionPreference = 'Stop'
$repoRoot = (Resolve-Path (Join-Path $PSScriptRoot '../..')).Path
Push-Location $repoRoot
try {
    $output = 'target/agent-workflow-closure-001/relay-test-' + [Guid]::NewGuid().ToString('N')
    $result = (& (Join-Path $PSScriptRoot 'pilot-relay.ps1') -Condition C0 `
        -Requests (Join-Path $PSScriptRoot 'pilot-control-requests.json') `
        -OutputDirectory $output | Out-String) | ConvertFrom-Json
    $actual = @($result | ForEach-Object { $_.result.build_accepted }) -join ','
    if ($actual -cne 'True,False,False,True') {
        throw "Expected valid, invalid effect, invalid integer, valid source; observed $actual. Evidence: $output"
    }
    Write-Output "Relay source controls passed; retained artifacts: $output"
}
finally { Pop-Location }
