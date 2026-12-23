#requires -Version 7.3
# pwsh -NoProfile -File ./run.ps1 csv $build $imageSha $manifestSha $inputFile $newOutput
[CmdletBinding(PositionalBinding=$false)]
param(
    [Parameter(Mandatory, Position=0)][ValidateSet('csv','log')][string]$App,
    [Parameter(Mandatory, Position=1)][string]$BuildDirectory,
    [Parameter(Mandatory, Position=2)][string]$ImageSha,
    [Parameter(Mandatory, Position=3)][string]$ManifestSha,
    [Parameter(Mandatory, Position=4)][string]$InputFile,
    [Parameter(Mandatory, Position=5)][string]$OutputDirectory
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'
try {
    if (!$IsWindows -or ('Anvl.PrivateStream.WindowsSupervisor' -as [type])) {
        throw 'Use a fresh Windows x64 PowerShell process.'
    }
    Add-Type -LiteralPath (Join-Path $PSScriptRoot 'windows-supervisor.cs')
    $report = [Anvl.PrivateStream.WindowsSupervisor]::RunStream(
        $App, $BuildDirectory, $ImageSha, $ManifestSha, $InputFile, $OutputDirectory)
    $code = (ConvertFrom-Json -InputObject $report).ExitCode
    if (($code -isnot [long] -and $code -isnot [int]) -or $code -notin 0,2,4,5,125) { throw 'Invalid stream outcome.' }
    [Console]::WriteLine($report)
    exit $code
} catch {
    [Console]::Error.WriteLine($_.Exception.GetBaseException().Message)
    exit 125
}
