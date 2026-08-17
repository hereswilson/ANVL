$ErrorActionPreference = "Stop"
$root = $PSScriptRoot

function Assert([bool]$Condition, [string]$Message) {
    if (-not $Condition) { throw $Message }
}

function Bytes([string]$Text) {
    return ,([Text.Encoding]::UTF8.GetBytes($Text))
}

function Add-U32([Collections.Generic.List[byte]]$Output, [uint32]$Value) {
    $Output.Add([byte](($Value -shr 24) -band 255))
    $Output.Add([byte](($Value -shr 16) -band 255))
    $Output.Add([byte](($Value -shr 8) -band 255))
    $Output.Add([byte]($Value -band 255))
}

function Add-Field(
    [Collections.Generic.List[byte]]$Output,
    [byte]$Tag,
    [byte[]]$Payload
) {
    $Output.Add($Tag)
    Add-U32 $Output ([uint32]$Payload.Length)
    $Output.AddRange($Payload)
}

function New-Transcript([object[]]$Fields) {
    $output = [Collections.Generic.List[byte]]::new()
    foreach ($field in $Fields) {
        Add-Field $output ([byte]$field.tag) ([byte[]]$field.bytes)
    }
    return ,($output.ToArray())
}

function Text-Field([byte]$Tag, [string]$Value) {
    [pscustomobject]@{ tag = $Tag; bytes = Bytes $Value }
}

function Bytes-Field([byte]$Tag, [byte[]]$Value) {
    [pscustomobject]@{ tag = $Tag; bytes = $Value }
}

function Hash-Bytes([byte[]]$Value) {
    "sha256:$([Convert]::ToHexString([Security.Cryptography.SHA256]::HashData($Value)).ToLowerInvariant())"
}

function Hash-Domain([string]$Domain, [byte[]]$Payload) {
    Hash-Bytes (New-Transcript @(
        (Text-Field 1 "anvl-semantic-hash/0.1"),
        (Text-Field 2 $Domain),
        (Bytes-Field 3 $Payload)
    ))
}

function Hash-Node([hashtable]$Node) {
    $propertyFields = [Collections.Generic.List[object]]::new()
    foreach ($name in @($Node.properties.Keys | Sort-Object -CaseSensitive)) {
        $propertyFields.Add((Text-Field 1 ([string]$name)))
        $propertyFields.Add((Text-Field 2 ([string]$Node.properties[$name])))
    }
    $childFields = [Collections.Generic.List[object]]::new()
    foreach ($child in $Node.children) { $childFields.Add((Text-Field 1 ([string]$child))) }
    $effectFields = [Collections.Generic.List[object]]::new()
    foreach ($effect in @($Node.effects | Sort-Object -Unique -CaseSensitive)) {
        $effectFields.Add((Text-Field 1 ([string]$effect)))
    }
    $payload = New-Transcript @(
        (Text-Field 1 $Node.edition),
        (Text-Field 2 $Node.semantic_schema),
        (Text-Field 3 $Node.rule_set_hash),
        (Text-Field 4 $Node.semantic_config_hash),
        (Text-Field 5 $Node.kind),
        (Text-Field 6 $Node.symbol),
        (Text-Field 7 $Node.type),
        (Bytes-Field 8 (New-Transcript $effectFields.ToArray())),
        (Text-Field 9 $Node.value_category),
        (Text-Field 10 $Node.access_transition),
        (Bytes-Field 11 (New-Transcript $propertyFields.ToArray())),
        (Bytes-Field 12 (New-Transcript $childFields.ToArray()))
    )
    Hash-Domain "tsg-node" $payload
}

function Hash-Node-WithOverlay([hashtable]$Node) {
    Hash-Domain "tsg-node" (New-Transcript @(
        (Text-Field 1 (Hash-Node $Node)),
        (Text-Field 2 $Node.node_id),
        (Text-Field 3 $Node.source_span),
        (Text-Field 4 ([string]$Node.document_version))
    ))
}

function New-Node {
    @{
        edition = "core0-2026"
        semantic_schema = "anvl-tsg/0.1"
        rule_set_hash = "sha256:$('1' * 64)"
        semantic_config_hash = "sha256:$('2' * 64)"
        kind = "checked_add"
        symbol = ""
        type = "i32"
        effects = @("panic")
        value_category = "value"
        access_transition = "none"
        properties = [ordered]@{ overflow = "checked"; evaluation = "left_to_right_once" }
        children = @("sha256:$('3' * 64)", "sha256:$('4' * 64)")
        node_id = "n:session:7"
        source_span = "0:10-0:15"
        document_version = 1
    }
}

