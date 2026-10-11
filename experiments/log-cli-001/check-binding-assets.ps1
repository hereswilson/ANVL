# Static catalog validation, not external-function admission or a public schema.
# Literal expectations follow accepted Decision0046; no compiler JSON loader exists.
$ErrorActionPreference = 'Stop'
$catalogPath = Join-Path $PSScriptRoot '../../examples/log-analysis/log-stream-0.1/bindings.json'
$expected = @'
{"profile":"log-stream-0.1","package":"pkg:anvl-log-stream-0.1","module":"log_stream","type_source":"types.anvl","capability":"log-stream-0.1","functions":[{"name":"read_chunk","parameters":[{"name":"max","type":"u32"}],"result":"ReadResult","effects":["io"],"operation":"read_chunk"},{"name":"write_chunk","parameters":[{"name":"channel","type":"u8"},{"name":"bytes","type":"[u8; 4096]"},{"name":"used","type":"u32"}],"result":"WriteResult","effects":["io"],"operation":"write_chunk"},{"name":"flush","parameters":[{"name":"channel","type":"u8"}],"result":"FlushResult","effects":["io"],"operation":"flush"}]}
'@
function Assert-Catalog([string]$json) {
    $actual = $json | ConvertFrom-Json -AsHashtable -Depth 20 | ConvertTo-Json -Depth 20 -Compress
    if ($actual -cne $expected) { throw 'binding catalog differs from frozen logical contract' }
}
$source = Get-Content -LiteralPath $catalogPath -Raw
Assert-Catalog $source
foreach ($fault in 'missing-io', 'wrong-channel-type') {
    $changed = $source | ConvertFrom-Json -AsHashtable -Depth 20
    if ($fault -eq 'missing-io') { $changed.functions[0].effects = @() }
    else { $changed.functions[1].parameters[0].type = 'u32' }
    $rejected = $false
    try { Assert-Catalog ($changed | ConvertTo-Json -Depth 20) }
    catch {
        if ($_.Exception.Message -cne 'binding catalog differs from frozen logical contract') { throw }
        $rejected = $true
    }
    if (-not $rejected) { throw "catalog fault survived: $fault" }
    "detected catalog fault: $fault"
}
Assert-Catalog $source
'binding catalog matches all three frozen operations; no live binding claimed'
