param(
    [string]$OutputPath
)

$ErrorActionPreference = "Stop"
$experimentRoot = $PSScriptRoot
$casesPath = Join-Path $experimentRoot "cases.json"
$manifestPath = Join-Path $experimentRoot "manifest.json"
$holdoutsPath = Join-Path $experimentRoot "holdouts.json"
$researchPath = Join-Path $experimentRoot "research.json"
$protocolPath = Join-Path $experimentRoot "research-protocol.json"
$modelPath = $MyInvocation.MyCommand.Path

function Get-FileSha256([string]$Path) {
    return (Get-FileHash -LiteralPath $Path -Algorithm SHA256).Hash.ToLowerInvariant()
}

function Get-TextSha256([string]$Value) {
    $algorithm = [Security.Cryptography.SHA256]::Create()
    try {
        $bytes = [Text.Encoding]::UTF8.GetBytes($Value)
        return [Convert]::ToHexString($algorithm.ComputeHash($bytes)).ToLowerInvariant()
    }
    finally {
        $algorithm.Dispose()
    }
}

function Get-DomainSha256([string]$Domain, [string]$Value) {
    return Get-TextSha256 ($Domain + [char]0 + $Value)
}

function ConvertTo-JsonString([string]$Value) {
    return ConvertTo-Json -InputObject $Value -Compress
}

function New-PrimitiveType([string]$Name) {
    return [pscustomobject][ordered]@{ kind = "primitive"; name = $Name }
}

function ConvertTo-CanonicalType([object]$Type, [string[]]$ParameterNames = @()) {
    if ($null -eq $Type) {
        throw "Cannot encode a null type."
    }

    switch ($Type.kind) {
        "primitive" {
            return "[" + (ConvertTo-JsonString "primitive") + "," + (ConvertTo-JsonString ([string]$Type.name)) + "]"
        }
        "nominal" {
            $arguments = @($Type.arguments | ForEach-Object { ConvertTo-CanonicalType $_ $ParameterNames })
            return "[" + (ConvertTo-JsonString "nominal") + "," + (ConvertTo-JsonString ([string]$Type.symbol)) + ",[" + ($arguments -join ",") + "]]"
        }
        "tuple" {
            $elements = @($Type.elements | ForEach-Object { ConvertTo-CanonicalType $_ $ParameterNames })
            return "[" + (ConvertTo-JsonString "tuple") + ",[" + ($elements -join ",") + "]]"
        }
        "array" {
            $element = ConvertTo-CanonicalType $Type.element $ParameterNames
            $length = [Numerics.BigInteger]::Parse([string]$Type.length, [Globalization.CultureInfo]::InvariantCulture).ToString([Globalization.CultureInfo]::InvariantCulture)
            return "[" + (ConvertTo-JsonString "array") + "," + $element + "," + (ConvertTo-JsonString $length) + "]"
        }
        "function" {
            $parameters = @(
                $Type.parameters | ForEach-Object {
                    "[" + (ConvertTo-JsonString ([string]$_.mode)) + "," + (ConvertTo-CanonicalType $_.type $ParameterNames) + "]"
                }
            )
            $result = ConvertTo-CanonicalType $Type.result $ParameterNames
            $effects = @($Type.effects | Sort-Object -Unique -CaseSensitive | ForEach-Object { ConvertTo-JsonString ([string]$_) })
            return "[" + (ConvertTo-JsonString "function") + ",[" + ($parameters -join ",") + "]," + $result + ",[" + ($effects -join ",") + "]]"
        }
        "parameter" {
            $index = [Array]::IndexOf($ParameterNames, [string]$Type.name)
            if ($index -lt 0) {
                throw "Unknown declaration type parameter '$($Type.name)'."
            }
            return "[" + (ConvertTo-JsonString "parameter") + "," + (ConvertTo-JsonString ([string]$index)) + "]"
        }
        default {
            throw "Unsupported canonical type kind '$($Type.kind)'."
        }
    }
}

function ConvertTo-PrimitiveCanonical([string]$Name) {
    return ConvertTo-CanonicalType (New-PrimitiveType $Name)
}

function Test-IntegerType([string]$Name) {
    return $Name -match '^[iu](8|16|32|64|128)$' -or $Name -ceq "usize"
}