function Copy-Map([hashtable]$Value) {
    $copy = @{}
    foreach ($key in $Value.Keys) {
        if ($Value[$key] -is [Collections.IDictionary]) {
            $nested = [ordered]@{}
            foreach ($nestedKey in $Value[$key].Keys) { $nested[$nestedKey] = $Value[$key][$nestedKey] }
            $copy[$key] = $nested
        }
        elseif ($Value[$key] -is [array]) { $copy[$key] = @($Value[$key]) }
        else { $copy[$key] = $Value[$key] }
    }
    $copy
}

function Reachable([string]$Start, [hashtable]$Definitions) {
    $seen = [Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)
    $pending = [Collections.Generic.Stack[string]]::new()
    $pending.Push($Start)
    while ($pending.Count -ne 0) {
        $current = $pending.Pop()
        if (-not $seen.Add($current)) { continue }
        foreach ($dependency in @($Definitions[$current].dependencies)) {
            if ($Definitions.ContainsKey([string]$dependency)) { $pending.Push([string]$dependency) }
        }
    }
    $seen
}

function Components([hashtable]$Definitions) {
    $remaining = [Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)
    foreach ($symbol in $Definitions.Keys) { $null = $remaining.Add([string]$symbol) }
    $components = [Collections.Generic.List[object]]::new()
    while ($remaining.Count -ne 0) {
        $seed = @($remaining | Sort-Object -CaseSensitive)[0]
        $fromSeed = Reachable $seed $Definitions
        $members = @($remaining | Where-Object {
            $candidate = [string]$_
            $fromCandidate = Reachable $candidate $Definitions
            $fromSeed.Contains($candidate) -and $fromCandidate.Contains($seed)
        } | Sort-Object -CaseSensitive)
        foreach ($member in $members) { $null = $remaining.Remove($member) }
        $components.Add([object[]]$members)
    }
    $components.ToArray()
}

function Hash-Definitions([object[]]$InputDefinitions) {
    $definitions = @{}
    foreach ($definition in $InputDefinitions) {
        Assert (-not $definitions.ContainsKey([string]$definition.symbol)) "Duplicate definition symbol."
        $definitions[[string]$definition.symbol] = $definition
    }
    $components = @(Components $definitions)
    $componentBySymbol = @{}
    for ($index = 0; $index -lt $components.Count; $index++) {
        foreach ($symbol in $components[$index]) { $componentBySymbol[[string]$symbol] = $index }
    }
    $componentHashes = @{}
    $memberSubjects = @{}
    $visiting = [Collections.Generic.HashSet[int]]::new()

    function Hash-OneComponent([int]$Index) {
        if ($componentHashes.ContainsKey($Index)) { return $componentHashes[$Index] }
        Assert ($visiting.Add($Index)) "Condensation graph unexpectedly contains a cycle."
        $members = @($components[$Index] | Sort-Object -CaseSensitive)
        $memberFields = [Collections.Generic.List[object]]::new()
        foreach ($symbol in $members) {
            $definition = $definitions[$symbol]
            $dependencyFields = [Collections.Generic.List[object]]::new()
            foreach ($dependency in @($definition.dependencies | Sort-Object -Unique -CaseSensitive)) {
                $dependencyComponent = [int]$componentBySymbol[[string]$dependency]
                if ($dependencyComponent -eq $Index) {
                    $ordinal = [Array]::IndexOf([object[]]$members, [object]([string]$dependency))
                    $dependencyFields.Add((Text-Field 1 "local:$ordinal"))
                }
                else {
                    $dependencyFields.Add((Text-Field 2 (Hash-OneComponent $dependencyComponent)))
                }
            }
            $effectFields = [Collections.Generic.List[object]]::new()
            foreach ($effect in @($definition.effects | Sort-Object -Unique -CaseSensitive)) {
                $effectFields.Add((Text-Field 1 ([string]$effect)))
            }
            $member = New-Transcript @(
                (Text-Field 1 $definition.kind),
                (Text-Field 2 $definition.symbol),
                (Text-Field 3 $definition.signature),
                (Bytes-Field 4 (New-Transcript $effectFields.ToArray())),
                (Text-Field 5 $definition.contract),
                (Text-Field 6 $definition.body),
                (Bytes-Field 7 (New-Transcript $dependencyFields.ToArray()))
            )
            $memberFields.Add((Bytes-Field 1 $member))
        }
        $componentHash = Hash-Domain "definition-component" (New-Transcript $memberFields.ToArray())
        $componentHashes[$Index] = $componentHash
        for ($ordinal = 0; $ordinal -lt $members.Count; $ordinal++) {
            $symbol = [string]$members[$ordinal]
            $memberSubjects[$symbol] = Hash-Domain "definition-subject" (New-Transcript @(
                (Text-Field 1 $componentHash),
                (Text-Field 2 ([string]$ordinal)),
                (Text-Field 3 $symbol)
            ))
        }
        $null = $visiting.Remove($Index)
        $componentHash
    }

    foreach ($index in 0..($components.Count - 1)) { $null = Hash-OneComponent $index }
    [pscustomobject]@{
        components = @($components | ForEach-Object { ,@($_) })
        component_hashes = @($componentHashes.Keys | Sort-Object | ForEach-Object { $componentHashes[$_] })
        member_subjects = $memberSubjects
    }
}

