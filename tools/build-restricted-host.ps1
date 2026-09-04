[CmdletBinding()]
param([Parameter(Mandatory)][ValidateSet('windows','ubuntu')][string]$Platform)
$ErrorActionPreference = 'Stop'
$repo = Split-Path -Parent $PSScriptRoot

if ($Platform -ceq 'windows') {
    if (-not $IsWindows) { throw 'The Windows static worker must be built on Windows.' }
    $priorTarget = $env:CARGO_TARGET_DIR
    $priorFlags = $env:CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_RUSTFLAGS
    try {
        $env:CARGO_TARGET_DIR = Join-Path $repo 'target/windows-static'
        $env:CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_RUSTFLAGS = '-C target-feature=+crt-static'
        cargo build --release --locked --offline --target x86_64-pc-windows-msvc -p anvl-host --bins
        if ($LASTEXITCODE -ne 0) { throw 'Windows restricted-host build failed.' }
    }
    finally {
        $env:CARGO_TARGET_DIR = $priorTarget
        $env:CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_RUSTFLAGS = $priorFlags
    }
    Get-Item -LiteralPath (Join-Path $repo 'target/windows-static/x86_64-pc-windows-msvc/release/anvl-host.exe')
    return
}

if (-not $IsWindows) { throw 'This repository check invokes the pinned Ubuntu WSL environment from Windows.' }
$linuxRepo = (wsl.exe -d Ubuntu --exec wslpath -a -u $repo).Trim()
if ($LASTEXITCODE -ne 0 -or -not $linuxRepo) { throw 'Could not map the repository into Ubuntu.' }
if ($linuxRepo.Contains("'")) { throw 'Ubuntu repository path cannot contain a single quote.' }
$command = "cd '$linuxRepo' && unset RUSTFLAGS && export CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_RUSTFLAGS='-C target-feature=+crt-static' CARGO_TARGET_DIR=/home/wilson/.cache/anvl-m2-target && cargo build --release --locked --offline --target x86_64-unknown-linux-gnu -p anvl-host --bins && mkdir -p target/linux-static/x86_64-unknown-linux-gnu/release && cp /home/wilson/.cache/anvl-m2-target/x86_64-unknown-linux-gnu/release/anvl-host /home/wilson/.cache/anvl-m2-target/x86_64-unknown-linux-gnu/release/anvl-host-probe target/linux-static/x86_64-unknown-linux-gnu/release/"
wsl.exe -d Ubuntu --exec bash -lc $command
if ($LASTEXITCODE -ne 0) { throw 'Ubuntu restricted-host build failed.' }
Get-Item -LiteralPath (Join-Path $repo 'target/linux-static/x86_64-unknown-linux-gnu/release/anvl-host')
