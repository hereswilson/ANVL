param(
    [Parameter(Mandatory)][ValidateSet('C0', 'C2')][string]$Condition,
    [Parameter(Mandatory)][string]$Requests,
    [Parameter(Mandatory)][string]$OutputDirectory
)
$ErrorActionPreference = 'Stop'
# Experiment-only: replay a bounded prefix, never forward authority-bearing tools.
$root = (Resolve-Path (Join-Path $PSScriptRoot '../..')).Path
$output = [IO.Path]::GetFullPath($OutputDirectory, $root)
$allowedRoot = Join-Path $root 'target/agent-workflow-closure-001'
if (-not $output.StartsWith($allowedRoot + [IO.Path]::DirectorySeparatorChar, [StringComparison]::OrdinalIgnoreCase)) { throw 'output must be a new pilot target subdirectory' }
if (Test-Path -LiteralPath $output) { throw 'refuse to overwrite a prior relay attempt' }
$calls = @(Get-Content -Raw -LiteralPath $Requests | ConvertFrom-Json -Depth 20)
if ($calls.Count -gt 8) { throw 'logical call budget exceeded' }
$allowed = @('anvl_check')
if ($Condition -eq 'C2') { $allowed += @('anvl_patch_propose', 'anvl_patch_validate') }
foreach ($call in $calls) {
    if ($call.name -notin $allowed) { throw 'unapproved tool request' }
    $keys = @($call.arguments.PSObject.Properties.Name | Sort-Object)
    $expected = switch ($call.name) { anvl_check { @('source') }; anvl_patch_propose { @('candidate_source', 'declared_actions') }; anvl_patch_validate { @('proposal_handle') } }
    if (($keys -join ',') -cne ($expected -join ',')) { throw 'unexpected tool argument shape' }
    if ($call.name -eq 'anvl_check' -and ($call.arguments.source -isnot [string] -or [Text.Encoding]::UTF8.GetByteCount($call.arguments.source) -gt 65536)) { throw 'source outside current CLI profile' }
}
$null = New-Item -ItemType Directory -Path $output
$prefix = @('{"jsonrpc":"2.0","id":0,"method":"initialize","params":{}}')
$results = @()
$index = 0
foreach ($call in $calls) {
    $index++
    if ($call.name -eq 'anvl_check') {
        $sourcePath = Join-Path $output "check-$index.anvl"
        # Generated compiler input, retained byte-for-byte from the relayed source.
        [IO.File]::WriteAllText($sourcePath, $call.arguments.source, [Text.UTF8Encoding]::new($false))
        $diagnostics = @(& (Join-Path $root 'target/debug/anvl.exe') check $sourcePath --admission-budget 100000,10000,128 2>&1 | ForEach-Object { "$_" })
        $checkExit = $LASTEXITCODE
        $results += @{index=$index;name=$call.name;result=@{build_accepted=($checkExit -eq 0);exit_code=$checkExit;diagnostics=$diagnostics;scope='current source-to-checked-SSA CLI profile'}}
    } else {
        $prefix += @{jsonrpc='2.0';id=$index;method='tools/call';params=$call} | ConvertTo-Json -Depth 20 -Compress
    }
}
if ($prefix.Count -gt 1) {
    $wire = @($prefix | & (Join-Path $root 'target/debug/anvl-benchmark-mcp.exe') --condition $Condition --source (Join-Path $root 'examples/telemetry-validation/validator.anvl') --oracle (Join-Path $PSScriptRoot 'pilot-host-oracle.json') --audit (Join-Path $output 'adapter-audit.json') --admission-budget 100000,10000,128)
    if ($LASTEXITCODE -ne 0) { throw 'adapter failed' }
    $wire | Set-Content -LiteralPath (Join-Path $output 'adapter-output.jsonl')
    foreach ($line in $wire) {
        $response = $line | ConvertFrom-Json -Depth 30
        if ($response.id -ne 0) { $results += @{index=$response.id;name=$calls[$response.id - 1].name;response=$response} }
    }
}
$results | Sort-Object index | ConvertTo-Json -Depth 30 | Tee-Object -FilePath (Join-Path $output 'results.json')
