param(
    [Parameter(Mandatory)][string]$Producer,
    [Parameter(Mandatory)][string]$WitTool,
    [Parameter(Mandatory)][ValidatePattern('^[0-9a-f]{64}$')][string]$WitHash,
    [Parameter(Mandatory)][string]$RunRoot
)
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest
$repoRoot = Split-Path -Parent (Split-Path -Parent $PSScriptRoot)
. (Join-Path $repoRoot 'tools/component-contract.ps1')
$roles = @('source','semantic_graph','core_ssa','target','profile','interface','dependency_lock','compiler_configuration','environment','debug','provenance','producer','semantic_core','wit','adapter','adapter_configuration','payload')
$graphHash = 'sha256:' + (Get-FileHash -Algorithm SHA256 -LiteralPath (Join-Path $repoRoot 'spec/spec-graph.json')).Hash.ToLowerInvariant()
$configHash = (Get-Content -Raw -LiteralPath (Join-Path $repoRoot 'spec/spec-graph.json') | ConvertFrom-Json).semantic_configuration_hash
$pythonCommand = if ($IsWindows) { 'python' } else { 'python3' }

function Inputs([string]$Directory) {
    $inputs = [ordered]@{}
    foreach ($role in $roles) { $inputs[$role] = [IO.File]::ReadAllBytes((Join-Path $Directory $role)) }
    $inputs
}
function Metadata([string]$Directory) {
    $envelope = [IO.File]::ReadAllBytes((Join-Path $Directory 'manifest.json'))
    Test-AnvlComponentContract -Envelope $envelope -Inputs (Inputs $Directory) -ExpectedGraphHash $graphHash -ExpectedConfigurationHash $configHash
}
function WriteJson([string]$Path, $Value) {
    $bytes = [Text.Encoding]::UTF8.GetBytes((ConvertTo-Json -InputObject $Value -Depth 50 -Compress))
    [IO.File]::WriteAllBytes($Path, $bytes)
}
function Rebind([string]$Directory, [string]$Role) {
    $manifestPath = Join-Path $Directory 'manifest.json'
    $manifest = Get-Content -Raw -LiteralPath $manifestPath | ConvertFrom-Json -AsHashtable
    $bytes = [IO.File]::ReadAllBytes((Join-Path $Directory $Role))
    $manifest.bindings[$Role] = [ordered]@{
        sha256 = 'sha256:' + [Convert]::ToHexString([Security.Cryptography.SHA256]::HashData($bytes)).ToLowerInvariant()
        bytes = $bytes.Length
    }
    WriteJson $manifestPath $manifest
}
function MustReject([scriptblock]$Action, [string]$Reason) {
    try { & $Action; throw "negative control escaped: $Reason" }
    catch { if ($_.Exception.Message -eq "negative control escaped: $Reason") { throw } }
}