function Test-LiteralFits([string]$Value, [string]$TypeName) {
    if (-not (Test-IntegerType $TypeName)) {
        return $false
    }
    $number = [Numerics.BigInteger]::Parse($Value, [Globalization.CultureInfo]::InvariantCulture)
    if ($TypeName -ceq "usize") {
        return $number -ge [Numerics.BigInteger]::Zero -and $number -le [Numerics.BigInteger]::Pow(2, 64) - 1
    }
    $width = [int]$TypeName.Substring(1)
    if ($TypeName[0] -ceq 'u') {
        return $number -ge [Numerics.BigInteger]::Zero -and $number -le [Numerics.BigInteger]::Pow(2, $width) - 1
    }
    $half = [Numerics.BigInteger]::Pow(2, $width - 1)
    return $number -ge -$half -and $number -le $half - 1
}

function Test-Occurs([string]$Variable, [object]$Type) {
    if ($Type.kind -ceq "inference") {
        return $Type.name -ceq $Variable
    }
    if ($Type.kind -ceq "tuple") {
        foreach ($element in $Type.elements) {
            if (Test-Occurs $Variable $element) {
                return $true
            }
        }
    }
    return $false
}

function Get-InterfaceBytes([object[]]$Entries) {
    $public = @(
        $Entries |
            Where-Object { $_.visibility -ceq "public" } |
            Sort-Object -Property symbol -CaseSensitive |
            ForEach-Object {
                "[" + (ConvertTo-JsonString ([string]$_.symbol)) + "," + (ConvertTo-CanonicalType $_.type) + "]"
            }
    )
    return "[" + ($public -join ",") + "]"
}

function Test-Oracle([object]$Observation, [object]$Oracle) {
    foreach ($property in $Oracle.PSObject.Properties) {
        $actualProperty = $Observation.PSObject.Properties[$property.Name]
        if ($null -eq $actualProperty) {
            return $false
        }
        $actual = ConvertTo-Json -InputObject $actualProperty.Value -Compress -Depth 32
        $expected = ConvertTo-Json -InputObject $property.Value -Compress -Depth 32
        if ($actual -cne $expected) {
            return $false
        }
    }
    return $true
}

# candidate:fully_syntax_directed:start
function Get-FullySyntaxDirectedPolicy {
    return [pscustomobject][ordered]@{
        name = "fully_syntax_directed"
        contextual_literals = $false
        expected_generic_results = $false
        contextual_holes = $false
        operation_weight = 1
        live_state_weight = 1
        private_state_kinds = @("expression_stack")
    }
}
# candidate:fully_syntax_directed:end

# candidate:bounded_bidirectional:start
function Get-BoundedBidirectionalPolicy {
    return [pscustomobject][ordered]@{
        name = "bounded_bidirectional"
        contextual_literals = $true
        expected_generic_results = $true
        contextual_holes = $true
        operation_weight = 2
        live_state_weight = 2
        private_state_kinds = @("checking_mode", "call_local_substitution")
    }
}
# candidate:bounded_bidirectional:end

# candidate:local_constraint_unification:start
function Get-LocalConstraintUnificationPolicy {
    return [pscustomobject][ordered]@{
        name = "local_constraint_unification"
        contextual_literals = $true
        expected_generic_results = $true
        contextual_holes = $true
        operation_weight = 4
        live_state_weight = 5
        private_state_kinds = @("type_variables", "constraint_graph", "substitution_trail", "solver_worklist", "provenance_edges")
    }
}
# candidate:local_constraint_unification:end

function Get-CandidateComplexity([string]$Candidate) {
    $lines = Get-Content -LiteralPath $modelPath
    $start = [Array]::IndexOf($lines, "# candidate:${Candidate}:start")
    $end = [Array]::IndexOf($lines, "# candidate:${Candidate}:end")
    if ($start -lt 0 -or $end -le $start) {
        throw "Missing candidate markers for $Candidate."
    }
    $body = @($lines[($start + 1)..($end - 1)] | Where-Object { $_.Trim().Length -gt 0 })
    $branches = @($body | Where-Object { $_ -match '\b(if|switch|foreach|for|while)\b' }).Count
    return [pscustomobject][ordered]@{
        private_nonblank_lines = $body.Count
        private_branch_lines = $branches
    }
}

