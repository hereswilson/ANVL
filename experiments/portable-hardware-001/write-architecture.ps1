param(
    [Parameter(Mandatory)][ValidateSet('x86_64','aarch64')][string]$HostId,
    [Parameter(Mandatory)][string]$Commit,
    [Parameter(Mandatory)][string]$Worker,
    [Parameter(Mandatory)][string]$Output
)
$ErrorActionPreference = 'Stop'
$repoRoot = Split-Path -Parent (Split-Path -Parent $PSScriptRoot)
. (Join-Path $repoRoot 'tools/portable-hardware.ps1')
$rustcHost = ((& rustc -vV | Select-String '^host: ').Line -replace '^host: ', '').Trim()
$cpu = ((Get-Content /proc/cpuinfo | Select-String '^(model name|CPU part)\s*:' | Select-Object -First 1).Line -replace '^.*?:\s*', '').Trim()
$virt = (& systemd-detect-virt 2>$null).Trim()
if (-not $virt) { $virt = 'undisclosed' }
$manifest = [ordered]@{
    schema = 'anvl-native-architecture/1'; host_id = $HostId; repository = $env:GITHUB_REPOSITORY
    repository_private = ($env:REPOSITORY_PRIVATE -ceq 'true'); commit = $Commit
    runner_arch = $env:RUNNER_ARCH; uname_machine = (& uname -m).Trim(); rustc_host = $rustcHost
    worker_file = (& file $Worker).Trim(); qemu_aarch64_binfmt = (Test-Path -LiteralPath '/proc/sys/fs/binfmt_misc/qemu-aarch64')
    runner_image = $env:ImageOS; runner_image_version = $env:ImageVersion; kernel = (& uname -srvo).Trim()
    cpu_model = $cpu; virtualization = "provider-operated-github-hosted-vm:$virt"
}
Assert-AnvlNativeArchitecture -Manifest ([pscustomobject]$manifest) -ExpectedHost $HostId -Commit $Commit
$manifest | ConvertTo-Json -Depth 10 | Set-Content -LiteralPath $Output -Encoding utf8NoBOM
