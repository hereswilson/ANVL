$ErrorActionPreference = 'Stop'
. (Join-Path $PSScriptRoot 'review-grader.ps1')

function Assert-Grade([string]$Actual, [string]$Expected, [bool]$Format, [bool]$Facts) {
    $grade = Compare-ImpactReview $Actual $Expected
    if ($grade.format_valid -ne $Format -or $grade.facts_equal -ne $Facts) {
        throw "Unexpected review grade: $($grade | ConvertTo-Json -Compress) for $Actual"
    }
}

$correct = '{"subject":"task::main","build_accepted":true,"result_changed":true,"effects_added":[],"effects_removed":[],"blocking_facts":[],"u8_range":null}'
Assert-Grade $correct $correct $true $true
# Public field names, not an undisclosed phrase; whitespace and key order do not matter.
$reordered = '{ "u8_range": null, "blocking_facts": [], "effects_removed": [], "effects_added": [], "result_changed": true, "build_accepted": true, "subject": "task::main" }'
Assert-Grade $reordered $correct $true $true
Assert-Grade ($correct.Replace('"result_changed":true', '"result_changed":false')) $correct $true $false
Assert-Grade ($correct.Replace('task::main', 'task::other')) $correct $true $false

$effect = '{"subject":"task::main","build_accepted":true,"result_changed":false,"effects_added":["panic","io"],"effects_removed":[],"blocking_facts":[],"u8_range":null}'
Assert-Grade ($effect.Replace('["panic","io"]', '["io","panic"]')) $effect $true $true
Assert-Grade ($effect.Replace('["panic","io"]', '["panic"]')) $effect $true $false
$rejected = '{"subject":"task::main","build_accepted":false,"result_changed":null,"effects_added":[],"effects_removed":[],"blocking_facts":["missing_panic_effect"],"u8_range":null}'
Assert-Grade $rejected $rejected $true $true
Assert-Grade ($rejected.Replace('"build_accepted":false', '"build_accepted":true')) $rejected $true $false
$range = $rejected.Replace('missing_panic_effect', 'u8_literal_out_of_range').Replace('"u8_range":null', '"u8_range":[0,255]')
Assert-Grade $range $range $true $true
Assert-Grade ($range.Replace('[0,255]', '[0,254]')) $range $true $false

$bad = @(
    'result_changed:task::main',
    '{}',
    ($correct.Replace('"subject":', '"extra":0,"subject":')),
    ($correct.Replace('"subject":', '"subject":"task::other","subject":')),
    ($correct.Replace('"build_accepted":true', '"build_accepted":"true"')),
    ($correct.Replace('"effects_added":[]', '"effects_added":["network"]')),
    ($correct.Replace('"effects_added":[]', '"effects_added":["panic","panic"]')),
    ($correct.Replace('"u8_range":null', '"u8_range":[false,255]')),
    ($correct.Replace('"u8_range":null', '"u8_range":[0,256]')),
    ($correct.Replace('"u8_range":null', '"u8_range":{"nested":{"nested":{"nested":{"nested":{"nested":{"nested":{"nested":0}}}}}}}}')),
    ($correct + '{}'),
    ($correct + (' ' * 4097)),
    ('/*comment*/' + $correct),
    ($correct.Replace('"u8_range":null}', '"u8_range":null,}'))
)
foreach ($value in $bad) { Assert-Grade $value $correct $false $false }
try {
    $null = Compare-ImpactReview $correct '{}'
    throw 'Invalid oracle was silently accepted.'
} catch {
    if ($_.Exception.Message -cne 'Invalid expected review fixture.') { throw }
}
Write-Host 'Review grader passed: 10 typed fact/normalization cases, 14 malformed/ambiguous/bounded-input controls, and invalid-oracle rejection. No frozen corpus rescored.'
