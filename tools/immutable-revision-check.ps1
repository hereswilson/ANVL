[CmdletBinding()]
param(
    [Parameter(Mandatory = $true)]
    [string]$Revision,
    [string]$Descendant = "HEAD"
)

$ErrorActionPreference = "Stop"
if ($Revision -cnotmatch '^[0-9a-f]{40}$') {
    throw "Revision must be one full lowercase Git commit hash."
}
if ($Descendant -cnotmatch '^(?:HEAD|[0-9a-f]{40})$') {
    throw "Descendant must be HEAD or one full lowercase Git commit hash."
}

$repoRoot = Split-Path -Parent $PSScriptRoot
Push-Location $repoRoot
try {
    & git cat-file -e "$Revision^{commit}" 2>$null
    if ($LASTEXITCODE -ne 0) {
        throw "Revision does not identify an available Git commit."
    }
    & git cat-file -e "$Descendant^{commit}" 2>$null
    if ($LASTEXITCODE -ne 0) {
        throw "Descendant does not identify an available Git commit."
    }
    & git merge-base --is-ancestor $Revision $Descendant
    if ($LASTEXITCODE -ne 0) {
        throw "Revision is not an ancestor of the closure record."
    }
}
finally {
    Pop-Location
}

Write-Host "Immutable result revision verified: $Revision."
