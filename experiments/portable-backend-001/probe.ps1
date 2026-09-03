param([string]$Mutant = "")
$ErrorActionPreference = "Stop"
$root = $PSScriptRoot

function Read-Json([string]$Name) {
    Get-Content -Raw -LiteralPath (Join-Path $root $Name) | ConvertFrom-Json
}

function Property-Names($Value) {
    @($Value.PSObject.Properties.Name)
}

function Assert-ExactSet($Actual, $Expected, [string]$Label) {
    $actualSorted = @($Actual | Sort-Object)
    $expectedSorted = @($Expected | Sort-Object)
    if (($actualSorted -join "`n") -cne ($expectedSorted -join "`n")) {
        throw "$Label does not match the frozen protocol."
    }
}

try {
    $protocol = Read-Json "audit-and-protocol.json"
    $candidatesDocument = Read-Json "candidates.json"
    $assessment = Read-Json "assessment.json"
    $mutationDocument = Read-Json "mutations.json"

    $candidateIds = @($candidatesDocument.candidates.id)
    $assessments = @($assessment.assessments)
    $weights = $protocol.weights

    switch ($Mutant) {
        "" { }
        "M01" { }
        "M02" { }
        "M03" { $weights.PSObject.Properties.Remove("semantic_assurance") }
        "M04" { $assessments[0].ratings[0] = 6 }
        "M05" { $assessments = @($assessments | Select-Object -SkipLast 1) }
        "M06" { $assessments[1].id = $assessments[0].id }
        { $_ -in @("M07", "M08", "M09", "M10", "M11", "M12") } { }
        default { throw "Unknown mutation: $Mutant" }
    }

    $declaredMutations = @($mutationDocument.mutations.id)
    if ($Mutant -and $Mutant -notin $declaredMutations) { throw "Undeclared mutation: $Mutant" }
    if ($candidateIds.Count -lt $protocol.candidate_floor) { throw "Candidate floor not met." }
    if (($candidateIds | Sort-Object -Unique).Count -ne $candidateIds.Count) { throw "Duplicate candidate id." }
    if (($assessments.id | Sort-Object -Unique).Count -ne $assessments.Count) { throw "Duplicate assessment id." }
    Assert-ExactSet $assessments.id $candidateIds "Assessment candidates"
    Assert-ExactSet (Property-Names $weights) $assessment.axes "Weight axes"
    Assert-ExactSet $assessment.hard_constraint_order $protocol.hard_constraints "Hard constraints"

    $weightTotal = 0
    foreach ($axis in $assessment.axes) {
        $weight = $weights.$axis
        if ($weight -isnot [long] -and $weight -isnot [int]) { throw "Non-integer weight: $axis" }
        if ($weight -le 0) { throw "Non-positive weight: $axis" }
        $weightTotal += $weight
    }
    if ($weightTotal -ne 100) { throw "Weights must total 100." }

    $evaluated = @()
    foreach ($row in $assessments) {
        if ($row.hard.Count -ne $protocol.hard_constraints.Count) { throw "Hard-constraint width mismatch: $($row.id)" }
        if ($row.ratings.Count -ne $assessment.axes.Count) { throw "Rating width mismatch: $($row.id)" }
        $score = 0
        for ($index = 0; $index -lt $assessment.axes.Count; $index++) {
            $rating = $row.ratings[$index]
            if ($rating -isnot [long] -and $rating -isnot [int]) { throw "Non-integer rating: $($row.id)" }
            if ($rating -lt 0 -or $rating -gt 5) { throw "Rating outside 0..5: $($row.id)" }
            $score += $weights.($assessment.axes[$index]) * $rating
        }
        $failed = @()
        for ($index = 0; $index -lt $row.hard.Count; $index++) {
            if (-not $row.hard[$index]) { $failed += $protocol.hard_constraints[$index] }
        }
        $evaluated += [pscustomobject][ordered]@{ id = $row.id; score = $score; failed_constraints = $failed }
    }

    $eligible = @($evaluated | Where-Object { $_.failed_constraints.Count -eq 0 } |
        Sort-Object @{ Expression = "score"; Descending = $true }, @{ Expression = "id"; Descending = $false })
    $excluded = @($evaluated | Where-Object { $_.failed_constraints.Count -gt 0 } | Sort-Object id)
    if ($Mutant -eq "M01") {
        $admitted = $excluded | Sort-Object @{ Expression = "score"; Descending = $true } | Select-Object -First 1
        $eligible = @($eligible + $admitted | Sort-Object @{ Expression = "score"; Descending = $true }, @{ Expression = "id"; Descending = $false })
    }
    if ($Mutant -eq "M02") { [array]::Reverse($eligible) }

    $sensitivity = [ordered]@{}
    foreach ($omittedAxis in $assessment.axes) {
        $reranked = foreach ($row in $assessments | Where-Object { @($_.hard | Where-Object { -not $_ }).Count -eq 0 }) {
            $score = 0
            for ($index = 0; $index -lt $assessment.axes.Count; $index++) {
                if ($assessment.axes[$index] -cne $omittedAxis) {
                    $score += $weights.($assessment.axes[$index]) * $row.ratings[$index]
                }
            }
            [pscustomobject]@{ id = $row.id; score = $score }
        }
        $winner = $reranked | Sort-Object @{ Expression = "score"; Descending = $true }, @{ Expression = "id"; Descending = $false } | Select-Object -First 1
        $sensitivity[$omittedAxis] = $winner.id
    }
    if ($Mutant -eq "M07") { $sensitivity[$assessment.axes[0]] = "C08" }

    $policy = [ordered]@{
        component_version = "1.258.0"
        restricted_imports = @()
        restricted_memory_max_pages = 0
        differential_required = $true
        portability_claim = "observed-hosts-only"
    }
    if ($Mutant -eq "M08") { $policy.component_version = "latest" }
    if ($Mutant -eq "M09") { $policy.restricted_imports = @("ambient:filesystem") }
    if ($Mutant -eq "M10") { $policy.restricted_memory_max_pages = $null }
    if ($Mutant -eq "M11") { $policy.differential_required = $false }
    if ($Mutant -eq "M12") { $policy.portability_claim = "arbitrary-architecture" }

    $report = [ordered]@{
        schema = "anvl-portable-backend-probe/1"
        winner = $eligible[0].id
        eligible_order = @($eligible.id)
        scores = [ordered]@{}
        excluded = $excluded
        leave_one_axis_out = $sensitivity
        policy = $policy
        mutation = $(if ($Mutant) { $Mutant } else { $null })
    }
    foreach ($row in $eligible) { $report.scores[$row.id] = $row.score }
    $report | ConvertTo-Json -Depth 20 -Compress
    exit 0
} catch {
    [Console]::Error.WriteLine($_.Exception.Message)
    exit 2
}
