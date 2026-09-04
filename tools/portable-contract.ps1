# Internal M2 metadata checker. Never executes, resolves paths/URLs, or authenticates content.
function Read-AnvlPortableMetadata([byte[]]$Bytes, [string]$SchemaName) {
    if ($null -eq $Bytes -or $Bytes.Length -gt 65536) { throw 'M2 metadata byte limit exceeded.' }
    if ($Bytes.Length -ge 3 -and $Bytes[0] -eq 239 -and $Bytes[1] -eq 187 -and $Bytes[2] -eq 191) {
        throw 'M2 metadata BOM is forbidden.'
    }
    try { $json = [Text.UTF8Encoding]::new($false, $true).GetString($Bytes) }
    catch { throw 'M2 metadata is not valid UTF-8.' }
    $options = [Text.Json.JsonDocumentOptions]::new()
    $options.MaxDepth = 32
    $document = $null
    try {
        $document = [Text.Json.JsonDocument]::Parse($json, $options)
        $pending = [Collections.Generic.Stack[Text.Json.JsonElement]]::new()
        $pending.Push($document.RootElement)
        while ($pending.Count -gt 0) {
            $element = $pending.Pop()
            switch ($element.ValueKind) {
                Object {
                    $names = [Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)
                    foreach ($property in $element.EnumerateObject()) {
                        if (-not $names.Add($property.Name)) { throw 'duplicate JSON member' }
                        $pending.Push($property.Value)
                    }
                }
                Array { foreach ($item in $element.EnumerateArray()) { $pending.Push($item) } }
                String { $null = $element.GetString() } # Also rejects invalid escaped UTF-16.
            }
        }
    }
    catch { throw "M2 metadata JSON rejected: $($_.Exception.Message)" }
    finally { if ($null -ne $document) { $document.Dispose() } }
    $schemaPath = Join-Path $PSScriptRoot "../spec/schemas/$SchemaName"
    if (-not (Test-Json -Json $json -SchemaFile $schemaPath -ErrorAction SilentlyContinue)) {
        throw "M2 metadata schema rejected: $SchemaName"
    }
    ConvertFrom-Json -InputObject $json -AsHashtable -Depth 32
}

function Test-AnvlPortableBindings($manifest, [Collections.IDictionary]$Inputs, [string]$ExpectedGraphHash, [string]$ExpectedConfigurationHash) {
    if ($manifest.specification_graph_hash -cne $ExpectedGraphHash -or $manifest.semantic_configuration_hash -cne $ExpectedConfigurationHash) {
        throw 'M2 authority does not match caller-pinned authority.'
    }
    $roles = [Collections.Generic.HashSet[string]]::new([string[]]@($manifest.bindings.Keys), [StringComparer]::Ordinal)
    if ($Inputs.Count -ne $roles.Count -or -not $roles.SetEquals([string[]]@($Inputs.Keys))) {
        throw 'M2 input roles must exactly match the envelope.'
    }
    [long]$total = 0
    # Check all local tool budgets before hashing or parsing any referenced metadata.
    foreach ($role in $roles) {
        $bytes = $Inputs[$role]
        $limit = if ($role -ceq 'producer') { 8388608 } else { 4194304 }
        if ($bytes -isnot [byte[]] -or $bytes.Length -gt $limit) { throw "M2 input byte limit/type rejected: $role" }
        $total += $bytes.Length
        if ($total -gt 16777216) { throw 'M2 total input byte limit exceeded.' }
    }
    foreach ($role in $roles) {
        $bytes = $Inputs[$role]
        $binding = $manifest.bindings[$role]
        if ($binding.bytes -ne $bytes.Length) { throw "M2 binding byte count mismatch: $role" }
        $hash = 'sha256:' + [Convert]::ToHexString([Security.Cryptography.SHA256]::HashData($bytes)).ToLowerInvariant()
        if ($hash -cne $binding.sha256) { throw "M2 binding digest mismatch: $role" }
    }
}

function Test-AnvlPortableContract {
    [CmdletBinding()]
    param(
        [Parameter(Mandatory)][AllowEmptyCollection()][byte[]]$Envelope,
        [Parameter(Mandatory)][Collections.IDictionary]$Inputs,
        [Parameter(Mandatory)][ValidatePattern('^sha256:[0-9a-f]{64}$')][string]$ExpectedGraphHash,
        [Parameter(Mandatory)][ValidatePattern('^sha256:[0-9a-f]{64}$')][string]$ExpectedConfigurationHash
    )
    $manifest = Read-AnvlPortableMetadata $Envelope 'm2-artifact.schema.json'
    Test-AnvlPortableBindings $manifest $Inputs $ExpectedGraphHash $ExpectedConfigurationHash
    $target = Read-AnvlPortableMetadata $Inputs['target'] 'm2-target.schema.json'
    $profile = Read-AnvlPortableMetadata $Inputs['profile'] 'm2-profile.schema.json'
    if ($manifest.target -cne $target.name -or $manifest.profile -cne $profile.name -or
        $manifest.edition -cne $profile.edition -or $manifest.projection -cne $profile.projection) {
        throw 'M2 descriptor identity mismatch.'
    }
    if ($manifest.pointer_width -ne $target.pointer_width) { throw 'M2 target pointer width mismatch.' }
    if ($Inputs['payload'].Length -gt $profile.limits.module_bytes) { throw 'M2 module byte limit exceeded.' }
    if (($null -eq $manifest.predecessor) -ne ($null -eq $manifest.rollback)) { throw 'M2 lineage identities must both be explicit or both absent.' }
    [ordered]@{
        status = 'metadata-bindings-valid'
        artifact_hash = 'sha256:' + [Convert]::ToHexString([Security.Cryptography.SHA256]::HashData($Envelope)).ToLowerInvariant()
        execution_authorized = $false
    }
}