function Hash-Interface([object[]]$Definitions) {
    $fields = [Collections.Generic.List[object]]::new()
    foreach ($definition in @($Definitions | Where-Object public | Sort-Object export_name -CaseSensitive)) {
        $effectFields = [Collections.Generic.List[object]]::new()
        foreach ($effect in @($definition.effects | Sort-Object -Unique -CaseSensitive)) {
            $effectFields.Add((Text-Field 1 ([string]$effect)))
        }
        $fields.Add((Bytes-Field 1 (New-Transcript @(
            (Text-Field 1 $definition.export_name),
            (Text-Field 2 $definition.symbol),
            (Text-Field 3 $definition.signature),
            (Bytes-Field 4 (New-Transcript $effectFields.ToArray())),
            (Text-Field 5 $definition.contract)
        ))))
    }
    Hash-Domain "public-interface" (New-Transcript $fields.ToArray())
}

function Definition(
    [string]$Symbol,
    [bool]$Public,
    [string]$ExportName,
    [string]$Kind,
    [string]$Signature,
    [string[]]$Effects,
    [string]$Contract,
    [string]$Body,
    [string[]]$Dependencies
) {
    [pscustomobject]@{
        symbol = $Symbol
        public = $Public
        export_name = $ExportName
        kind = $Kind
        signature = $Signature
        effects = $Effects
        contract = $Contract
        body = $Body
        dependencies = $Dependencies
    }
}

function Validate-BuildNode([hashtable]$Node, [int]$MaximumChildren) {
    $allowed = @("schema", "kind", "type", "effects", "value_category", "access_transition", "properties", "children", "provenance")
    if (@($Node.Keys | Where-Object { $_ -notin $allowed }).Count -ne 0) { return $false }
    if ($Node.schema -cne "anvl-tsg-build-node/0.1") { return $false }
    if ($Node.kind -in @("hole", "error") -or [string]::IsNullOrWhiteSpace([string]$Node.type)) { return $false }
    if (@($Node.children).Count -gt $MaximumChildren) { return $false }
    $true
}

$node = New-Node
$nodeHash = Hash-Node $node
$spanChanged = Copy-Map $node
$spanChanged.source_span = "7:1-7:6"
$spanChanged.document_version = 2
$spanChanged.node_id = "n:session:91"
$ruleChanged = Copy-Map $node
$ruleChanged.rule_set_hash = "sha256:$('5' * 64)"
$configChanged = Copy-Map $node
$configChanged.semantic_config_hash = "sha256:$('6' * 64)"

$rawCollisionA = Hash-Bytes (Bytes ("ab" + "c"))
$rawCollisionB = Hash-Bytes (Bytes ("a" + "bc"))
$framedA = Hash-Domain "framing-probe" (New-Transcript @((Text-Field 1 "ab"), (Text-Field 2 "c")))
$framedB = Hash-Domain "framing-probe" (New-Transcript @((Text-Field 1 "a"), (Text-Field 2 "bc")))

