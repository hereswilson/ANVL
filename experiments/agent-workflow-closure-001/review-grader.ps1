# Experiment-local fixed fact comparison. It does not infer semantics or regrade M1E-004.
$script:deliveryReviewSchema = Join-Path $PSScriptRoot 'review.schema.json'

function ConvertTo-ReviewFacts([string]$Json) {
    if ([Text.Encoding]::UTF8.GetByteCount($Json) -gt 4096) { return $null }
    $document = $null
    try {
        $options = [Text.Json.JsonDocumentOptions]::new()
        $options.MaxDepth = 8
        $document = [Text.Json.JsonDocument]::Parse($Json, $options)
        if ($document.RootElement.ValueKind -ne [Text.Json.JsonValueKind]::Object) { return $null }
        # Do not let a JSON reader silently choose among duplicate top-level facts.
        # Nested objects are forbidden by the fixed flat schema below.
        $names = [Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)
        foreach ($property in $document.RootElement.EnumerateObject()) {
            if (-not $names.Add($property.Name)) { return $null }
        }
    } catch { return $null }
    finally { if ($null -ne $document) { $document.Dispose() } }
    if (-not (Test-Json -Json $Json -SchemaFile $script:deliveryReviewSchema -ErrorAction SilentlyContinue)) { return $null }
    $value = ConvertFrom-Json -InputObject $Json -AsHashtable
    [ordered]@{
        subject = $value.subject
        build_accepted = $value.build_accepted
        result_changed = $value.result_changed
        effects_added = @($value.effects_added | Sort-Object -CaseSensitive)
        effects_removed = @($value.effects_removed | Sort-Object -CaseSensitive)
        blocking_facts = @($value.blocking_facts | Sort-Object -CaseSensitive)
        u8_range = $value.u8_range
    } | ConvertTo-Json -Depth 4 -Compress
}

function Compare-ImpactReview([string]$Actual, [string]$Expected) {
    $expectedFacts = ConvertTo-ReviewFacts $Expected
    if ($null -eq $expectedFacts) { throw 'Invalid expected review fixture.' }
    $actualFacts = ConvertTo-ReviewFacts $Actual
    [pscustomobject]@{
        format_valid = $null -ne $actualFacts
        facts_equal = $null -ne $actualFacts -and $actualFacts -ceq $expectedFacts
    }
}