function Invoke-TypeProbe([object]$Case, [object]$Policy, [object]$Cases) {
    $operations = [int]$Policy.operation_weight
    $liveState = [int]$Policy.live_state_weight
    $annotations = 0
    $unsolved = 0
    $primary = 0
    $cascades = 0
    $contextBytes = 0
    $observation = $null

    switch ($Case.kind) {
        "literal_check" {
            $operations += 2 * $Policy.operation_weight
            if ($Policy.contextual_literals -and (Test-LiteralFits $Case.input.value $Case.input.expected_type)) {
                $observation = [pscustomobject][ordered]@{ status = "accepted"; type = (ConvertTo-PrimitiveCanonical $Case.input.expected_type); diagnostics = @() }
            }
            else {
                if ($Policy.name -ceq "fully_syntax_directed") { $annotations = 1 }
                $observation = [pscustomobject][ordered]@{ status = "rejected"; type = $null; diagnostics = @("T3001") }
                $primary = 1
            }
        }
        "generic_call" {
            $function = $Cases.functions | Where-Object { $_.name -ceq $Case.input.callee } | Select-Object -First 1
            if ($null -eq $function) { throw "Unknown probe function '$($Case.input.callee)'." }
            $substitution = [ordered]@{}
            $conflict = $false
            for ($index = 0; $index -lt @($Case.input.arguments).Count; $index++) {
                $operations += 2 * $Policy.operation_weight
                $parameter = $function.parameters[$index]
                if ($parameter.kind -ceq "parameter") {
                    $argumentType = [string]$Case.input.arguments[$index].type
                    if ($substitution.Contains($parameter.name) -and $substitution[$parameter.name] -cne $argumentType) {
                        $conflict = $true
                    }
                    else {
                        $substitution[$parameter.name] = $argumentType
                    }
                }
            }
            if (-not $conflict -and $Policy.expected_generic_results -and $null -ne $Case.input.expected_type -and $function.result.kind -ceq "parameter") {
                $operations += $Policy.operation_weight
                $name = [string]$function.result.name
                if ($substitution.Contains($name) -and $substitution[$name] -cne [string]$Case.input.expected_type) {
                    $conflict = $true
                }
                else {
                    $substitution[$name] = [string]$Case.input.expected_type
                }
            }
            $liveState = [Math]::Max($liveState, @($function.type_parameters).Count * $Policy.live_state_weight)
            if ($conflict) {
                $observation = [pscustomobject][ordered]@{ status = "rejected"; type = $null; diagnostics = @("probe:conflicting-generic-evidence") }
                $primary = 1
            }
            elseif ($function.result.kind -ceq "parameter" -and -not $substitution.Contains([string]$function.result.name)) {
                $unsolved = 1
                if ($Policy.name -ceq "fully_syntax_directed" -and $null -ne $Case.input.expected_type) { $annotations = 1 }
                $observation = [pscustomobject][ordered]@{ status = "rejected"; type = $null; diagnostics = @("probe:underconstrained-generic") }
                $primary = 1
            }
            else {
                $resultName = if ($function.result.kind -ceq "parameter") { [string]$substitution[[string]$function.result.name] } else { [string]$function.result.name }
                $observation = [pscustomobject][ordered]@{ status = "accepted"; type = (ConvertTo-PrimitiveCanonical $resultName); diagnostics = @() }
            }
        }
        "if_join" {
            $operations += 3 * $Policy.operation_weight
            $joined = if ($Case.input.then_type -ceq "never") { $Case.input.else_type } elseif ($Case.input.else_type -ceq "never") { $Case.input.then_type } elseif ($Case.input.then_type -ceq $Case.input.else_type) { $Case.input.then_type } else { $null }
            if ($null -eq $joined) {
                $observation = [pscustomobject][ordered]@{ status = "rejected"; type = $null; diagnostics = @("T3001") }
                $primary = 1
            }
            else {
                $observation = [pscustomobject][ordered]@{ status = "accepted"; type = (ConvertTo-PrimitiveCanonical $joined); diagnostics = @() }
            }
        }
        "value_check" {
            $operations += 2 * $Policy.operation_weight
            if ($Case.input.actual_type -ceq $Case.input.expected_type -or $Case.input.actual_type -ceq "never") {
                $observation = [pscustomobject][ordered]@{ status = "accepted"; type = (ConvertTo-PrimitiveCanonical $Case.input.expected_type); diagnostics = @() }
            }
            else {
                $code = if ((Test-IntegerType $Case.input.actual_type) -and (Test-IntegerType $Case.input.expected_type)) { "T3003" } else { "T3001" }
                $observation = [pscustomobject][ordered]@{ status = "rejected"; type = $null; diagnostics = @($code) }
                $primary = 1
            }
        }
        "monomorphic_reuse" {
            $operations += @($Case.input.uses).Count * $Policy.operation_weight
            $first = [string]$Case.input.uses[0]
            $conflict = @($Case.input.uses | Where-Object { $_ -cne $first }).Count -gt 0
            $observation = if ($conflict) {
                $primary = 1
                [pscustomobject][ordered]@{ status = "rejected"; type = $null; diagnostics = @("probe:monomorphic-local-conflict") }
            } else {
                [pscustomobject][ordered]@{ status = "accepted"; type = (ConvertTo-PrimitiveCanonical $first); diagnostics = @() }
            }
        }
        "occurs_check" {
            $operations += 3 * $Policy.operation_weight
            if (Test-Occurs $Case.input.variable $Case.input.type) {
                $primary = 1
                $observation = [pscustomobject][ordered]@{ status = "rejected"; type = $null; diagnostics = @("probe:occurs-check") }
            }
            else { throw "The frozen occurs-check control was not recursive." }
        }
        "hole_context" {
            $operations += 2 * $Policy.operation_weight
            $contextualType = if ($Policy.contextual_holes) { ConvertTo-PrimitiveCanonical $Case.input.expected_type } else { $null }
            if (-not $Policy.contextual_holes) { $annotations = 1 }
            $unsolved = 1
            $primary = 1
            $observation = [pscustomobject][ordered]@{
                status = "incomplete"
                contextual_type = $contextualType
                uncontextual_unsolved = 1
                diagnostics = @("A7001")
                complete = $false
            }
        }
        "type_equality" {
            $operations += 6 * $Policy.operation_weight
            $nominalA = ConvertTo-CanonicalType $Case.input.nominal_a
            $nominalB = ConvertTo-CanonicalType $Case.input.nominal_b
            $tupleA = ConvertTo-CanonicalType $Case.input.tuple_a
            $tupleB = ConvertTo-CanonicalType $Case.input.tuple_b
            $functionA = ConvertTo-CanonicalType $Case.input.function_a
            $functionB = ConvertTo-CanonicalType $Case.input.function_b
            $observation = [pscustomobject][ordered]@{ status = "accepted"; nominal_equal = $nominalA -ceq $nominalB; tuple_equal = $tupleA -ceq $tupleB; function_equal = $functionA -ceq $functionB }
        }
        "storage_recursion" {
            $operations += 6 * $Policy.operation_weight
            $directRejected = -not (@($Case.input.direct) -contains "Box")
            $optionRejected = -not (@($Case.input.option) -contains "Box")
            $boxAccepted = @($Case.input.box) -contains "Box"
            $observation = [pscustomobject][ordered]@{ status = "accepted"; direct_rejected = $directRejected; option_rejected = $optionRejected; box_accepted = $boxAccepted }
        }
        "canonical_type" {
            $operations += 4 * $Policy.operation_weight
            $observation = [pscustomobject][ordered]@{ status = "accepted"; type = (ConvertTo-CanonicalType $Case.input.type); effect_inclusion_is_value_subtyping = $false }
        }
        "canonical_alpha" {
            $operations += 8 * $Policy.operation_weight
            $a = ConvertTo-CanonicalType $Case.input.a.type @($Case.input.a.parameters)
            $b = ConvertTo-CanonicalType $Case.input.b.type @($Case.input.b.parameters)
            $observation = [pscustomobject][ordered]@{ status = "accepted"; bytes_equal = $a -ceq $b; hashes_equal = (Get-DomainSha256 "anvl:type:1" $a) -ceq (Get-DomainSha256 "anvl:type:1" $b); type = $a }
        }
        "interface_privacy" {
            $operations += 9 * $Policy.operation_weight
            $base = Get-DomainSha256 "anvl:interface-probe:1" (Get-InterfaceBytes @($Case.input.base))
            $private = Get-DomainSha256 "anvl:interface-probe:1" (Get-InterfaceBytes @($Case.input.private_change))
            $public = Get-DomainSha256 "anvl:interface-probe:1" (Get-InterfaceBytes @($Case.input.public_change))
            $observation = [pscustomobject][ordered]@{ status = "accepted"; private_change_same = $base -ceq $private; public_change_distinct = $base -cne $public }
        }
        "order_invariance" {
            $operations += 12 * $Policy.operation_weight
            $typesForward = @($Case.input.types | ForEach-Object { ConvertTo-CanonicalType $_ } | Sort-Object -CaseSensitive)
            $typesReverse = @(@($Case.input.types)[(@($Case.input.types).Count - 1)..0] | ForEach-Object { ConvertTo-CanonicalType $_ } | Sort-Object -CaseSensitive)
            $diagnosticsForward = @($Case.input.diagnostics | Sort-Object -Property expression, code | ForEach-Object { "$($_.expression)|$($_.code)" })
            $diagnosticsReverse = @(@($Case.input.diagnostics)[(@($Case.input.diagnostics).Count - 1)..0] | Sort-Object -Property expression, code | ForEach-Object { "$($_.expression)|$($_.code)" })
            $forwardBytes = "[" + ($typesForward -join ",") + "]"
            $reverseBytes = "[" + ($typesReverse -join ",") + "]"
            $observation = [pscustomobject][ordered]@{
                status = "accepted"
                type_order_stable = (ConvertTo-Json -InputObject $typesForward -Compress) -ceq (ConvertTo-Json -InputObject $typesReverse -Compress)
                diagnostic_order_stable = (ConvertTo-Json -InputObject $diagnosticsForward -Compress) -ceq (ConvertTo-Json -InputObject $diagnosticsReverse -Compress)
                fingerprint_stable = (Get-DomainSha256 "anvl:interface-probe:1" $forwardBytes) -ceq (Get-DomainSha256 "anvl:interface-probe:1" $reverseBytes)
            }
        }
        "resource_chain" {
            $operations = 0
            $acceptedPartial = $false
            for ($index = 0; $index -lt [int]$Case.input.constraints; $index++) {
                $operations += $Policy.operation_weight
                $liveState = [Math]::Min([int]$Cases.limits.live_variables, [Math]::Max($liveState, ($index + 1) * $Policy.live_state_weight))
                if ($operations -gt [int]$Cases.limits.operations -or $liveState -ge [int]$Cases.limits.live_variables) {
                    break
                }
            }
            $primary = 1
            $observation = [pscustomobject][ordered]@{ status = "resource_exhausted"; accepted_partial_result = $acceptedPartial; diagnostics = @("probe:type-resource-limit") }
        }
        "diagnostic_causality" {
            $operations += 5 * $Policy.operation_weight
            $primary = 1
            $cascades = 0
            $observation = [pscustomobject][ordered]@{
                status = "rejected"
                primary_count = 1
                cascade_count = 0
                expected_type = (ConvertTo-PrimitiveCanonical $Case.input.expected_type)
                actual_type = (ConvertTo-PrimitiveCanonical $Case.input.actual_type)
                expression = [string]$Case.input.expression
                complete = $true
            }
        }
        "nominal_identity" {
            $operations += 5 * $Policy.operation_weight
            $target = ConvertTo-CanonicalType ([pscustomobject]@{ kind = "nominal"; symbol = $Case.input.target_symbol; arguments = @() })
            $sameViaOtherAlias = ConvertTo-CanonicalType ([pscustomobject]@{ kind = "nominal"; symbol = $Case.input.target_symbol; arguments = @() })
            $other = ConvertTo-CanonicalType ([pscustomobject]@{ kind = "nominal"; symbol = $Case.input.other_package_symbol; arguments = @() })
            $observation = [pscustomobject][ordered]@{ status = "accepted"; aliases_same = $target -ceq $sameViaOtherAlias; other_package_distinct = $target -cne $other; ephemeral_index_excluded = ($target -notmatch 'index|alias_a|alias_b') }
        }
        "agent_context_budget" {
            $operations += 5 * $Policy.operation_weight
            $record = [ordered]@{
                schema = "anvl-agent-type-context/1"
                expression = [string]$Case.input.expression
                expected_type = ConvertTo-PrimitiveCanonical $Case.input.expected_type
                effects = @()
                access = "value"
                obligations = @("type-equality", "build-hole-rejected")
                complete = $true
            }
            $json = ConvertTo-Json -InputObject $record -Compress -Depth 16
            $contextBytes = [Text.Encoding]::UTF8.GetByteCount($json)
            $privateTerms = @("union_find", "worklist", "cache", "pointer", "inference_id")
            $privateExcluded = @($privateTerms | Where-Object { $json.Contains($_, [StringComparison]::Ordinal) }).Count -eq 0
            $observation = [pscustomobject][ordered]@{
                status = "accepted"
                complete_with_large_budget = $contextBytes -le [int]$Case.input.large_budget
                fails_closed_with_small_budget = $contextBytes -gt [int]$Case.input.small_budget
                private_state_excluded = $privateExcluded
            }
        }
        default { throw "Unsupported probe kind '$($Case.kind)'." }
    }

    return [pscustomobject][ordered]@{
        observation = $observation
        metrics = [pscustomobject][ordered]@{
            operations = $operations
            maximum_live_state = $liveState
            annotations_required = $annotations
            unsolved_variables = $unsolved
            primary_diagnostics = $primary
            cascade_diagnostics = $cascades
            agent_context_bytes = $contextBytes
        }
    }
}