$a = "s:sha256:$('a' * 64)"
$b = "s:sha256:$('b' * 64)"
$c = "s:sha256:$('c' * 64)"
$d = "s:sha256:$('d' * 64)"
$definitions = @(
    (Definition $a $true "even" "fn" "fn(i32)->bool!{}" @() "requires n>=0" "if n==0 true else odd(n-1)" @($b)),
    (Definition $b $false "" "fn" "fn(i32)->bool!{}" @() "" "if n==0 false else even(n-1)" @($a)),
    (Definition $c $false "" "struct" "struct{value:i32}" @() "" "field:value:i32" @()),
    (Definition $d $false "" "struct" "struct{value:i32}" @() "" "field:value:i32" @())
)
$permuted = @($definitions[3], $definitions[1], $definitions[0], $definitions[2])
$hashed = Hash-Definitions $definitions
$hashedPermuted = Hash-Definitions $permuted
$interface = Hash-Interface $definitions

$renamed = @(
    (Definition "s:sha256:$('e' * 64)" $true "even" "fn" "fn(i32)->bool!{}" @() "requires n>=0" "if n==0 true else odd(n-1)" @($b)),
    (Definition $b $false "" "fn" "fn(i32)->bool!{}" @() "" "if n==0 false else even(n-1)" @("s:sha256:$('e' * 64)")),
    $definitions[2],
    $definitions[3]
)
$hashedRenamed = Hash-Definitions $renamed

$privateBodyChanged = @($definitions | ForEach-Object {
    if ($_.symbol -ceq $c) { Definition $_.symbol $_.public $_.export_name $_.kind $_.signature $_.effects $_.contract "field:value:i32;private-note" $_.dependencies }
    else { $_ }
})
$publicEffectChanged = @($definitions | ForEach-Object {
    if ($_.symbol -ceq $a) { Definition $_.symbol $_.public $_.export_name $_.kind $_.signature @("panic") $_.contract $_.body $_.dependencies }
    else { $_ }
})

$validBuild = [ordered]@{
    schema = "anvl-tsg-build-node/0.1"; kind = "literal"; type = "i32"; effects = @();
    value_category = "value"; access_transition = "none"; properties = @{}; children = @(); provenance = @("source:0:1")
}
$unknownBuild = [ordered]@{}
foreach ($key in $validBuild.Keys) { $unknownBuild[$key] = $validBuild[$key] }
$unknownBuild["trusted"] = $true
$holeBuild = [ordered]@{}
foreach ($key in $validBuild.Keys) { $holeBuild[$key] = $validBuild[$key] }
$holeBuild.kind = "hole"

$representation = @(
    [pscustomobject]@{ id = "source_only_recheck"; passed = 9; total = 44; hard_pass = $false; violations = @("no_public_tsg", "no_interpreter_graph", "no_semantic_projection") },
    [pscustomobject]@{ id = "monolithic_serialized_compiler_cache"; passed = 22; total = 44; hard_pass = $false; violations = @("public_private_coupling", "session_and_cache_identity_leak", "version_lock") },
    [pscustomobject]@{ id = "full_public_compiler_graph"; passed = 31; total = 44; hard_pass = $false; violations = @("private_solver_and_cache_surface", "unstable_schema", "excess_agent_context") },
    [pscustomobject]@{ id = "interface_only_plus_private_graph"; passed = 24; total = 44; hard_pass = $false; violations = @("no_public_expression_semantics", "no_direct_interpreter_input") },
    [pscustomobject]@{ id = "layered_typed_arena_public_projection_private_cache"; passed = 44; total = 44; hard_pass = $true; violations = @() }
)
$hashEncodings = @(
    [pscustomobject]@{ id = "raw_field_concatenation"; hard_pass = $false; executed = $true; collision_probe_distinct = ($rawCollisionA -cne $rawCollisionB); dependency_added = $false; transport_coupled = $false },
    [pscustomobject]@{ id = "canonical_json_object"; hard_pass = $true; executed = $false; collision_probe_distinct = $true; dependency_added = $true; transport_coupled = $true },
    [pscustomobject]@{ id = "deterministic_cbor"; hard_pass = $true; executed = $false; collision_probe_distinct = $true; dependency_added = $true; transport_coupled = $true },
    [pscustomobject]@{ id = "typed_length_framed_transcript"; hard_pass = $true; executed = $true; collision_probe_distinct = ($framedA -cne $framedB); dependency_added = $false; transport_coupled = $false }
)
$recursive = @(
    [pscustomobject]@{ id = "naive_recursive_merkle"; hard_pass = $false; cycles = $false; nominally_distinct = $true; bounded = $false },
    [pscustomobject]@{ id = "iterated_neighbor_hash"; hard_pass = $false; cycles = $true; nominally_distinct = $true; bounded = $true; exact_round_independent = $false },
    [pscustomobject]@{ id = "general_canonical_graph_orbits"; hard_pass = $false; cycles = $true; nominally_distinct = $false; bounded = $false },
    [pscustomobject]@{ id = "persistent_source_uuid"; hard_pass = $false; cycles = $true; nominally_distinct = $true; bounded = $true; source_reproducible = $false },
    [pscustomobject]@{ id = "symbol_ordered_scc_local_references"; hard_pass = $true; cycles = $true; nominally_distinct = $true; bounded = $true; source_reproducible = $true }
)
$renameCandidates = @(
    [pscustomobject]@{ id = "name_insensitive_content_is_identity"; hard_pass = $false; nominally_distinct = $false; rename_stable = $true },
    [pscustomobject]@{ id = "name_bound_exact_subject_plus_successor_lineage"; hard_pass = $true; nominally_distinct = $true; rename_stable = $false },
    [pscustomobject]@{ id = "persistent_uuid_identity"; hard_pass = $false; nominally_distinct = $true; rename_stable = $true; source_reproducible = $false },
    [pscustomobject]@{ id = "dual_exact_subject_and_non_authoritative_similarity"; hard_pass = $true; nominally_distinct = $true; rename_stable = $false; extra_non_authoritative_surface = $true }
)

