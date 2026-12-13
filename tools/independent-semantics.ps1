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
    # -B prevents writes. A new lookup prefix also prevents reading local .pyc files.
    $cacheId = "anvl-m1f-$([guid]::NewGuid().ToString('N'))"
    $prefix = "pycache_prefix=$(Join-Path ([IO.Path]::GetTempPath()) $cacheId)"
    Invoke-Checked { python -B -X $prefix -m unittest semantics.independent.test_m1f_model } "Windows Python model verification failed."
    # Pin local disk-saving settings so a clean checkout replays the same build.
    $cargoProfile = @('--config', 'profile.dev.debug=0', '--config', 'profile.dev.incremental=false')
    Invoke-Checked { cargo @cargoProfile test --locked --offline -q -p anvl-ssa --test independent_semantics } "Windows Rust adapter verification failed."
    $windowsText = (& python -B -X $prefix -m semantics.independent.m1f_suite --summary).Trim()
    if ($LASTEXITCODE -ne 0) { throw "Windows canonical replay failed." }

    $wslText = $null
    if (-not $SkipWsl) {
        $wslRoot = (& wsl.exe -d Ubuntu -e wslpath -a -u $repoRoot).Trim()
        if ($LASTEXITCODE -ne 0 -or -not $wslRoot) { throw "Could not resolve the repository in Ubuntu/WSL." }
        if ($wslRoot.Contains("'")) { throw "Ubuntu/WSL repository path contains an unsupported apostrophe." }
        $quotedRoot = $wslRoot
        Invoke-Checked { wsl.exe -d Ubuntu -e bash -lc "cd '$quotedRoot' && python3 -B -X pycache_prefix=/tmp/$cacheId -m unittest semantics.independent.test_m1f_model" } "Ubuntu/WSL Python model verification failed."
        # Keep Linux artifacts separate from Windows even with a shared checkout.
        $cargoSetup = 'if [ -f "$HOME/.cargo/env" ]; then source "$HOME/.cargo/env"; fi; export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$HOME/.cache/anvl-ailang-target}"'
        Invoke-Checked { wsl.exe -d Ubuntu -e bash -lc "set -e; cd '$quotedRoot'; $cargoSetup; cargo $($cargoProfile -join ' ') test --locked --offline -q -p anvl-ssa --test independent_semantics" } "Ubuntu/WSL Rust adapter verification failed."
        $wslText = (& wsl.exe -d Ubuntu -e bash -lc "cd '$quotedRoot' && python3 -B -X pycache_prefix=/tmp/$cacheId -m semantics.independent.m1f_suite --summary").Trim()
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