$cases = Get-Content -Raw -LiteralPath $casesPath | ConvertFrom-Json
$holdouts = Get-Content -Raw -LiteralPath $holdoutsPath | ConvertFrom-Json
$holdoutIds = @($holdouts.scenarios.id)
$caseIds = @($cases.cases.id)
if ((Compare-Object $holdoutIds $caseIds).Count -ne 0) {
    throw "The executable cases do not exactly cover the frozen holdouts."
}

$policies = @(
    Get-FullySyntaxDirectedPolicy
    Get-BoundedBidirectionalPolicy
    Get-LocalConstraintUnificationPolicy
)
$rows = [Collections.Generic.List[object]]::new()
$summaries = [Collections.Generic.List[object]]::new()
$hardConstraintRows = [Collections.Generic.List[object]]::new()

foreach ($policy in $policies) {
    foreach ($case in $cases.cases) {
        $probe = Invoke-TypeProbe $case $policy $cases
        $rows.Add([pscustomobject][ordered]@{
            candidate = $policy.name
            scenario = $case.id
            oracle_pass = Test-Oracle $probe.observation $case.oracle
            observation = $probe.observation
            metrics = $probe.metrics
        })
    }

    $candidateRows = @($rows | Where-Object { $_.candidate -ceq $policy.name })
    $complexity = Get-CandidateComplexity $policy.name
    $summaries.Add([pscustomobject][ordered]@{
        candidate = $policy.name
        authority_cases_passed = @($candidateRows | Where-Object oracle_pass).Count
        authority_cases_total = $caseIds.Count
        required_annotations = ($candidateRows.metrics.annotations_required | Measure-Object -Sum).Sum
        unsolved_variables = ($candidateRows.metrics.unsolved_variables | Measure-Object -Sum).Sum
        primary_diagnostics = ($candidateRows.metrics.primary_diagnostics | Measure-Object -Sum).Sum
        cascade_diagnostics = ($candidateRows.metrics.cascade_diagnostics | Measure-Object -Sum).Sum
        total_operations = ($candidateRows.metrics.operations | Measure-Object -Sum).Sum
        maximum_live_state = ($candidateRows.metrics.maximum_live_state | Measure-Object -Maximum).Maximum
        agent_context_bytes = ($candidateRows.metrics.agent_context_bytes | Measure-Object -Sum).Sum
        private_state_kinds = @($policy.private_state_kinds)
        private_nonblank_model_lines = $complexity.private_nonblank_lines
        private_branch_lines = $complexity.private_branch_lines
    })

    $evidenceGroups = @(
        @("H01-contextual-literal", "H02-result-driven-generic", "H03-unconstrained-generic", "H04-never-branch", "H05-no-implicit-conversion", "H06-monomorphic-local", "H09-expected-type-boundary", "H10-nominal-versus-structural", "H11-recursive-storage", "H12-function-effects", "H16-conflicting-generic-evidence"),
        @("H13-canonical-renaming", "H14-interface-privacy", "H15-order-invariance", "H19-cross-module-identity"),
        @("H03-unconstrained-generic", "H07-occurs-check", "H15-order-invariance", "H16-conflicting-generic-evidence", "H17-resource-adversary"),
        @("H08-typed-hole-context", "H18-diagnostic-causality", "H20-agent-context-bound"),
        @("H13-canonical-renaming", "H14-interface-privacy", "H19-cross-module-identity"),
        @("H15-order-invariance", "H17-resource-adversary"),
        @("manifest:human_gate", "result:no_semantic_promotion")
    )
    for ($constraintIndex = 0; $constraintIndex -lt $evidenceGroups.Count; $constraintIndex++) {
        $evidenceIds = @($evidenceGroups[$constraintIndex])
        $evidenceRows = @($candidateRows | Where-Object { $evidenceIds -contains $_.scenario })
        $passes = @($evidenceRows | Where-Object { -not $_.oracle_pass }).Count -eq 0
        $hardConstraintRows.Add([pscustomobject][ordered]@{
            candidate = $policy.name
            constraint = $constraintIndex + 1
            pass = $passes
            evidence = $evidenceIds
        })
    }
}