$first = Join-Path $RunRoot 'component-artifact-first'
$second = Join-Path $RunRoot 'component-artifact-second'
foreach ($directory in @($first, $second)) {
    & $Producer component (Join-Path $repoRoot 'examples/m2-arithmetic.anvl') $directory --admission-budget '100000,10000,128'
    if ($LASTEXITCODE -ne 0) { throw 'Actual Component artifact production failed.' }
    $files = @(Get-ChildItem -File -LiteralPath $directory | ForEach-Object Name | Sort-Object)
    $expectedFiles = @($roles + 'manifest.json' | Sort-Object)
    if (Compare-Object $files $expectedFiles) { throw 'Actual Component artifact roles are not exactly the approved 17 plus manifest.' }
    $metadata = Metadata $directory
    if ($metadata.execution_authorized -or $metadata.resource_counts_verified -or $metadata.status -cne 'metadata-bindings-valid') {
        throw 'Metadata admission made an execution or structural-validation claim.'
    }
    $admission = & $Producer admit-component $directory | Select-Object -Last 1 | ConvertFrom-Json
    if ($LASTEXITCODE -ne 0 -or $admission.status -cne 'nested-bytes-and-resources-valid' -or $admission.execution_authorized) {
        throw 'Independent nested-byte/resource admission failed or granted execution.'
    }
    & $pythonCommand (Join-Path $PSScriptRoot 'check-artifact.py') $WitTool $WitHash $directory
    if ($LASTEXITCODE -ne 0) { throw 'Independent actual Component/WIT comparison failed.' }
}
foreach ($file in Get-ChildItem -File -LiteralPath $first) {
    if ((Get-FileHash -Algorithm SHA256 -LiteralPath $file.FullName).Hash -cne
        (Get-FileHash -Algorithm SHA256 -LiteralPath (Join-Path $second $file.Name)).Hash) {
        throw "Nondeterministic Component artifact role: $($file.Name)"
    }
}
$before = (Get-FileHash -Algorithm SHA256 -LiteralPath (Join-Path $first 'manifest.json')).Hash
& $Producer component (Join-Path $repoRoot 'examples/m2-arithmetic.anvl') $first --admission-budget '100000,10000,128' 2>&1 | Out-String | Write-Host
if ($LASTEXITCODE -eq 0 -or (Get-FileHash -Algorithm SHA256 -LiteralPath (Join-Path $first 'manifest.json')).Hash -cne $before) {
    throw 'Create-only Component producer overwrote a completed artifact.'
}

$manifestPath = Join-Path $second 'manifest.json'
$savedManifest = [IO.File]::ReadAllBytes($manifestPath)
$witPath = Join-Path $second 'wit'
$savedWit = [IO.File]::ReadAllBytes($witPath)
$semanticPath = Join-Path $second 'semantic_core'
$savedSemantic = [IO.File]::ReadAllBytes($semanticPath)

[IO.File]::WriteAllBytes($witPath, [byte[]]@($savedWit + 32))
MustReject { $null = Metadata $second } 'stale bound WIT'
[IO.File]::WriteAllBytes($witPath, $savedWit)

$manifest = [Text.Encoding]::UTF8.GetString($savedManifest) | ConvertFrom-Json -AsHashtable
$manifest.resources.core_functions++
WriteJson $manifestPath $manifest
$null = Metadata $second
MustReject { & $Producer admit-component $second 2>&1 | Out-String | Write-Host; if ($LASTEXITCODE -ne 0) { throw 'resource rejection' } } 'forged resource count'
[IO.File]::WriteAllBytes($manifestPath, $savedManifest)

[IO.File]::WriteAllBytes($semanticPath, [IO.File]::ReadAllBytes((Join-Path $second 'adapter')))
Rebind $second 'semantic_core'
$null = Metadata $second
MustReject { & $Producer admit-component $second 2>&1 | Out-String | Write-Host; if ($LASTEXITCODE -ne 0) { throw 'binding rejection' } } 'rebound wrong semantic Core'
[IO.File]::WriteAllBytes($semanticPath, $savedSemantic)
[IO.File]::WriteAllBytes($manifestPath, $savedManifest)

$wrongWit = [Text.Encoding]::UTF8.GetString($savedWit).Replace('ordinal: u32', 'ordinal: u64')
if ($wrongWit -ceq [Text.Encoding]::UTF8.GetString($savedWit)) { throw 'WIT negative control changed nothing.' }
[IO.File]::WriteAllBytes($witPath, [Text.Encoding]::UTF8.GetBytes($wrongWit))
Rebind $second 'wit'
$null = Metadata $second
MustReject { & $pythonCommand (Join-Path $PSScriptRoot 'check-artifact.py') $WitTool $WitHash $second 2>&1 | Out-String | Write-Host; if ($LASTEXITCODE -ne 0) { throw 'WIT rejection' } } 'rebound incompatible WIT'
[IO.File]::WriteAllBytes($witPath, $savedWit)
[IO.File]::WriteAllBytes($manifestPath, $savedManifest)

Write-Host 'PASS: deterministic actual 17-role Component artifacts; metadata, nested resources, WIT and execution authority remain separate; 4 mutation controls detected.'