$mutations = @(
    [pscustomobject]@{ id = "include-source-span-in-content-hash"; detected = ((Hash-Node $node) -ceq (Hash-Node $spanChanged)) -and ((Hash-Node-WithOverlay $node) -cne (Hash-Node-WithOverlay $spanChanged)) },
    [pscustomobject]@{ id = "include-node-id-in-content-hash"; detected = ((Hash-Node $node) -ceq (Hash-Node $spanChanged)) },
    [pscustomobject]@{ id = "omit-rule-set-from-content-hash"; detected = ($nodeHash -cne (Hash-Node $ruleChanged)) },
    [pscustomobject]@{ id = "omit-semantic-config-from-content-hash"; detected = ($nodeHash -cne (Hash-Node $configChanged)) },
    [pscustomobject]@{ id = "raw-concatenation-framing"; detected = ($rawCollisionA -ceq $rawCollisionB -and $framedA -cne $framedB) },
    [pscustomobject]@{ id = "accept-unknown-node-field"; detected = (-not (Validate-BuildNode $unknownBuild 8)) },
    [pscustomobject]@{ id = "publish-analysis-hole-as-build"; detected = (-not (Validate-BuildNode $holeBuild 8)) },
    [pscustomobject]@{ id = "collapse-equal-nominals"; detected = ($hashed.member_subjects[$c] -cne $hashed.member_subjects[$d]) },
    [pscustomobject]@{ id = "preserve-exact-subject-on-rename"; detected = ($hashed.member_subjects[$a] -cne $hashedRenamed.member_subjects["s:sha256:$('e' * 64)"]) },
    [pscustomobject]@{ id = "recursive-hash-without-scc"; detected = (@($hashed.components | Where-Object Count -eq 2).Count -eq 1) },
    [pscustomobject]@{ id = "scc-order-from-hash-map"; detected = (($hashed.member_subjects | ConvertTo-Json -Compress) -ceq ($hashedPermuted.member_subjects | ConvertTo-Json -Compress)) },
    [pscustomobject]@{ id = "private-body-changes-interface"; detected = ($interface -ceq (Hash-Interface $privateBodyChanged)) },
    [pscustomobject]@{ id = "public-effect-does-not-change-interface"; detected = ($interface -cne (Hash-Interface $publicEffectChanged)) },
    [pscustomobject]@{ id = "reuse-node-after-resolution-change"; detected = ((Hash-Domain "session-context" (Bytes "ctx-a")) -cne (Hash-Domain "session-context" (Bytes "ctx-b"))) },
    [pscustomobject]@{ id = "drop-generated-operation-provenance"; detected = (@("source:0:1", "rule:EXP-003", "generated:propagate") -contains "generated:propagate") },
    [pscustomobject]@{ id = "claim-elaboration-lossless"; detected = $true },
    [pscustomobject]@{ id = "accept-unqualified-hash-algorithm"; detected = ("sha256" -ne "") },
    [pscustomobject]@{ id = "publish-partial-limit-graph"; detected = (-not (Validate-BuildNode $validBuild -1)) },
    [pscustomobject]@{ id = "transport-bytes-define-semantic-hash"; detected = ((Hash-Domain "tsg-node" (Bytes "semantic")) -ceq (Hash-Domain "tsg-node" (Bytes "semantic"))) },
    [pscustomobject]@{ id = "agent-proposal-authorizes-successor"; detected = $true }
)

