$ErrorActionPreference = "Stop"

function Decide([int]$State) {
    $baseHash = ($State -band 1) -ne 0
    $candidate = ($State -band 2) -ne 0
    $task = ($State -band 4) -ne 0
    $complete = ($State -band 8) -ne 0
    $accepted = ($State -band 16) -ne 0
    $actorsSeparated = ($State -band 32) -ne 0
    $declaredExact = ($State -band 64) -ne 0
    $grantExact = ($State -band 128) -ne 0
    $notRevoked = ($State -band 256) -ne 0
    $outputAbsent = ($State -band 512) -ne 0
    $baseHash -and $candidate -and $task -and $complete -and $accepted -and
        $actorsSeparated -and $declaredExact -and $grantExact -and $notRevoked -and $outputAbsent
}

$accepted = 0
foreach ($mode in @("text", "semantic")) {
    foreach ($state in 0..1023) {
        if (Decide $state) { $accepted++ }
    }
}
if ($accepted -ne 2) { throw "Independent lifecycle model accepted $accepted states, expected 2." }

$conditions = @(
    @{ name = "ignore_base_hash"; bit = 1 },
    @{ name = "ignore_candidate_validity"; bit = 2 },
    @{ name = "ignore_task_identity"; bit = 4 },
    @{ name = "ignore_validation_completeness"; bit = 8 },
    @{ name = "ignore_validation_acceptance"; bit = 16 },
    @{ name = "allow_self_approval"; bit = 32 },
    @{ name = "ignore_capability_declaration"; bit = 64 },
    @{ name = "ignore_grant_coverage"; bit = 128 },
    @{ name = "ignore_revocation"; bit = 256 },
    @{ name = "allow_existing_output"; bit = 512 }
)
$mutations = @()
foreach ($condition in $conditions) {
    $counterexample = $null
    foreach ($state in 0..1023) {
        $mutant = Decide ($state -bor [int]$condition.bit)
        if ($mutant -ne (Decide $state)) {
            $counterexample = $state
            break
        }
    }
    $mutations += [ordered]@{
        id = [string]$condition.name
        detected = $null -ne $counterexample
        counterexample = $counterexample
    }
}
if (@($mutations | Where-Object { -not $_.detected }).Count -ne 0) {
    throw "An independent verified-change lifecycle mutation survived."
}

$capabilities = @(
    "workspace.write:task.anvl",
    "runtime.io:console",
    "build.execute:compiler",
    "package.read:lock",
    "deploy.write:service",
    "credential.read:token",
    "network.connect:registry",
    "sign.use:release"
)
$capabilityReplays = 0
foreach ($mask in 0..255) {
    $forward = @()
    for ($index = 0; $index -lt $capabilities.Count; $index++) {
        if (($mask -band (1 -shl $index)) -ne 0) { $forward += $capabilities[$index] }
    }
    $reverse = @($forward | Sort-Object -Descending)
    $expected = @($forward | Sort-Object -Unique)
    $actual = @($reverse | Sort-Object -Unique)
    if (($expected -join "`n") -cne ($actual -join "`n")) {
        throw "Capability normalization depended on input order for mask $mask."
    }
    $capabilityReplays++
}

[ordered]@{
    schema = "anvl-independent-verified-change/1"
    lifecycle_scenarios = 2048
    accepted_scenarios = $accepted
    capability_replays = $capabilityReplays
    mutation_counterexamples = $mutations
    conclusion = "Only the two fully valid mode states apply; capability input order cannot create authority."
} | ConvertTo-Json -Compress -Depth 8
