[CmdletBinding()]
param([switch]$SkipWsl)

$ErrorActionPreference = "Stop"
$repoRoot = Split-Path -Parent $PSScriptRoot

function Invoke-Checked([scriptblock]$command, [string]$failure) {
    & $command
    if ($LASTEXITCODE -ne 0) { throw $failure }
}

Push-Location $repoRoot
try {
    $env:PYTHONDONTWRITEBYTECODE = "1"
    Invoke-Checked { python -m unittest semantics.independent.test_m1f_model } "Windows Python model verification failed."
    Invoke-Checked { cargo test --locked --offline -q -p anvl-ssa --test independent_semantics } "Windows Rust adapter verification failed."
    $windowsText = (& python -m semantics.independent.m1f_suite --summary).Trim()
    if ($LASTEXITCODE -ne 0) { throw "Windows canonical replay failed." }

    $wslText = $null
    if (-not $SkipWsl) {
        $wslRoot = (& wsl.exe -d Ubuntu -e wslpath -a -u $repoRoot).Trim()
        if ($LASTEXITCODE -ne 0 -or -not $wslRoot) { throw "Could not resolve the repository in Ubuntu/WSL." }
        if ($wslRoot.Contains("'")) { throw "Ubuntu/WSL repository path contains an unsupported apostrophe." }
        $quotedRoot = $wslRoot
        Invoke-Checked { wsl.exe -d Ubuntu -e sh -lc "cd '$quotedRoot' && PYTHONDONTWRITEBYTECODE=1 python3 -m unittest semantics.independent.test_m1f_model" } "Ubuntu/WSL Python model verification failed."
        Invoke-Checked { wsl.exe -d Ubuntu -e sh -lc "cd '$quotedRoot' && CARGO_NET_OFFLINE=true cargo test --locked --offline -q -p anvl-ssa --test independent_semantics" } "Ubuntu/WSL Rust adapter verification failed."
        $wslText = (& wsl.exe -d Ubuntu -e sh -lc "cd '$quotedRoot' && PYTHONDONTWRITEBYTECODE=1 python3 -m semantics.independent.m1f_suite --summary").Trim()
        if ($LASTEXITCODE -ne 0) { throw "Ubuntu/WSL canonical replay failed." }
        if ($wslText -cne $windowsText) { throw "Canonical Windows and Ubuntu/WSL summaries differ." }
    }

    [ordered]@{
        schema = "anvl-m1f-platform-check/1"
        windows = $windowsText | ConvertFrom-Json
        ubuntu_wsl = if ($wslText) { $wslText | ConvertFrom-Json } else { $null }
        byte_identical = $null -ne $wslText -and $wslText -ceq $windowsText
    } | ConvertTo-Json -Depth 8 -Compress
}
finally {
    Pop-Location
}
