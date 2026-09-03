$ErrorActionPreference = 'Stop'
. (Join-Path $PSScriptRoot 'test-contract.ps1')
# Post-green adversarial review found that regex $ permits a final newline.
# Keep the initial corpus intact; this extension has its own recorded red/green.
Reject 'newline producer version' { param($f) $f.manifest.producer.version = "0.4.1`n" } 'schema'
Reject 'newline lineage digest' {
    param($f) $f.manifest.predecessor = (Digest (Bytes 'prior')) + "`n"; $f.manifest.rollback = Digest (Bytes 'rollback')
} 'schema'
Reject 'newline binding digest' { param($f) $f.manifest.bindings.source.sha256 += "`n" } 'schema'
Reject 'newline authority digest' { param($f) $f.manifest.specification_graph_hash += "`n" } 'schema'
Write-Host 'Portable identity extension verified: 4 exact-string regression cases.'
