param([switch]$PrintSbom, [switch]$UpdateSbom)
$ErrorActionPreference = "Stop"
$repoRoot = Split-Path -Parent $PSScriptRoot

$metadataText = (& cargo metadata --locked --offline --format-version 1 --features anvl-elaborate/cli) -join "`n"
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
$metadata = $metadataText | ConvertFrom-Json
$workspaceIds = [Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)
$metadata.workspace_members | ForEach-Object { $null = $workspaceIds.Add([string]$_) }
foreach ($package in $metadata.packages | Where-Object { $workspaceIds.Contains([string]$_.id) }) {
    if ($package.license -cne "Apache-2.0") {
        throw "Workspace package $($package.name) does not inherit Apache-2.0."
    }
}

$hostPackage = @($metadata.packages | Where-Object name -CEQ "anvl-host")
if ($hostPackage.Count -ne 1) { throw "Cargo metadata does not contain exactly one anvl-host package." }
$base64Dependency = @($hostPackage[0].dependencies | Where-Object { $_.name -CEQ "base64" -and $null -eq $_.kind })
$wasmiDependency = @($hostPackage[0].dependencies | Where-Object { $_.name -CEQ "wasmi" -and $null -eq $_.kind })
if ($base64Dependency.Count -ne 1 -or $base64Dependency[0].uses_default_features -or
    (@($base64Dependency[0].features | Sort-Object) -join ',') -cne 'std') {
    throw "Base64 must use only its safe scalar std feature surface."
}
$requiredWasmiFeatures = @("auto-dispatch", "extra-checks", "prefer-btree-collections", "std", "validate")
if ($wasmiDependency.Count -ne 1 -or $wasmiDependency[0].uses_default_features -or
    (@($wasmiDependency[0].features | Sort-Object) -join ',') -cne ($requiredWasmiFeatures -join ',')) {
    throw "Wasmi must retain its explicit validated deterministic feature surface."
}

$licensePath = Join-Path $repoRoot "LICENSE"
if (-not (Test-Path -LiteralPath $licensePath -PathType Leaf) -or
    (Get-Content -Raw -LiteralPath $licensePath) -notmatch "Apache License\s+Version 2\.0") {
    throw "The Apache-2.0 license text is missing."
}
foreach ($required in @("SECURITY.md", ".github/dependabot.yml")) {
    if (-not (Test-Path -LiteralPath (Join-Path $repoRoot $required) -PathType Leaf)) {
        throw "Missing supply-chain policy: $required"
    }
}

$dependabot = Get-Content -Raw -LiteralPath (Join-Path $repoRoot ".github/dependabot.yml")
if ($dependabot -notmatch 'package-ecosystem:\s*"cargo"' -or $dependabot -notmatch 'interval:\s*"weekly"') {
    throw "Dependabot must configure weekly Cargo version updates."
}

foreach ($workflow in Get-ChildItem -File -LiteralPath (Join-Path $repoRoot ".github/workflows") -Filter "*.yml") {
    foreach ($match in [regex]::Matches((Get-Content -Raw -LiteralPath $workflow.FullName), 'uses:\s*[^@\s]+@([^\s#]+)')) {
        if ($match.Groups[1].Value -cnotmatch '^[0-9a-f]{40}$') {
            throw "Workflow dependency is not pinned to an immutable commit: $($workflow.Name)"
        }
    }
}

$lockText = Get-Content -Raw -LiteralPath (Join-Path $repoRoot "Cargo.lock")
$checksums = @{}
foreach ($block in [regex]::Split($lockText, '(?m)^\[\[package\]\]\r?\n') | Select-Object -Skip 1) {
    $name = [regex]::Match($block, '(?m)^name = "([^"]+)"\r?$').Groups[1].Value
    $version = [regex]::Match($block, '(?m)^version = "([^"]+)"\r?$').Groups[1].Value
    $source = [regex]::Match($block, '(?m)^source = "([^"]+)"\r?$').Groups[1].Value
    $checksum = [regex]::Match($block, '(?m)^checksum = "([0-9a-f]{64})"\r?$').Groups[1].Value
    if ($source) {
        if ($source -cne "registry+https://github.com/rust-lang/crates.io-index" -or -not $checksum) {
            throw "External package $name $version is not registry-and-checksum locked."
        }
        $checksums["$name@$version"] = $checksum
    }
}

