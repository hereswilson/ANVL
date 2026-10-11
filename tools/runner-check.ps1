$ErrorActionPreference = "Stop"
$repoRoot = Split-Path -Parent $PSScriptRoot
$schemaPath = Join-Path $repoRoot "spec/schemas/command-result.schema.json"
$pwshPath = (Get-Command pwsh -ErrorAction Stop).Source

function Invoke-RunnerCase([string[]]$RunnerOptions, [string]$Script, [int]$ExpectedExitCode) {
    $cargoArguments = @("run", "--quiet", "--package", "anvl-runner", "--") +
        $RunnerOptions + @("--", $pwshPath, "-NoProfile", "-Command", $Script)
    $output = @(& cargo @cargoArguments)
    if ($LASTEXITCODE -ne $ExpectedExitCode) {
        throw "Runner exit mismatch: expected $ExpectedExitCode, received $LASTEXITCODE."
    }
    $json = $output -join "`n"
    if (-not (Test-Json -Json $json -SchemaFile $schemaPath)) {
        throw "Runner output does not match command-result.schema.json."
    }
    [pscustomobject]@{ Json = $json; Value = $json | ConvertFrom-Json }
}

$successOptions = @(
    "--cwd", $repoRoot,
    "--env", "ANVL_RUNNER_TEST=ok",
    "--timeout-ms", "5000",
    "--max-output-bytes", "1024",
    "--schema-version", "0.4.1"
)
$successScript = '[Console]::Out.Write($env:ANVL_RUNNER_TEST + "|" + $env:ANVL_INHERITED_SENTINEL)'
$priorSentinel = Get-Item Env:ANVL_INHERITED_SENTINEL -ErrorAction SilentlyContinue
try {
    $env:ANVL_INHERITED_SENTINEL = "must-not-leak"
    $first = Invoke-RunnerCase $successOptions $successScript 0
    $second = Invoke-RunnerCase $successOptions $successScript 0
} finally {
    if ($null -ne $priorSentinel) { $env:ANVL_INHERITED_SENTINEL = $priorSentinel.Value }
    else { Remove-Item Env:ANVL_INHERITED_SENTINEL -ErrorAction SilentlyContinue }
}
if ($first.Json -cne $second.Json) {
    throw "Equivalent runner invocations produced different JSON envelopes."
}
$successText = [Text.Encoding]::UTF8.GetString([Convert]::FromBase64String($first.Value.stdout.data))
if ($first.Value.status -cne "exited" -or $first.Value.exit_code -ne 0 -or
    $successText -cne "ok|" -or $first.Value.stdout.truncated -or
    $first.Value.stderr.captured_byte_count -ne 0) {
    throw "Successful runner envelope is incorrect."
}

$failed = Invoke-RunnerCase $successOptions '[Console]::Error.Write("bad"); exit 7' 7
$failureText = [Text.Encoding]::UTF8.GetString([Convert]::FromBase64String($failed.Value.stderr.data))
if ($failed.Value.status -cne "exited" -or $failed.Value.exit_code -ne 7 -or $failureText -cne "bad") {
    throw "Failed-command runner envelope is incorrect."
}

$timeoutOptions = @(
    "--cwd", $repoRoot,
    "--timeout-ms", "10",
    "--max-output-bytes", "1024",
    "--schema-version", "0.4.1"
)
$timeout = Invoke-RunnerCase $timeoutOptions 'Start-Sleep -Milliseconds 200' 124
if ($timeout.Value.status -cne "timed_out" -or $null -ne $timeout.Value.exit_code) {
    throw "Timeout runner envelope is incorrect."
}

$limitOptions = @(
    "--cwd", $repoRoot,
    "--timeout-ms", "5000",
    "--max-output-bytes", "4",
    "--schema-version", "0.4.1"
)
$limited = Invoke-RunnerCase $limitOptions '[Console]::Out.Write("overflow")' 125
if ($limited.Value.status -cne "output_limit_exceeded" -or
    -not $limited.Value.stdout.truncated -or
    $limited.Value.stdout.captured_byte_count -ne 4) {
    throw "Output-limit runner envelope is incorrect."
}

Write-Host "Deterministic command runner verified: success, child failure, timeout, and output limit."
exit 0
