$ErrorActionPreference = "Stop"
$repoRoot = Split-Path -Parent $PSScriptRoot
$casePath = Join-Path $repoRoot "conformance/cases/artifact/allocation-assurance.json"
$case = Get-Content -Raw -LiteralPath $casePath | ConvertFrom-Json

function Read-Record([string]$RelativePath, [string]$SchemaName) {
    $path = Join-Path $repoRoot $RelativePath
    $schema = Join-Path $repoRoot "spec/schemas/$SchemaName"
    if (-not (Test-Json -LiteralPath $path -SchemaFile $schema)) {
        throw "Artifact contract schema validation failed: $RelativePath"
    }
    Get-Content -Raw -LiteralPath $path | ConvertFrom-Json
}

function Test-AllocationContract($Profile, $Manifest) {
    if ($Profile.name -cne $Manifest.profile -or $Profile.edition -cne $Manifest.edition) {
        return $false
    }
    foreach ($capability in @($Manifest.capabilities)) {
        if (@($Profile.capabilities) -cnotcontains $capability) { return $false }
    }
    $bounded = @($Profile.assurance) -ccontains "bounded_resource_behavior" -or
        @($Profile.assurance) -ccontains "recoverable_resource_behavior"
    if (-not $bounded) { return $true }
    if (@($Manifest.assurance_policy) -cnotcontains "bounded_resource_behavior") {
        return $false
    }
    @($Manifest.assurance_policy) -ccontains "infallible_allocation_prohibited" -or
        @($Manifest.capabilities) -ccontains "allocator_budget"
}

$profile = Read-Record $case.profile "profile.schema.json"
$null = Read-Record $case.target "target.schema.json"
$manifest = Read-Record $case.manifest "executable-manifest.schema.json"

$targetHash = "sha256:$((Get-FileHash -Algorithm SHA256 -LiteralPath (Join-Path $repoRoot $case.target)).Hash.ToLowerInvariant())"
$lockHash = "sha256:$((Get-FileHash -Algorithm SHA256 -LiteralPath (Join-Path $repoRoot 'Cargo.lock')).Hash.ToLowerInvariant())"
$authority = Get-Content -Raw -LiteralPath (Join-Path $repoRoot "spec/spec-graph.json") | ConvertFrom-Json
if ($manifest.target_descriptor_hash -cne $targetHash -or
    $manifest.dependency_lock_hash -cne $lockHash -or
    $manifest.semantic_configuration_hash -cne $authority.semantic_configuration_hash -or
    -not (Test-Path -LiteralPath (Join-Path $repoRoot $case.source) -PathType Leaf) -or
    -not (Test-AllocationContract $profile $manifest)) {
    throw "Checked example artifact contract is stale or violates its bounded allocation policy."
}

$missing = $manifest | ConvertTo-Json -Depth 20 | ConvertFrom-Json
$missing.assurance_policy = @("bounded_resource_behavior")
if (Test-AllocationContract $profile $missing) {
    throw "Bounded artifact accepted without an allocation assurance mechanism."
}

$capabilityProfile = $profile | ConvertTo-Json -Depth 20 | ConvertFrom-Json
$capabilityProfile.capabilities = @($capabilityProfile.capabilities) + "allocator_budget"
$capabilityManifest = $missing | ConvertTo-Json -Depth 20 | ConvertFrom-Json
$capabilityManifest.capabilities = @($capabilityManifest.capabilities) + "allocator_budget"
if (-not (Test-AllocationContract $capabilityProfile $capabilityManifest)) {
    throw "Explicit allocator budget capability did not satisfy the bounded profile."
}

Write-Host "Artifact allocation assurance verified: bounded profile, prohibited infallible allocation, exact input hashes."