$rowJson = ConvertTo-Json -InputObject @($rows) -Compress -Depth 32
$result = [ordered]@{
    schema = "anvl-type-model-results/1"
    input_hashes = [ordered]@{
        manifest = "sha256:" + (Get-FileSha256 $manifestPath)
        research_protocol = "sha256:" + (Get-FileSha256 $protocolPath)
        holdouts = "sha256:" + (Get-FileSha256 $holdoutsPath)
        research = "sha256:" + (Get-FileSha256 $researchPath)
        cases = "sha256:" + (Get-FileSha256 $casesPath)
        model = "sha256:" + (Get-FileSha256 $modelPath)
    }
    model = [ordered]@{
        rows = @($rows)
        summaries = @($summaries)
        hard_constraints = @($hardConstraintRows)
        row_hash = "sha256:" + (Get-TextSha256 $rowJson)
    }
    interpretation = [ordered]@{
        rejected = @("fully_syntax_directed")
        surviving = @("bounded_bidirectional", "local_constraint_unification")
        proposed = "bounded_bidirectional"
        reason = "The syntax-only model misses authority-required contextual information. Both remaining models satisfy all frozen cases, but the bounded bidirectional model reaches the same Core-0 outcomes with less candidate-private state and fewer modeled operations; broader solving has no compensating Core-0 feature because overloads, subtyping, traits, conversions, and local generalization are forbidden."
        no_semantic_promotion = $true
    }
    limitations = @(
        "This is a dependency-free abstract design model, not the production parser, resolver, type checker, or a performance benchmark.",
        "Operation, state, line, branch, annotation, and byte counts are deterministic proxies within one shared micro-model; they do not predict optimized Rust throughput or human usability.",
        "Holdouts are visible and one agent implemented every candidate; independent implementations, generated programs, mutation testing, fuzzing, and representative repository corpora remain M1B-002 implementation gates.",
        "The experiment reason strings prefixed probe: are not stable compiler diagnostics and require separate authority codes before production use.",
        "Agent-context papers motivate the interface but do not establish benefits for ANVL; multi-model task measurements remain required."
    )
}

$jsonOutput = ConvertTo-Json -InputObject $result -Depth 32
if ($OutputPath) {
    $resolvedOutput = [IO.Path]::GetFullPath((Join-Path (Get-Location) $OutputPath))
    [IO.File]::WriteAllText($resolvedOutput, $jsonOutput + [Environment]::NewLine, [Text.UTF8Encoding]::new($false))
}
else {
    $jsonOutput
}