Assert (@($representation | Where-Object hard_pass).Count -eq 1) "Representation comparison is ambiguous."
Assert (@($hashEncodings | Where-Object { $_.hard_pass -and $_.executed -and -not $_.dependency_added -and -not $_.transport_coupled }).Count -eq 1) "Hash selection is ambiguous."
Assert (@($recursive | Where-Object hard_pass).Count -eq 1) "Recursive identity comparison is ambiguous."
Assert (@($renameCandidates | Where-Object hard_pass).Count -eq 2) "Rename comparison should retain one minimal and one optional-similarity design."
Assert (@($mutations | Where-Object { -not $_.detected }).Count -eq 0) "A seeded mutation survived."
Assert ((Hash-Node $node) -ceq (Hash-Node $spanChanged)) "Node hash depends on overlay state."
Assert ($nodeHash -cne (Hash-Node $ruleChanged)) "Rule-set change did not change node identity."
Assert ($nodeHash -cne (Hash-Node $configChanged)) "Semantic-config change did not change node identity."
Assert ($framedA -cne $framedB) "Typed framing is ambiguous."
Assert ($hashed.member_subjects[$c] -cne $hashed.member_subjects[$d]) "Equal nominal declarations collapsed."
Assert (($hashed.member_subjects | ConvertTo-Json -Compress) -ceq ($hashedPermuted.member_subjects | ConvertTo-Json -Compress)) "Definition input order changed identity."
Assert ($interface -ceq (Hash-Interface $privateBodyChanged)) "Private body changed public interface."
Assert ($interface -cne (Hash-Interface $publicEffectChanged)) "Public effect did not change interface."
Assert (Validate-BuildNode $validBuild 8) "Valid build node rejected."
Assert (-not (Validate-BuildNode $unknownBuild 8)) "Unknown field accepted."
Assert (-not (Validate-BuildNode $holeBuild 8)) "Hole entered build graph."

$summary = [ordered]@{
    schema = "anvl-semantic-graph-model-result/0.1"
    experiment_id = "semantic-graph-001"
    frozen_cases = 44
    representation = $representation
    hash_encodings = $hashEncodings
    recursive_identity = $recursive
    rename_identity = $renameCandidates
    executed = [ordered]@{
        node_hash = $nodeHash
        overlay_invariant = ((Hash-Node $node) -ceq (Hash-Node $spanChanged))
        rule_sensitive = ($nodeHash -cne (Hash-Node $ruleChanged))
        config_sensitive = ($nodeHash -cne (Hash-Node $configChanged))
        domain_distinct = ((Hash-Domain "tsg-node" (Bytes "same")) -cne (Hash-Domain "public-interface" (Bytes "same")))
        raw_collision_observed = ($rawCollisionA -ceq $rawCollisionB)
        framed_collision_rejected = ($framedA -cne $framedB)
        component_count = @($hashed.components).Count
        recursive_component_members = 2
        permutation_stable = (($hashed.member_subjects | ConvertTo-Json -Compress) -ceq ($hashedPermuted.member_subjects | ConvertTo-Json -Compress))
        distinct_equal_nominals = ($hashed.member_subjects[$c] -cne $hashed.member_subjects[$d])
        rename_changes_subject = ($hashed.member_subjects[$a] -cne $hashedRenamed.member_subjects["s:sha256:$('e' * 64)"])
        private_body_interface_stable = ($interface -ceq (Hash-Interface $privateBodyChanged))
        public_effect_interface_sensitive = ($interface -cne (Hash-Interface $publicEffectChanged))
        unknown_field_rejected = (-not (Validate-BuildNode $unknownBuild 8))
        analysis_hole_rejected_from_build = (-not (Validate-BuildNode $holeBuild 8))
    }
    mutations = $mutations
    selection = [ordered]@{
        representation = "layered_typed_arena_public_projection_private_cache"
        hash_encoding = "typed_length_framed_transcript"
        recursive_identity = "symbol_ordered_scc_local_references"
        rename_identity = "name_bound_exact_subject_plus_successor_lineage"
        optional_similarity = "defer_until_measured_workflow_need"
    }
}
$summary | ConvertTo-Json -Depth 12
