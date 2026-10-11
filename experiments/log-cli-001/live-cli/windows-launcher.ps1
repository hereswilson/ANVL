param([Parameter(Mandatory)][string]$RequestPath)
$ErrorActionPreference = 'Stop'
# Parent supplies DEVNULL for helper stdio; application streams are explicit
# inherited handles. User options are JSON data, never PowerShell expressions.
try {
    if (-not $IsWindows -or [IntPtr]::Size -ne 8) { throw 'Unsupported host' }
    $requestFile = Get-Item -LiteralPath $RequestPath
    if ($requestFile.Length -gt 131072 -or $requestFile.PSIsContainer -or
        ($requestFile.Attributes -band [IO.FileAttributes]::ReparsePoint)) { throw 'Invalid request file' }
    $utf8 = [Text.UTF8Encoding]::new($false, $true)
    $request = [IO.File]::ReadAllText($requestFile.FullName, $utf8) | ConvertFrom-Json -AsHashtable
    if ($request.Count -ne 3 -or -not $request.ContainsKey('arguments') -or
        -not $request.ContainsKey('handles') -or -not $request.ContainsKey('cwd') -or
        $request.arguments -isnot [array] -or $request.handles -isnot [array] -or
        $request.handles.Count -ne 3 -or $request.cwd -isnot [string]) { throw 'Invalid request' }
    foreach ($argument in $request.arguments) {
        if ($argument -isnot [string] -or $argument.Contains([char]0)) { throw 'Invalid argument' }
    }
    foreach ($handle in $request.handles) {
        if (($handle -isnot [int] -and $handle -isnot [long]) -or $handle -le 0) { throw 'Invalid handle' }
    }
    Add-Type -Path "$PSScriptRoot/windows-supervisor.cs"
    $worker = [IO.Path]::GetFullPath("$PSScriptRoot/../../../target/release/examples/anvl-log-worker.exe")
    $report = [Anvl.LogCli.WindowsSupervisor]::Run($worker, [string[]]$request.arguments,
        [IntPtr]::new([long]$request.handles[0]), [IntPtr]::new([long]$request.handles[1]),
        [IntPtr]::new([long]$request.handles[2]), 1073741824, 60000, $request.cwd)
    $bytes = $utf8.GetBytes(($report | ConvertTo-Json -Compress))
    if ($bytes.Length -gt 16384) { throw 'Oversize report' }
    $stream = [IO.File]::Open((Join-Path $requestFile.DirectoryName 'native.json'), 'CreateNew', 'Write', 'None')
    try { $stream.Write($bytes); $stream.Flush() } finally { $stream.Dispose() }
    exit 0 # Supervision completed; Python must still validate ANVL completion.
} catch { exit 125 }
