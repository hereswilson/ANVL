# Trusted local evidence directories; publication never replaces an existing name.
function Write-NewRunnerRecord([string]$Path, [string]$Text) {
    $parent = Split-Path -Parent ([IO.Path]::GetFullPath($Path))
    $staged = Join-Path $parent ('.runner-' + [guid]::NewGuid().ToString('N') + '.tmp')
    try {
        $stream = [IO.File]::Open($staged, 'CreateNew', 'Write', 'None')
        try { $stream.Write([Text.UTF8Encoding]::new($false).GetBytes($Text)) }
        finally { $stream.Dispose() }
        New-Item -ItemType HardLink -Path $Path -Value $staged -ErrorAction Stop | Out-Null
    } finally { Remove-Item -LiteralPath $staged -Force -ErrorAction Stop }
}

function Assert-RunnerRecord([string]$Json, [string[]]$Command, [string]$Cwd,
    [Collections.IDictionary]$Environment, [int]$RunnerExit) {
    if (-not (Test-Json -Json $Json -SchemaFile "$PSScriptRoot/../spec/schemas/command-result.schema.json" -ErrorAction Stop)) {
        throw 'Invalid runner record schema.'
    }
    $result = $Json | ConvertFrom-Json -AsHashtable
    # Rust canonicalize uses extended-length paths on Windows. Compare the
    # same full local name; Linux wrappers supply their exact absolute names.
    $actualCommand = @($result.argv)
    $expectedCommand = @($Command)
    $actualCommand[0] = $actualCommand[0] -replace '^\\\\\?\\', ''
    $actualCwd = $result.cwd -replace '^\\\\\?\\', ''
    if ($Cwd -match '^[A-Za-z]:') {
        $expectedCommand[0] = [IO.Path]::GetFullPath($expectedCommand[0])
        $Cwd = [IO.Path]::GetFullPath($Cwd)
    }
    if ([IO.File]::Exists($expectedCommand[0])) {
        $target = [IO.FileInfo]::new($expectedCommand[0]).ResolveLinkTarget($true)
        if ($null -ne $target) { $expectedCommand[0] = $target.FullName }
    }
    if ($result.runner_version -cne '0.0.0' -or $result.timeout_ms -ne 60000 -or
        $result.max_output_bytes -ne 1048576 -or $actualCwd -cne $Cwd -or
        (ConvertTo-Json -InputObject $actualCommand -Compress) -cne (ConvertTo-Json -InputObject $expectedCommand -Compress) -or
        $result.environment.Count -ne $Environment.Count) { throw 'Runner record does not bind this invocation.' }
    foreach ($key in $Environment.Keys) {
        if (-not $result.environment.ContainsKey($key) -or $result.environment[$key] -cne $Environment[$key]) {
            throw 'Runner record environment mismatch.'
        }
    }
    foreach ($name in @('stdout', 'stderr')) {
        $stream = $result[$name]
        $bytes = [Convert]::FromBase64String($stream.data)
        if ($bytes.Length -ne $stream.captured_byte_count -or $bytes.Length -gt 1048576 -or
            [Convert]::ToBase64String($bytes) -cne $stream.data -or $stream.truncated) {
            throw 'Incomplete or inconsistent runner capture.'
        }
    }
    if ($result.status -eq 'exited') {
        if ($null -eq $result.exit_code -or $null -ne $result.error -or $RunnerExit -ne $result.exit_code) {
            throw 'Runner child/outer exit mismatch.'
        }
    } elseif ($result.status -ne 'timed_out' -or $RunnerExit -ne 124 -or
        $null -ne $result.exit_code -or $null -ne $result.error) {
        throw 'Incomplete runner invocation.'
    }
    return $result
}
