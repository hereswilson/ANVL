# Component metadata admission only. Not byte validation, provenance authentication or a host grant.
. (Join-Path $PSScriptRoot 'portable-contract.ps1')

function Test-AnvlComponentContract {
    [CmdletBinding()]
    param(
        [Parameter(Mandatory)][AllowEmptyCollection()][byte[]]$Envelope,
        [Parameter(Mandatory)][Collections.IDictionary]$Inputs,
        [Parameter(Mandatory)][ValidatePattern('^sha256:[0-9a-f]{64}$')][string]$ExpectedGraphHash,
        [Parameter(Mandatory)][ValidatePattern('^sha256:[0-9a-f]{64}$')][string]$ExpectedConfigurationHash
    )
    $manifest = Read-AnvlPortableMetadata $Envelope 'm2-component-artifact.schema.json'
    Test-AnvlPortableBindings $manifest $Inputs $ExpectedGraphHash $ExpectedConfigurationHash
    $target = Read-AnvlPortableMetadata $Inputs['target'] 'm2-component-target.schema.json'
    $profile = Read-AnvlPortableMetadata $Inputs['profile'] 'm2-component-profile.schema.json'
    $adapter = Read-AnvlPortableMetadata $Inputs['adapter_configuration'] 'm2-component-adapter.schema.json'
    if ($manifest.target -cne $target.name -or $manifest.profile -cne $profile.name -or
        $manifest.edition -cne $profile.edition -or $manifest.projection -cne $profile.projection -or
        $manifest.pointer_width -ne $target.pointer_width -or $manifest.component_adapter -cne $adapter.name -or
        $profile.component_adapter -cne $adapter.name -or $target.calling_convention -cne $adapter.name) {
        throw 'M2 Component descriptor identity mismatch.'
    }
    # Closed zero-or-one arrays: exact ordinal agreement, never prefix/substring matching.
    foreach ($field in @('capabilities', 'imports')) {
        if ($manifest[$field].Count -ne $profile[$field].Count -or
            ($manifest[$field].Count -eq 1 -and $manifest[$field][0] -cne $profile[$field][0])) {
            throw "M2 Component $field mismatch."
        }
    }
    if ($manifest.capabilities.Count -ne $manifest.imports.Count) { throw 'M2 Component capability/import closure mismatch.' }
    if ($manifest.imports.Count -gt 0 -and ($profile.limits.host_requests -eq 0 -or $profile.limits.host_trace_bytes -eq 0)) {
        throw 'M2 Component host budget is unavailable.'
    }
    foreach ($field in $manifest.resources.Keys) {
        if ($manifest.resources[$field] -gt $profile.limits[$field]) { throw "M2 Component resource limit exceeded: $field" }
    }
    if ($manifest.resources.component_bytes -ne $Inputs['payload'].Length) { throw 'M2 Component declared byte count mismatch.' }
    if (($null -eq $manifest.predecessor) -ne ($null -eq $manifest.rollback)) { throw 'M2 Component lineage identities must both be explicit or both absent.' }
    [ordered]@{
        status = 'metadata-bindings-valid'
        artifact_hash = 'sha256:' + [Convert]::ToHexString([Security.Cryptography.SHA256]::HashData($Envelope)).ToLowerInvariant()
        execution_authorized = $false
        resource_counts_verified = $false # The independent nested-byte validator must recompute these.
    }
}