$external = @($metadata.packages | Where-Object source | Sort-Object name, version)
$packages = [Collections.Generic.List[object]]::new()
$packages.Add([ordered]@{
    name = "ANVL"
    SPDXID = "SPDXRef-Package-ANVL"
    versionInfo = "0.0.0"
    downloadLocation = "NOASSERTION"
    filesAnalyzed = $false
    licenseConcluded = "Apache-2.0"
    licenseDeclared = "Apache-2.0"
    copyrightText = "NOASSERTION"
})
foreach ($package in $external) {
    $key = "$($package.name)@$($package.version)"
    $checksum = $checksums[$key]
    if (-not $checksum) { throw "Cargo metadata package is absent from the lockfile: $key" }
    $id = "SPDXRef-Package-$($package.name)-$($package.version)" -replace '[^A-Za-z0-9.-]', '-'
    $packages.Add([ordered]@{
        name = [string]$package.name
        SPDXID = $id
        versionInfo = [string]$package.version
        downloadLocation = "https://crates.io/crates/$($package.name)/$($package.version)"
        filesAnalyzed = $false
        checksums = @([ordered]@{ algorithm = "SHA256"; checksumValue = $checksum })
        licenseConcluded = "NOASSERTION"
        licenseDeclared = if ($package.license) { [string]$package.license } else { "NOASSERTION" }
        copyrightText = "NOASSERTION"
        externalRefs = @([ordered]@{ referenceCategory = "PACKAGE-MANAGER"; referenceType = "purl"; referenceLocator = "pkg:cargo/$($package.name)@$($package.version)" })
    })
}
$relationships = @([ordered]@{ spdxElementId = "SPDXRef-DOCUMENT"; relationshipType = "DESCRIBES"; relatedSpdxElement = "SPDXRef-Package-ANVL" })
foreach ($package in $packages | Select-Object -Skip 1) {
    $relationships += [ordered]@{ spdxElementId = "SPDXRef-Package-ANVL"; relationshipType = "DEPENDS_ON"; relatedSpdxElement = $package.SPDXID }
}
$lockHash = (Get-FileHash -Algorithm SHA256 -LiteralPath (Join-Path $repoRoot "Cargo.lock")).Hash.ToLowerInvariant()
$document = [ordered]@{
    spdxVersion = "SPDX-2.3"
    dataLicense = "CC0-1.0"
    SPDXID = "SPDXRef-DOCUMENT"
    name = "ANVL Cargo.lock SBOM"
    documentNamespace = "https://anvl.dev/spdx/cargo-lock/sha256-$lockHash"
    creationInfo = [ordered]@{ created = "2026-09-02T00:00:00Z"; creators = @("Tool: tools/supply-chain-check.ps1") }
    packages = $packages
    relationships = $relationships
}
$generated = $document | ConvertTo-Json -Depth 20 -Compress
if ($PrintSbom) {
    Write-Output $generated
    exit 0
}

$sbomPath = Join-Path $repoRoot "supply-chain/sbom.spdx.json"
if ($UpdateSbom) {
    [IO.File]::WriteAllText($sbomPath, $generated + "`n", [Text.UTF8Encoding]::new($false))
}
if (-not (Test-Path -LiteralPath $sbomPath -PathType Leaf)) {
    throw "Missing deterministic SPDX SBOM."
}
$actual = Get-Content -Raw -LiteralPath $sbomPath
$normalize = { param($text) ($text -replace "`r`n", "`n").TrimEnd() }
if ((& $normalize $actual) -cne (& $normalize $generated)) {
    throw "SPDX SBOM is stale; run tools/supply-chain-check.ps1 -PrintSbom and apply the generated file."
}

Write-Host "Supply-chain metadata verified: Apache-2.0 workspace, $($external.Count) checksum-locked external packages, pinned workflow actions, configured weekly version updates, deterministic SPDX SBOM; no advisory scan performed."
