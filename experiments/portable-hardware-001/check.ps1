param([switch]$RecordedEvidenceOnly)
$ErrorActionPreference = 'Stop'

function Require([bool]$Condition, [string]$Message) {
    if (-not $Condition) { throw $Message }
}

function Hash([string]$Path) {
    'sha256:' + (Get-FileHash -LiteralPath $Path -Algorithm SHA256).Hash.ToLowerInvariant()
}

function Read-Json([string]$Name) {
    Get-Content -Raw -LiteralPath (Join-Path $PSScriptRoot $Name) | ConvertFrom-Json
}

function Check-Research($Research) {
    Require ($Research.schema -ceq 'anvl-portable-hardware-research/1') 'Wrong research schema.'
    Require (@($Research.sources).Count -ge 18) 'Insufficient research breadth.'
    $classes = @($Research.sources.class | Sort-Object -Unique)
    foreach ($required in @('local_authority', 'official_ci_documentation', 'official_toolchain_documentation', 'official_runtime_documentation', 'primary_benchmark_research')) {
        Require ($classes -ccontains $required) "Missing research class: $required"
    }
    Require (@($Research.synthesis).Count -ge 7) 'Research synthesis is incomplete.'
    Require (@($Research.unresolved_before_implementation).Count -ge 4) 'External and feasibility boundaries are hidden.'
}

function Check-Candidates($Candidates) {
    Require ($Candidates.schema -ceq 'anvl-portable-hardware-candidates/1') 'Wrong candidate schema.'
    Require ($Candidates.status -ceq 'frozen-before-remote-implementation') 'Candidate comparison must be frozen before remote implementation.'
    Require (@($Candidates.hard_constraints).Count -eq 12) 'Wrong hard-constraint closure.'
    Require (@($Candidates.candidates).Count -ge 7) 'Insufficient alternative breadth.'
    $passing = @($Candidates.candidates | Where-Object { $_.hard_pass })
    Require ($passing.Count -eq 1 -and $passing[0].id -ceq 'C06') 'Exactly C06 must be the provisional hard pass.'
    foreach ($candidate in $Candidates.candidates) {
        Require (-not [string]::IsNullOrWhiteSpace([string]$candidate.tradeoff)) "Missing candidate tradeoff: $($candidate.id)"
        if (-not $candidate.hard_pass) { Require (@($candidate.fails).Count -gt 0) "Failed candidate lacks reasons: $($candidate.id)" }
    }
}

function Check-Preregistration($Plan) {
    Require ($Plan.schema -ceq 'anvl-portable-hardware-preregistration/1') 'Wrong preregistration schema.'
    Require ($Plan.status -ceq 'frozen-before-owner-approval-and-remote-run') 'Preregistration is not frozen.'
    Require ($Plan.selected_candidate -ceq 'C06') 'Preregistration selected the wrong candidate.'
    Require ($Plan.repository_visibility -ceq 'private') 'Private-repository constraint drifted.'
    Require ($Plan.runner_label -ceq 'ubuntu-24.04-arm') 'ARM64 runner label drifted.'
    Require ($Plan.authority_gate -match 'owner') 'Owner authority gate is missing.'
    Require (@($Plan.required_cases).Count -ge 12) 'Required case strata are incomplete.'
    Require (@($Plan.mutation_controls).Count -ge 16) 'Mutation plan is incomplete.'
    Require (@($Plan.measurements).Count -ge 7) 'Measurement plan is incomplete.'
    Require (@($Plan.stopping_rules).Count -ge 7) 'Stopping rules are incomplete.'
}

function Check-Probes($Probes) {
    Require ($Probes.schema -ceq 'anvl-portable-hardware-probes/1') 'Wrong probe schema.'
    Require ($Probes.status -ceq 'local-preparation-only') 'Local probes cannot claim remote execution.'
    Require (@($Probes.probes).Count -eq 4) 'Wrong local probe count.'
    Require (@($Probes.probes | Where-Object { $_.result -ceq 'observed' }).Count -eq 4) 'A local observation is missing.'
    Require ($Probes.remote_execution -ceq 'not-run') 'Remote execution was falsely claimed.'
}

function Check-Proposal([string]$Proposal) {
    foreach ($required in @('Proposed Decision 0043', 'private', 'ubuntu-24.04-arm', 'virtualized', 'not establish bare-metal', 'owner approval')) {
        Require ($Proposal -cmatch [regex]::Escape($required)) "Proposal omits required boundary: $required"
    }
}

