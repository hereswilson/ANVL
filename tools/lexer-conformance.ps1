$ErrorActionPreference = "Stop"
$repoRoot = Split-Path -Parent $PSScriptRoot
$index = Get-Content -Raw -LiteralPath (Join-Path $repoRoot "conformance/cases/index.json") | ConvertFrom-Json
$schemaPath = Join-Path $repoRoot "spec/schemas/lexer-conformance-case.schema.json"
$executableName = if ($IsWindows) { "anvl-lex-inspect.exe" } else { "anvl-lex-inspect" }
$executablePath = Join-Path $repoRoot "target/debug/$executableName"

& cargo build --quiet --manifest-path (Join-Path $repoRoot "Cargo.toml") -p anvl-syntax --bin anvl-lex-inspect
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

$lexerCases = @($index.cases | Where-Object { $_.id.StartsWith("lexer.", [StringComparison]::Ordinal) })
if ($lexerCases.Count -eq 0) {
    throw "Lexer conformance corpus is empty."
}
foreach ($entry in $lexerCases) {
    $casePath = Join-Path $repoRoot $entry.path
    if (-not (Test-Json -LiteralPath $casePath -SchemaFile $schemaPath)) {
        throw "Lexer conformance schema validation failed: $($entry.path)"
    }
    $case = Get-Content -Raw -LiteralPath $casePath | ConvertFrom-Json
    if ($case.id -cne $entry.id) {
        throw "Lexer conformance identity mismatch: $($entry.id)"
    }

    $arguments = @("--hex", [string]$case.input_hex, "--max-source-bytes", [string]$case.max_source_bytes)
    $first = (& $executablePath @arguments) -join "`n"
    if ($LASTEXITCODE -ne 0) { throw "Lexer conformance execution failed: $($entry.id)" }
    $second = (& $executablePath @arguments) -join "`n"
    if ($LASTEXITCODE -ne 0 -or $first -cne $second) {
        throw "Lexer conformance output is not deterministic: $($entry.id)"
    }
    $actual = $first | ConvertFrom-Json
    if ($actual.bytes_hex -cne $case.input_hex -or $actual.complete -ne $case.expected.complete) {
        throw "Lexer conformance byte preservation or completeness mismatch: $($entry.id)"
    }

    $actualDiagnostics = $actual.diagnostics | ConvertTo-Json -Compress -Depth 5
    $expectedDiagnostics = $case.expected.diagnostics | ConvertTo-Json -Compress -Depth 5
    $actualItems = $actual.items | ConvertTo-Json -Compress -Depth 5
    $expectedItems = $case.expected.items | ConvertTo-Json -Compress -Depth 5
    if ($actualDiagnostics -cne $expectedDiagnostics -or $actualItems -cne $expectedItems) {
        throw "Lexer conformance diagnostic or item mismatch: $($entry.id)"
    }

    $byteLength = [int]($case.input_hex.Length / 2)
    $cursor = 0
    foreach ($item in $actual.items) {
        if ($item.kind -ceq "token" -and $item.name -ceq "eof") {
            if ($item.start -ne $cursor -or $item.end -ne $cursor) {
                throw "Lexer EOF span mismatch: $($entry.id)"
            }
            continue
        }
        if ($item.start -ne $cursor -or $item.end -le $item.start) {
            throw "Lexer spans are not contiguous and nonempty: $($entry.id)"
        }
        $cursor = $item.end
    }
    if ($cursor -ne $byteLength -or $actual.items.Count -gt $byteLength + 1) {
        throw "Lexer reconstruction or item bound failed: $($entry.id)"
    }
}

Write-Host "Lexer conformance verified: $($lexerCases.Count) cases."
