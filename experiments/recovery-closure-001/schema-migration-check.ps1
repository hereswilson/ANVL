$ErrorActionPreference = 'Stop'
$repo = Split-Path -Parent (Split-Path -Parent $PSScriptRoot)
$old = Get-Content -Raw (Join-Path $repo 'spec/schemas/protocol-limits.schema.json') | ConvertFrom-Json -AsHashtable
$new = Get-Content -Raw (Join-Path $repo 'spec/schemas/protocol-limits-v2.schema.json') | ConvertFrom-Json -AsHashtable
foreach ($name in @('max_retained_cancellations', 'max_applied_transactions')) {
    if ($old.properties.Contains($name)) { throw "Old limits family was redefined: $name" }
    if ($name -cnotin $new.required -or $new.properties[$name].minimum -ne 1) { throw "Missing positive required limit: $name" }
}
$payload = Get-Content -Raw (Join-Path $repo 'spec/schemas/protocol-payloads-v2.schema.json') | ConvertFrom-Json -AsHashtable
if ($payload.properties.schema.const -cne 'anvl-protocol-payloads/2') { throw 'Wrong payload family' }
$proposal = $payload['$defs'].patch_propose_result.properties.proposal
if ($proposal.properties.schema.const -cne 'anvl-transaction-proposal/3') { throw 'Wrong proposal family' }
if ($proposal.properties.context.properties.protocol_version.const -cne '0.4.2') { throw 'Wrong protocol version' }
if ($payload['$defs'].slice_result.properties.schema.const -cne 'anvl-protocol-response/2') { throw 'Unversioned response envelope' }
Write-Output 'New required limits, protocol context, proposal and response families verified; old limits remain unchanged.'