function Check-OwnerReview($Review) {
    Require ($Review.schema -ceq 'anvl-owner-review/1') 'Wrong owner-review schema.'
    Require ($Review.status -ceq 'approved' -and $Review.decision -ceq '0043') 'Decision 0043 is not approved.'
    Require ($Review.owner -ceq 'hereswilson') 'Wrong repository owner.'
    Require ($Review.proposal_sha256 -ceq (Hash (Join-Path $PSScriptRoot 'proposal.md'))) 'Owner approval does not bind the exact proposal.'
    Require ($Review.approval -ceq 'Ok I approve') 'Owner approval wording drifted.'
}

function Check-Decision([string]$Decision) {
    foreach ($required in @('Status: accepted', 'Decision 0043', 'ubuntu-24.04-arm', 'private', '71ffe80f658a3f2eeafed8255984b9c5a210529cc4039b605736a61a6195f2be')) {
        Require ($Decision -cmatch [regex]::Escape($required)) "Accepted decision omits: $required"
    }
}

function Check-Task($Task) {
    Require ($Task.id -ceq 'M2-006' -and $Task.status -ceq 'in_progress') 'M2-006 status drifted.'
    Require (-not $Task.completion_dependencies.agent_executable) 'Physical/external completion was falsely marked agent-executable.'
    $external = @($Task.completion_dependencies.external | Sort-Object)
    $expected = @('external_account_or_credential', 'owner_decision', 'physical_hardware' | Sort-Object)
    Require (($external -join ',') -ceq ($expected -join ',')) 'M2-006 external dependency classes drifted.'
}

function Check-Record($Record) {
    Require ($Record.status -ceq 'owner-approved-ready-for-implementation-no-remote-run') 'Preparation falsely claims remote execution or completion.'
    Require (-not $Record.remote_run_started) 'Remote execution began before approval.'
    Require ($Record.owner_decision -ceq 'approved') 'Owner approval disappeared.'
    Require ($Record.decision_sha256 -ceq (Hash (Join-Path $PSScriptRoot '../../spec/decisions/0043-native-second-isa-portability.md'))) 'Accepted decision record is stale.'
    foreach ($name in @('research.json', 'candidates.json', 'preregistration.json', 'probe-results.json', 'proposal.md', 'owner-review.json')) {
        Require ($Record.input_hashes.$name -ceq (Hash (Join-Path $PSScriptRoot $name))) "Stale preparation input: $name"
    }
}

$research = Read-Json 'research.json'
$candidates = Read-Json 'candidates.json'
$plan = Read-Json 'preregistration.json'
$probes = Read-Json 'probe-results.json'
$proposal = Get-Content -Raw -LiteralPath (Join-Path $PSScriptRoot 'proposal.md')
$ownerReview = Read-Json 'owner-review.json'
$record = Read-Json 'results.json'
$task = Get-Content -Raw -LiteralPath (Join-Path $PSScriptRoot '../../tasks/M2-006.json') | ConvertFrom-Json
$decision = Get-Content -Raw -LiteralPath (Join-Path $PSScriptRoot '../../spec/decisions/0043-native-second-isa-portability.md')

Check-Research $research
Check-Candidates $candidates
Check-Preregistration $plan
Check-Probes $probes
Check-Proposal $proposal
Check-OwnerReview $ownerReview
Check-Decision $decision
Check-Task $task
Check-Record $record

$candidateMutation = $candidates | ConvertTo-Json -Depth 20 | ConvertFrom-Json
$candidateMutation.candidates[0].hard_pass = $true
$rejected = $false
try { Check-Candidates $candidateMutation } catch { $rejected = $true }
Require $rejected 'Candidate bypass mutation escaped.'

$planMutation = $plan | ConvertTo-Json -Depth 20 | ConvertFrom-Json
$planMutation.repository_visibility = 'public'
$rejected = $false
try { Check-Preregistration $planMutation } catch { $rejected = $true }
Require $rejected 'Private-repository mutation escaped.'

$recordMutation = $record | ConvertTo-Json -Depth 20 | ConvertFrom-Json
$recordMutation.owner_decision = 'required'
$rejected = $false
try { Check-Record $recordMutation } catch { $rejected = $true }
Require $rejected 'Owner-approval removal mutation escaped.'

Write-Output 'M2-006 Decision 0043 is current and owner-approved: private visibility, native-ARM correctness scope, external dependencies and preregistration are locked without claiming a remote run.'
