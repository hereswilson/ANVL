param(
    [Parameter(Mandatory)][ValidateSet('x86_64','aarch64')][string]$BuilderHost,
    [Parameter(Mandatory)][ValidateSet('x86_64','aarch64')][string]$RuntimeHost,
    [Parameter(Mandatory)][string]$Commit,
    [Parameter(Mandatory)][string]$SubjectDirectory,
    [Parameter(Mandatory)][string]$HostDirectory,
    [Parameter(Mandatory)][string]$Output
)
$ErrorActionPreference = 'Stop'
$repoRoot = Split-Path -Parent (Split-Path -Parent $PSScriptRoot)
Set-Location $repoRoot
. (Join-Path $repoRoot 'tools/portable-hardware.ps1')
$build = Get-Content -Raw -LiteralPath (Join-Path $SubjectDirectory 'build-record.json') | ConvertFrom-Json
if ($build.schema -cne 'anvl-portable-build-record/1' -or $build.builder_host -cne $BuilderHost -or $build.commit -cne $Commit) { throw 'Downloaded build record is not the requested subject.' }
$sourceArchitecture = Get-Content -Raw -LiteralPath (Join-Path $SubjectDirectory 'architecture.json') | ConvertFrom-Json
Assert-AnvlNativeArchitecture -Manifest $sourceArchitecture -ExpectedHost $BuilderHost -Commit $Commit
$runtimeArchitecturePath = Join-Path (Split-Path -Parent $Output) 'runtime-architecture.json'
& (Join-Path $PSScriptRoot 'write-architecture.ps1') -HostId $RuntimeHost -Commit $Commit -Worker (Join-Path $HostDirectory 'runtime/anvl-portability-runner') -Output $runtimeArchitecturePath
if ($LASTEXITCODE -ne 0) { throw 'Runtime architecture validation failed.' }
$runtimeArchitecture = Get-Content -Raw -LiteralPath $runtimeArchitecturePath | ConvertFrom-Json

$core = Get-AnvlArtifactRecord -Path (Join-Path $SubjectDirectory 'core') -Projection restricted-core
$component = Get-AnvlArtifactRecord -Path (Join-Path $SubjectDirectory 'component') -Projection component
& (Join-Path $HostDirectory 'runtime/anvl-wasm') observe examples/m2-arithmetic.anvl 42
if ($LASTEXITCODE -ne 0) { throw 'Source, SSA, and portable decoding observation disagreed.' }
$enginePath = Join-Path (Split-Path -Parent $Output) 'engines.json'
& (Join-Path $HostDirectory 'runtime/anvl-portability-runner') (Join-Path $SubjectDirectory 'core/payload') | Set-Content -LiteralPath $enginePath -Encoding utf8NoBOM
if ($LASTEXITCODE -ne 0) { throw 'Wasmtime/Wasmi crossing failed.' }
$v8Path = Join-Path (Split-Path -Parent $Output) 'v8.json'
& node (Join-Path $PSScriptRoot 'execute-core.cjs') (Join-Path $SubjectDirectory 'core/payload') $v8Path
if ($LASTEXITCODE -ne 0) { throw 'V8 crossing failed.' }
& (Join-Path $PSScriptRoot 'prepare-component-host.ps1')
if ($LASTEXITCODE -ne 0) { throw 'Pinned Component host preparation failed.' }
$componentPath = Join-Path (Split-Path -Parent $Output) 'component.json'
& python3 (Join-Path $PSScriptRoot 'execute-component-artifact.py') (Join-Path $SubjectDirectory 'component') $componentPath
if ($LASTEXITCODE -ne 0) { throw 'Wasmtime Component crossing failed.' }

$engine, $v8, $componentRun = @($enginePath, $v8Path, $componentPath) | ForEach-Object { Get-Content -Raw -LiteralPath $_ | ConvertFrom-Json }
if ($engine.status -cne 'passed' -or $v8.status -cne 'passed' -or $componentRun.status -cne 'passed') { throw 'A runtime did not report success.' }
if ($engine.payload_sha256 -cne $core.payload_sha256 -or $v8.payload_sha256 -cne $core.payload_sha256 -or $componentRun.payload_sha256 -cne $component.payload_sha256) { throw 'A runtime executed a substituted payload.' }
$observations = @($engine.observation_sha256, $v8.observation_sha256, $componentRun.observation_sha256)
if (@($observations | Sort-Object -Unique).Count -ne 1) { throw 'Complete crossing observations disagree.' }
$observation = $observations[0]
[ordered]@{
    schema = 'anvl-portable-cross-result/1'; status = 'passed'; commit = $Commit
    builder_host = $BuilderHost; runtime_host = $RuntimeHost
    core_payload_sha256 = $core.payload_sha256; component_payload_sha256 = $component.payload_sha256
    oracles = [ordered]@{ source = $observation; independent = $observation; ssa = $observation; wasmtime = $observation; wasmi = $observation }
    component_wasmtime = $observation; v8 = $observation; runtime_architecture = $runtimeArchitecture
} | ConvertTo-Json -Depth 20 | Set-Content -LiteralPath $Output -Encoding utf8NoBOM
