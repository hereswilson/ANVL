[CmdletBinding()]
param(
    [switch]$Verify
)

$ErrorActionPreference = "Stop"
$repoRoot = Split-Path -Parent $PSScriptRoot
$guidePath = Join-Path $repoRoot "anvl_unified_development_guide_v0_4.md"
$decisionPath = Join-Path $repoRoot "spec/decisions/0001-authority-bootstrap.md"
$decisionFiles = @(Get-ChildItem -File -LiteralPath (Join-Path $repoRoot "spec/decisions") -Filter "*.md" | Sort-Object Name)
$generatorPath = $PSCommandPath
$releaseVersion = "0.4.1"
$coreVersion = "0.3.4"
$protocolVersion = "0.4.1"
$edition = "core0-2026"
$externalAssets = @(
    [ordered]@{
        relative_path = "unicode/DerivedCoreProperties-17.0.0.txt"
        bytes = 1134783
        sha256 = "sha256:24c7fed1195c482faaefd5c1e7eb821c5ee1fb6de07ecdbaa64b56a99da22c08"
    },
    [ordered]@{
        relative_path = "unicode/confusables-17.0.0.txt"
        bytes = 745683
        sha256 = "sha256:091c7f82fc39ef208faf8f94d29c244de99254675e09de163160c810d13ef22a"
    }
)

function Write-Utf8([string]$Path, [string]$Content) {
    $directory = Split-Path -Parent $Path
    $null = New-Item -ItemType Directory -Force -Path $directory
    $normalized = $Content.Replace("`r`n", "`n").TrimEnd("`r", "`n") + "`n"
    [IO.File]::WriteAllText($Path, $normalized, [Text.UTF8Encoding]::new($false))
}

function Get-PreludeSymbolId([string]$Kind, [string]$Name, [int]$Arity) {
    $payload = "anvl:prelude-symbol:1`0$Kind`0$Name`0$Arity"
    $hash = [Security.Cryptography.SHA256]::HashData([Text.Encoding]::UTF8.GetBytes($payload))
    "s:sha256:$([Convert]::ToHexString($hash).ToLowerInvariant())"
}

function ConvertTo-JsonString([string]$Value) {
    $builder = [Text.StringBuilder]::new($Value.Length + 2)
    $null = $builder.Append('"')
    for ($index = 0; $index -lt $Value.Length; $index++) {
        $character = $Value[$index]
        $escape = switch ([int]$character) {
            0x08 { '\b'; break }
            0x09 { '\t'; break }
            0x0a { '\n'; break }
            0x0c { '\f'; break }
            0x0d { '\r'; break }
            0x22 { '\"'; break }
            0x5c { '\\'; break }
            default { $null }
        }
        if ($null -ne $escape) {
            $null = $builder.Append($escape)
            continue
        }
        if ([int]$character -lt 0x20) {
            $null = $builder.AppendFormat('\u{0:x4}', [int]$character)
            continue
        }
        if ([char]::IsHighSurrogate($character)) {
            if ($index + 1 -ge $Value.Length -or -not [char]::IsLowSurrogate($Value[$index + 1])) {
                throw "Cannot serialize an unpaired high surrogate."
            }
            $null = $builder.Append($character).Append($Value[++$index])
            continue
        }
        if ([char]::IsLowSurrogate($character)) {
            throw "Cannot serialize an unpaired low surrogate."
        }
        $null = $builder.Append($character)
    }
    $builder.Append('"').ToString()
}

function ConvertTo-CanonicalJson([AllowNull()][object]$Value, [int]$Depth = 0) {
    if ($Depth -gt 100) {
        throw "Canonical JSON nesting exceeds 100 levels."
    }
    if ($null -eq $Value) {
        return "null"
    }
    if ($Value -is [string] -or $Value -is [char]) {
        return ConvertTo-JsonString ([string]$Value)
    }
    if ($Value -is [bool]) {
        return @("false", "true")[[int]$Value]
    }
    if ($Value -is [byte] -or $Value -is [sbyte] -or
        $Value -is [int16] -or $Value -is [uint16] -or
        $Value -is [int32] -or $Value -is [uint32] -or
        $Value -is [int64] -or $Value -is [uint64]) {
        return ([IFormattable]$Value).ToString($null, [Globalization.CultureInfo]::InvariantCulture)
    }
    if ($Value -is [Collections.IDictionary]) {
        $keys = [string[]]@($Value.Keys)
        [Array]::Sort($keys, [StringComparer]::Ordinal)
        if ($keys.Length -eq 0) {
            return "{}"
        }
        $indent = "  " * $Depth
        $childIndent = "  " * ($Depth + 1)
        $entries = @($keys | ForEach-Object {
            "$childIndent$(ConvertTo-JsonString $_): $(ConvertTo-CanonicalJson $Value[$_] ($Depth + 1))"
        })
        return "{`n$($entries -join ",`n")`n$indent}"
    }
    if ($Value -is [pscustomobject]) {
        $keys = [string[]]@($Value.PSObject.Properties.Name)
        [Array]::Sort($keys, [StringComparer]::Ordinal)
        if ($keys.Length -eq 0) {
            return "{}"
        }
        $indent = "  " * $Depth
        $childIndent = "  " * ($Depth + 1)
        $entries = @($keys | ForEach-Object {
            "$childIndent$(ConvertTo-JsonString $_): $(ConvertTo-CanonicalJson $Value.PSObject.Properties[$_].Value ($Depth + 1))"
        })
        return "{`n$($entries -join ",`n")`n$indent}"
    }
    if ($Value -is [Collections.IEnumerable]) {
        $items = [Collections.Generic.List[string]]::new()
        foreach ($item in $Value) {
            $items.Add((ConvertTo-CanonicalJson $item ($Depth + 1)))
        }
        if ($items.Count -eq 0) {
            return "[]"
        }
        $indent = "  " * $Depth
        $childIndent = "  " * ($Depth + 1)
        return "[`n$childIndent$($items -join ",`n$childIndent")`n$indent]"
    }
    throw "Canonical JSON does not support $($Value.GetType().FullName)."
}

function Write-Json([string]$Path, [object]$Value) {
    Write-Utf8 $Path (ConvertTo-CanonicalJson $Value)
}

function Get-Sha256([string]$Path) {
    $bytes = [IO.File]::ReadAllBytes($Path)
    $hash = [Security.Cryptography.SHA256]::HashData($bytes)
    "sha256:$([Convert]::ToHexString($hash).ToLowerInvariant())"
}

function Get-RuleDomain([string]$Id) {
    $prefix = $Id.Split("-")[0]
    switch -Regex ($prefix) {
        '^(AUTH|HASH|SCHEMA|IMP|TST)$' { "authority"; break }
        '^(SRC|LIT|PAR|FMT|FST)$' { "syntax"; break }
        '^(NAM|TYP|GEN|CST|OWN|ACC|LIFE|OP|MAT)$' { "static_semantics"; break }
        '^(EXP|ERR|EFF|CON|ALC|DYN|INT|FLT|TXT|ARR|PAN|PRE)$' { "dynamic_semantics"; break }
        '^(TSG|VIEW|SER|SSA)$' { "representation"; break }
        '^(DIA|PRO|AGT|PAT|STAB)$' { "agent_protocol"; break }
        '^(PORT|CPU|BACKEND|LLVM|WASM|FFI|ABI|PROV)$' { "platform"; break }
        '^(BOOT|REPRO)$' { "bootstrap"; break }
        '^(MODE|LIB|RUNTIME|TOOL|SUPPLY|LEAN|DOMAIN|ADOPT|MIG)$' { "ecosystem"; break }
        default { "governance" }
    }
}

function Get-ObligationKind([string]$Domain) {
    switch ($Domain) {
        "authority" { "schema" }
        "syntax" { "property" }
        "static_semantics" { "acceptance_rejection" }
        "dynamic_semantics" { "execution" }
        "representation" { "property" }
        "agent_protocol" { "protocol" }
        "platform" { "property" }
        "bootstrap" { "property" }
        "ecosystem" { "policy" }
        default { "review" }
    }
}

function Get-Milestone([string]$RuleId, [string]$Domain) {
    if ($RuleId -ceq "SER-002") { return "M4+" }
    if ($RuleId -ceq "AGT-002") { return "optional" }
    switch ($Domain) {
        "authority" { "M0" }
        "syntax" { "M1A" }
        "static_semantics" { "M1B" }
        "dynamic_semantics" { "M1C" }
        "representation" { "M1D" }
        "agent_protocol" { "M1E" }
        "platform" { "M2+" }
        "bootstrap" { "M4+" }
        default { "ongoing" }
    }
}

function New-StrictSchema([string]$Name, [string[]]$Required, [object]$Properties) {
    [ordered]@{
        '$schema' = "https://json-schema.org/draft/2020-12/schema"
        '$id' = "https://anvl.dev/schemas/$Name/$releaseVersion"
        title = $Name
        type = "object"
        additionalProperties = $false
        required = $Required
        properties = $Properties
    }
}

function Build-Bundle([string]$OutputRoot) {
    $guide = [IO.File]::ReadAllText($guidePath)
    $guideLines = [IO.File]::ReadAllLines($guidePath)
    $written = [Collections.Generic.List[string]]::new()

    function Add-Json([string]$RelativePath, [object]$Value) {
        Write-Json (Join-Path $OutputRoot $RelativePath) $Value
        $written.Add($RelativePath.Replace("\", "/"))
    }

    function Add-Text([string]$RelativePath, [string]$Value) {
        Write-Utf8 (Join-Path $OutputRoot $RelativePath) $Value
        $written.Add($RelativePath.Replace("\", "/"))
    }

    function Add-ExternalAsset([object]$Asset) {
        $source = Join-Path (Join-Path $repoRoot "spec") $Asset.relative_path
        if (-not (Test-Path -LiteralPath $source -PathType Leaf)) {
            throw "Missing external authority asset: spec/$($Asset.relative_path)"
        }
        if ((Get-Item -LiteralPath $source).Length -ne $Asset.bytes -or (Get-Sha256 $source) -ne $Asset.sha256) {
            throw "External authority asset has unexpected bytes: spec/$($Asset.relative_path)"
        }
        $destination = Join-Path $OutputRoot $Asset.relative_path
        if ([IO.Path]::GetFullPath($source) -ne [IO.Path]::GetFullPath($destination)) {
            $null = New-Item -ItemType Directory -Force -Path (Split-Path -Parent $destination)
            [IO.File]::Copy($source, $destination, $true)
        }
        $written.Add($Asset.relative_path)
    }

    foreach ($asset in $externalAssets) {
        Add-ExternalAsset $asset
    }

    $grammarMatch = [regex]::Match(
        $guide,
        '(?s)## Appendix A - Normative EBNF.*?```text\r?\n(?<grammar>\(\* ANVL Core-0 normative grammar.*?\r?\nEOF\s+=.*?;)\r?\n```'
    )
    if (-not $grammarMatch.Success) {
        throw "Could not extract Appendix A grammar."
    }
    $grammar = $grammarMatch.Groups["grammar"].Value
    Add-Text "grammar/core0.ebnf" $grammar

    $rules = [Collections.Generic.List[object]]::new()
    $section = "Front matter"
    for ($index = 0; $index -lt $guideLines.Length; $index++) {
        $line = $guideLines[$index]
        if ($line -match '^#{2,4}\s+(?<heading>.+)$') {
            $section = $Matches.heading.Trim()
        }
        if ($line -match '^\|\s*(?<id>[A-Z]+(?:-[A-Z]+)*-[0-9]{3})\s*\|\s*(?<requirement>.+?)\s*\|\s*$') {
            $id = $Matches.id
            $domain = Get-RuleDomain $id
            $rules.Add([pscustomobject][ordered]@{
                id = $id
                domain = $domain
                section = $section
                requirement_markdown = $Matches.requirement.Trim()
                source = [ordered]@{
                    path = "anvl_unified_development_guide_v0_4.md"
                    line = $index + 1
                }
            })
        }
    }
    $rules = @($rules | Sort-Object id)
    $duplicates = @($rules | Group-Object id | Where-Object Count -ne 1)
    if ($duplicates.Count -ne 0 -or $rules.Count -eq 0) {
        throw "Rule extraction produced duplicates or no rules."
    }
    Add-Json "rules.json" ([ordered]@{
        schema = "anvl-rules/$releaseVersion"
        core_source_semantics = $coreVersion
        source_rendering = "anvl_unified_development_guide_v0_4.md"
        rules = $rules
    })

    $obligations = @($rules | ForEach-Object {
        [pscustomobject][ordered]@{
            id = "OBL-$($_.id)"
            rule_id = $_.id
            kind = Get-ObligationKind $_.domain
            milestone = Get-Milestone $_.id $_.domain
            expectation = $_.requirement_markdown
        }
    })
    Add-Json "rule-obligations.json" ([ordered]@{
        schema = "anvl-rule-obligations/$releaseVersion"
        policy = "Every normative rule has at least one implementation-neutral obligation; implementation claims and linked cases are tracked separately."
        obligations = $obligations
    })

    $ruleById = @{}
    foreach ($rule in $rules) { $ruleById[$rule.id] = $rule }
    $obligationCounts = @{}
    foreach ($obligation in $obligations) {
        $ruleId = [string]$obligation.rule_id
        $obligationCounts[$ruleId] = 1 + [int]$obligationCounts[$ruleId]
    }
    $uncoveredRuleIds = @($rules | Where-Object { -not $obligationCounts.ContainsKey($_.id) } | ForEach-Object id)
    $orphanObligationIds = @($obligations | Where-Object { -not $ruleById.ContainsKey($_.rule_id) } | ForEach-Object id)
    $duplicateObligationIds = @($obligations | Group-Object id | Where-Object Count -gt 1 | ForEach-Object Name)
    $staleObligationIds = @($obligations | Where-Object {
        $ruleById.ContainsKey($_.rule_id) -and
        $_.expectation -cne $ruleById[$_.rule_id].requirement_markdown
    } | ForEach-Object id)
    if ($uncoveredRuleIds.Count -ne 0 -or $orphanObligationIds.Count -ne 0 -or
        $duplicateObligationIds.Count -ne 0 -or $staleObligationIds.Count -ne 0) {
        throw "Rule-to-obligation coverage contains uncovered rules or orphaned, duplicate, or stale obligations."
    }
    $domainCoverage = @($rules | Group-Object domain | Sort-Object Name | ForEach-Object {
        [pscustomobject][ordered]@{
            domain = $_.Name
            rule_count = $_.Count
            covered_rule_count = @($_.Group | Where-Object { $obligationCounts.ContainsKey($_.id) }).Count
        }
    })
    Add-Json "rule-coverage.json" ([ordered]@{
        schema = "anvl-rule-coverage/$releaseVersion"
        rule_set_hash = Get-Sha256 (Join-Path $OutputRoot "rules.json")
        obligation_set_hash = Get-Sha256 (Join-Path $OutputRoot "rule-obligations.json")
        rule_count = $rules.Count
        obligation_count = $obligations.Count
        covered_rule_count = $rules.Count - $uncoveredRuleIds.Count
        registration_complete = $true
        uncovered_rule_ids = $uncoveredRuleIds
        orphan_obligation_ids = $orphanObligationIds
        duplicate_obligation_ids = $duplicateObligationIds
        stale_obligation_ids = $staleObligationIds
        by_domain = $domainCoverage
    })

    $diagnostics = [Collections.Generic.List[object]]::new()
    foreach ($line in $guideLines) {
        if ($line -match '^\|\s*(?<code>[A-Z][0-9]{4})\s*\|\s*(?<category>[a-z0-9_]+)\s*\|\s*(?<summary>.+?)\s*\|\s*$') {
            $diagnostics.Add([pscustomobject][ordered]@{
                code = $Matches.code
                category = $Matches.category
                summary = $Matches.summary.Trim()
            })
        }
    }
    $diagnostics = @($diagnostics | Sort-Object code -Unique)
    if ($diagnostics.Count -eq 0) {
        throw "Could not extract diagnostics."
    }
    Add-Json "diagnostics.json" ([ordered]@{
        schema = "anvl-diagnostics/$releaseVersion"
        diagnostics = $diagnostics
    })

    $syntaxKinds = @(
        [regex]::Matches($grammar, '(?m)^(?<name>[a-z][a-z0-9-]*)\s*=') |
            ForEach-Object { $_.Groups["name"].Value.Replace("-", "_") } |
            Sort-Object -Unique
    )
    Add-Json "syntax-kinds.json" ([ordered]@{
        schema = "anvl-syntax-kinds/$releaseVersion"
        derivation = "Appendix A production names with hyphens normalized to underscores."
        kinds = $syntaxKinds
        tree_model = [ordered]@{
            nodes = [ordered]@{
                grammar = "kinds"
                meta = @("error")
            }
            leaves = [ordered]@{
                variants = @("token", "trivia", "missing", "skipped")
                exact_text = @("token", "trivia", "skipped")
                zero_width = @("eof", "missing")
                normalized_values = "outside_green_tree"
            }
            identity = [ordered]@{
                scope = "process_local_green_allocation"
                structurally_equal_allocations_are_distinct = $true
                serialization = "forbidden"
                occurrence_locator = "document_version_plus_path_or_byte_range"
                automatic_content_interning = $false
            }
            construction = [ordered]@{
                checked_width_sum = $true
                caller_declares_max_text_bytes = $true
                caller_declares_max_elements = $true
                caller_declares_max_open_node_depth = $true
                limit_relationship = "no_greater_than_preceding_lexer_limits"
                malformed_or_limited_result = "no_partial_root"
                replacement = "path_copy_ancestors_and_reuse_unaffected_children"
            }
        }
    })

    $keywords = @("module", "use", "as", "pub", "struct", "enum", "type", "const", "fn", "let", "var", "read", "inout", "take", "if", "else", "match", "loop", "while", "for", "in", "break", "continue", "return", "requires", "ensures", "assert", "panic", "true", "false")
    $tokenDefinitions = @(
        [ordered]@{ kind = "identifier"; class = "identifier" },
        [ordered]@{ kind = "integer_literal"; class = "literal" },
        [ordered]@{ kind = "float_literal"; class = "literal" },
        [ordered]@{ kind = "character_literal"; class = "literal" },
        [ordered]@{ kind = "text_literal"; class = "literal" }
    )
    $tokenDefinitions += @($keywords | ForEach-Object {
        [ordered]@{ kind = "kw_$_"; class = "keyword"; spelling = $_ }
    })
    $tokenDefinitions += @(
        [ordered]@{ kind = "underscore"; class = "punctuation"; spelling = "_" },
        [ordered]@{ kind = "left_paren"; class = "punctuation"; spelling = "(" },
        [ordered]@{ kind = "right_paren"; class = "punctuation"; spelling = ")" },
        [ordered]@{ kind = "left_brace"; class = "punctuation"; spelling = "{" },
        [ordered]@{ kind = "right_brace"; class = "punctuation"; spelling = "}" },
        [ordered]@{ kind = "left_bracket"; class = "punctuation"; spelling = "[" },
        [ordered]@{ kind = "right_bracket"; class = "punctuation"; spelling = "]" },
        [ordered]@{ kind = "comma"; class = "punctuation"; spelling = "," },
        [ordered]@{ kind = "semicolon"; class = "punctuation"; spelling = ";" },
        [ordered]@{ kind = "colon"; class = "punctuation"; spelling = ":" },
        [ordered]@{ kind = "path_separator"; class = "punctuation"; spelling = "::" },
        [ordered]@{ kind = "dot_dot"; class = "punctuation"; spelling = ".." },
        [ordered]@{ kind = "dot"; class = "punctuation"; spelling = "." },
        [ordered]@{ kind = "thin_arrow"; class = "punctuation"; spelling = "->" },
        [ordered]@{ kind = "fat_arrow"; class = "punctuation"; spelling = "=>" },
        [ordered]@{ kind = "assign"; class = "punctuation"; spelling = "=" },
        [ordered]@{ kind = "logical_or"; class = "punctuation"; spelling = "||" },
        [ordered]@{ kind = "logical_and"; class = "punctuation"; spelling = "&&" },
        [ordered]@{ kind = "equal_equal"; class = "punctuation"; spelling = "==" },
        [ordered]@{ kind = "bang_equal"; class = "punctuation"; spelling = "!=" },
        [ordered]@{ kind = "less"; class = "punctuation"; spelling = "<" },
        [ordered]@{ kind = "less_equal"; class = "punctuation"; spelling = "<=" },
        [ordered]@{ kind = "greater"; class = "punctuation"; spelling = ">" },
        [ordered]@{ kind = "greater_equal"; class = "punctuation"; spelling = ">=" },
        [ordered]@{ kind = "pipe"; class = "punctuation"; spelling = "|" },
        [ordered]@{ kind = "caret"; class = "punctuation"; spelling = "^" },
        [ordered]@{ kind = "ampersand"; class = "punctuation"; spelling = "&" },
        [ordered]@{ kind = "shift_left"; class = "punctuation"; spelling = "<<" },
        [ordered]@{ kind = "shift_right"; class = "punctuation"; spelling = ">>" },
        [ordered]@{ kind = "plus"; class = "punctuation"; spelling = "+" },
        [ordered]@{ kind = "minus"; class = "punctuation"; spelling = "-" },
        [ordered]@{ kind = "star"; class = "punctuation"; spelling = "*" },
        [ordered]@{ kind = "slash"; class = "punctuation"; spelling = "/" },
        [ordered]@{ kind = "percent"; class = "punctuation"; spelling = "%" },
        [ordered]@{ kind = "bang"; class = "punctuation"; spelling = "!" },
        [ordered]@{ kind = "tilde"; class = "punctuation"; spelling = "~" },
        [ordered]@{ kind = "question"; class = "punctuation"; spelling = "?" },
        [ordered]@{ kind = "error"; class = "error" },
        [ordered]@{ kind = "eof"; class = "eof" }
    )
    $triviaDefinitions = @(
        [ordered]@{ kind = "horizontal_whitespace"; class = "whitespace" },
        [ordered]@{ kind = "line_break"; class = "whitespace" },
        [ordered]@{ kind = "line_comment"; class = "comment" },
        [ordered]@{ kind = "block_comment"; class = "comment" },
        [ordered]@{ kind = "documentation_line_comment"; class = "documentation" },
        [ordered]@{ kind = "documentation_block_comment"; class = "documentation" }
    )

    Add-Json "lexical.json" ([ordered]@{
        schema = "anvl-lexical/$releaseVersion"
        unicode = [ordered]@{
            version = "17.0.0"
            xid_source = [ordered]@{
                url = "https://www.unicode.org/Public/17.0.0/ucd/DerivedCoreProperties.txt"
                bytes = 1134783
                sha256 = "sha256:24c7fed1195c482faaefd5c1e7eb821c5ee1fb6de07ecdbaa64b56a99da22c08"
            }
            nfc_test_source = [ordered]@{
                url = "https://www.unicode.org/Public/17.0.0/ucd/NormalizationTest.txt"
                bytes = 2827429
                sha256 = "sha256:5019ffd530751a741900c849c0e010332f142a3612234639bd200b82138a87db"
            }
            confusables_source = [ordered]@{
                url = "https://www.unicode.org/Public/17.0.0/security/confusables.txt"
                bytes = 745683
                sha256 = "sha256:091c7f82fc39ef208faf8f94d29c244de99254675e09de163160c810d13ef22a"
            }
            identifier_security = [ordered]@{
                comparison_scope = "module_declarations"
                skeleton = "uts39_internal_skeleton"
                default_ignorable_source = "xid_source"
                semantic_effect = "warning_only"
                diagnostic = "N2006"
                bidi_skeleton = "not_implemented"
            }
            implementation = [ordered]@{
                xid_crate = "unicode-ident=1.0.24"
                nfc_crate = "unicode-normalization=0.1.25"
                required_reported_version = "17.0.0"
            }
        }
        encoding = [ordered]@{
            name = "UTF-8"
            byte_order_mark = [ordered]@{
                policy = "reject_before_tokenization"
                diagnostic = "L1003"
                span = @(0, 3)
            }
            invalid_sequence = [ordered]@{
                policy = "reject_before_tokenization"
                diagnostic = "L1001"
                span_policy = "first_offending_byte_or_truncated_scalar_suffix"
            }
        }
        line_endings = [ordered]@{
            logical_normalization = "LF"
            lf = [ordered]@{
                policy = "accept"
                logical_breaks = 1
            }
            crlf = [ordered]@{
                policy = "accept"
                logical_breaks = 1
            }
            bare_cr = [ordered]@{
                policy = "accept_with_warning"
                diagnostic = "L1004"
                logical_breaks = 1
            }
        }
        source_coordinates = [ordered]@{
            raw_bytes = "preserve"
            byte_spans = "zero_based_half_open"
            authoritative_unit = "byte"
            valid_position = "utf8_scalar_boundary_or_eof"
            line_index = "zero_based"
            column_index = "zero_based_unicode_scalar"
            human_index = "one_based"
            line_at_offset = "complete_preceding_logical_break_count"
        }
        identifiers = [ordered]@{
            start = "Unicode XID_Start or U+005F"
            continue = "Unicode XID_Continue"
            standalone_underscore = "wildcard_token"
            identity_normalization = "NFC"
            preserve_spelling = $true
            bidi_controls = [ordered]@{
                policy = "reject_outside_text_and_comments"
                diagnostic = "L1002"
                code_points = @("U+061C", "U+200E..U+200F", "U+202A..U+202E", "U+2066..U+2069")
            }
            confusable_analysis = "defer_to_scoped_name_resolution"
        }
        horizontal_whitespace = @("U+0009", "U+0020")
        comments = [ordered]@{
            line_prefix = "//"
            block_open = "/*"
            block_close = "*/"
            block_comments_nest = $true
            documentation_line = [ordered]@{ prefix = "///"; excluded_prefix = "////" }
            documentation_block = [ordered]@{ prefix = "/**"; excluded_prefix = "/***" }
            unterminated_diagnostic = "L1006"
        }
        matching = [ordered]@{
            policy = "longest_registered_spelling_then_lexical_class"
            accepted_source_coverage = "contiguous_exactly_once"
            eof = "zero_width_final_token"
        }
        tokens = $tokenDefinitions
        trivia = $triviaDefinitions
        keywords = $keywords
        reserved_for_diagnostic = [ordered]@{
            spellings = @("null", "undefined", "nil")
            diagnostic = "T3011"
        }
        literals = [ordered]@{
            integer = [ordered]@{
                radices = @(2, 8, 10, 16)
                prefixes = @("0b", "0B", "0o", "0O", "0x", "0X")
                separators = "underscore between radix-valid digits only"
                suffixes = @("_i8", "_i16", "_i32", "_i64", "_i128", "_u8", "_u16", "_u32", "_u64", "_u128", "_usize")
                unsuffixed_default = "i32 when representable; otherwise contextual type required"
                normalization = "radix plus separator-free lowercase digits plus separate suffix"
                malformed_diagnostic = "L1007"
                range_diagnostic = "L1012"
            }
            float = [ordered]@{
                forms = @("decimal_digits '.' decimal_digits exponent?", "decimal_digits exponent")
                exponent = "[eE][+-]?decimal_digits"
                suffixes = @("_f32", "_f64")
                unsuffixed_default = "f64"
                special_literals = $false
                hexadecimal = $false
                normalization = "separator-free digits with lowercase e plus separate suffix"
                malformed_diagnostic = "L1007"
                range_diagnostic = "T3002"
            }
            character = [ordered]@{
                delimiter = "'"
                decoded_scalars = 1
                unterminated_diagnostic = "L1009"
                cardinality_diagnostic = "L1011"
            }
            text = [ordered]@{
                encoding = "UTF-8"
                delimiter = '"'
                unterminated_diagnostic = "L1008"
            }
            escapes = [ordered]@{
                simple = @("\\", '\"', "\'", "\n", "\r", "\t", "\0")
                unicode = "\u{H} with one through six hexadecimal digits denoting a Unicode scalar"
                invalid_diagnostic = "L1010"
            }
            boolean = @("true", "false")
            malformed_candidate = "maximal adjacent ASCII alphanumeric, underscore, exponent sign, and participating decimal point"
        }
        recovery = [ordered]@{
            invalid_character_diagnostic = "L1005"
            malformed_item_preserves_span = $true
            minimum_progress = "one_unicode_scalar_or_eof"
            deterministic = $true
        }
        resource_limits = [ordered]@{
            caller_declares_max_source_bytes = $true
            exceeded_diagnostic = "L1013"
            exceeded_representation = "one_error_token_over_entire_source"
            maximum_items = "source_bytes_plus_eof"
        }
    })

    $typeFamilies = [ordered]@{
        bool = [ordered]@{ primitive_members = @("bool") }
        integer = [ordered]@{ primitive_members = @("i8", "i16", "i32", "i64", "i128", "u8", "u16", "u32", "u64", "u128", "usize") }
        signed_integer = [ordered]@{ primitive_members = @("i8", "i16", "i32", "i64", "i128") }
        float = [ordered]@{ primitive_members = @("f32", "f64") }
        numeric = [ordered]@{ union_of = @("integer", "float") }
        signed_numeric = [ordered]@{ union_of = @("signed_integer", "float") }
        ordered_scalar = [ordered]@{ primitive_members = @("char"); union_of = @("integer", "float") }
        equality_comparable = [ordered]@{
            primitive_members = @("unit", "bool", "char", "text")
            union_of = @("integer", "float")
            derived = [ordered]@{
                constructors = @("tuple", "array", "struct", "enum", "Option", "Result")
                component_selector = "stored_fields"
                quantifier = "all"
                required_family = "equality_comparable"
            }
            excluded = @("Box", "function")
        }
    }
    $failureModes = [ordered]@{
        integer_result_out_of_range = [ordered]@{ family = "integer"; condition = "result_not_representable_in_operand_0_type"; panic = "Overflow" }
        integer_divisor_zero = [ordered]@{ family = "integer"; operand = 1; condition = "equals_zero"; panic = "DivideByZero" }
        signed_min_div_neg_one = [ordered]@{ family = "signed_integer"; operands = @("type_minimum", "negative_one"); panic = "Overflow" }
        signed_min_rem_neg_one = [ordered]@{ family = "signed_integer"; operands = @("type_minimum", "negative_one"); panic = "Overflow" }
        shift_count_out_of_range = [ordered]@{ left_family = "integer"; count_operand = 1; condition = "count_negative_or_not_less_than_left_bit_width_before_narrowing"; panic = "InvalidShift" }
        signed_min_negation = [ordered]@{ family = "signed_integer"; operand = 0; condition = "equals_type_minimum"; panic = "Overflow" }
    }
    $operators = @(
        [ordered]@{ symbols = @("&&", "||"); operands = @([ordered]@{ exact = "bool" }, [ordered]@{ exact = "bool" }); result = [ordered]@{ exact = "bool" }; evaluation = "left_to_right_short_circuit"; failures = @(); const_eligible = $true },
        [ordered]@{ symbols = @("!"); operands = @([ordered]@{ exact = "bool" }); result = [ordered]@{ exact = "bool" }; evaluation = "strict"; failures = @(); const_eligible = $true },
        [ordered]@{ symbols = @("==", "!="); operands = @([ordered]@{ family = "equality_comparable" }, [ordered]@{ same_type_as = 0 }); result = [ordered]@{ exact = "bool" }; evaluation = "left_to_right_structural_early_exit"; failures = @(); const_eligible = $true },
        [ordered]@{ symbols = @("<", "<=", ">", ">="); operands = @([ordered]@{ family = "ordered_scalar" }, [ordered]@{ same_type_as = 0 }); result = [ordered]@{ exact = "bool" }; evaluation = "left_to_right"; failures = @(); const_eligible = $true },
        [ordered]@{ symbols = @("+", "-", "*"); operands = @([ordered]@{ family = "numeric" }, [ordered]@{ same_type_as = 0 }); result = [ordered]@{ same_type_as = 0 }; evaluation = "left_to_right"; failures = @("integer_result_out_of_range"); const_eligible = $true },
        [ordered]@{ symbols = @("/"); operands = @([ordered]@{ family = "numeric" }, [ordered]@{ same_type_as = 0 }); result = [ordered]@{ same_type_as = 0 }; evaluation = "left_to_right"; failures = @("integer_divisor_zero", "signed_min_div_neg_one"); const_eligible = $true },
        [ordered]@{ symbols = @("%"); operands = @([ordered]@{ family = "integer" }, [ordered]@{ same_type_as = 0 }); result = [ordered]@{ same_type_as = 0 }; evaluation = "left_to_right"; failures = @("integer_divisor_zero", "signed_min_rem_neg_one"); const_eligible = $true },
        [ordered]@{ symbols = @("&", "|", "^"); operands = @([ordered]@{ family = "integer" }, [ordered]@{ same_type_as = 0 }); result = [ordered]@{ same_type_as = 0 }; evaluation = "left_to_right"; failures = @(); const_eligible = $true },
        [ordered]@{ symbols = @("~"); operands = @([ordered]@{ family = "integer" }); result = [ordered]@{ same_type_as = 0 }; evaluation = "strict"; failures = @(); const_eligible = $true },
        [ordered]@{ symbols = @("<<", ">>"); operands = @([ordered]@{ family = "integer" }, [ordered]@{ family = "integer" }); result = [ordered]@{ same_type_as = 0 }; evaluation = "left_to_right"; failures = @("shift_count_out_of_range"); const_eligible = $true },
        [ordered]@{ symbols = @("-"); operands = @([ordered]@{ family = "signed_numeric" }); result = [ordered]@{ same_type_as = 0 }; evaluation = "strict"; failures = @("signed_min_negation"); const_eligible = $true }
    )
    Add-Json "operators.json" ([ordered]@{
        schema = "anvl-operators/$releaseVersion"
        implicit_conversions = $false
        user_defined_operators = $false
        type_families = $typeFamilies
        evaluation_modes = @("strict", "left_to_right", "left_to_right_short_circuit", "left_to_right_structural_early_exit")
        failure_modes = $failureModes
        operators = $operators
    })

    Add-Json "const-eval.json" ([ordered]@{
        schema = "anvl-const-eval/$releaseVersion"
        required_explicit_type = $true
        storage = [ordered]@{
            must_be_copy = $true
            forbidden = @("text", "Box", "function", "access", "affine", "runtime-managed storage")
        }
        allowed = @("literal", "constant reference", "tuple construction", "array construction", "record construction", "variant construction", "parentheses", "const-eligible built-in unary operator", "const-eligible built-in binary operator")
        forbidden = @("call", "statement block", "if", "match", "loop", "indexing", "field access", "take", "propagation", "allocation", "I/O", "panic", "typed hole")
        dependencies = [ordered]@{
            forward_references = $true
            imported_references = $true
            cycles = "reject"
            cycle_diagnostic = "K6102"
        }
        failure_diagnostics = [ordered]@{
            invalid_construct = "K6101"
            checked_evaluation_failure = "K6103"
            resource_limit = "K6104"
        }
        target_pointer_widths = @(32, 64)
        resource_limits = [ordered]@{
            operation_steps = 1000000
            dependency_edges = 65536
            expression_depth = 256
            materialized_value_nodes = 262144
            causal_path_entries = 64
            exceeded_diagnostic = "K6104"
            unlimited = $false
            counter_policy = "saturating_check_before_consume"
            decrease_policy = "recorded_authority_review_required"
        }
        runtime_numeric_semantics = $true
        deterministic = $true
        host_effects = $false
    })

    Add-Json "pattern-analysis.json" ([ordered]@{
        schema = "anvl-pattern-analysis/$releaseVersion"
        algorithm = "private_bounded_marangeet_usefulness_matrix"
        every_match_exhaustive = $true
        bare_identifier = "binding"
        enum_constructor_qualification = "syntactically_qualified"
        record_rest = [ordered]@{
            spelling = ".."
            maximum = 1
            position = "final"
            omission_without_rest = "error"
            omitted_fields = "wildcard"
        }
        guards = [ordered]@{
            expected_type = "bool"
            evaluated_for_coverage = $false
            contributes_coverage = $false
        }
        uninhabited = @("never", "zero_variant_enum")
        diagnostics = [ordered]@{
            non_exhaustive = "T3020"
            unreachable_arm = "T3021"
            resource_limit = "T3007"
            witnesses_per_match = 1
            witness_order = "declaration_order_smallest_source_shape"
            dependent_coverage_suppression = $true
        }
        resource_limits = [ordered]@{
            pattern_depth = 256
            specialization_steps = 1000000
            live_matrix_cells = 262144
            witness_nodes = 4096
            witnesses_per_match = 1
            unlimited = $false
            counter_policy = "checked_before_consume"
            decrease_policy = "recorded_authority_review_required"
        }
    })

    Add-Json "resource-model.json" ([ordered]@{
        schema = "anvl-resource-model/$releaseVersion"
        effects = @("io", "alloc", "panic")
        infallible_allocation = [ordered]@{
            operations = @("box", "text::clone", "text::concat", "text::slice")
            effects = @("alloc")
            exhaustion = "ResourceAbort::OutOfMemory"
            ordinary_observable_behavior = $false
            unwinding_guaranteed = $false
        }
        fallible_allocation = [ordered]@{
            operations = @("try_box", "text::try_clone", "text::try_concat")
            effects = @("alloc")
            result_error = "AllocError"
            error_variants = @("OutOfMemory", "CapacityOverflow")
            capacity_overflow = "checked logical-size overflow before allocator request"
            host_failure = "OutOfMemory after an exact matching request"
            ordinary_observable_behavior = $true
        }
        transcript = [ordered]@{
            schema = "anvl-allocation-transcript/0.2"
            required_request_fields = @("ordinal", "operation", "fallible", "logical_extent")
            operations = @("Box", "TextClone", "TextConcat", "TextSlice")
            mismatch = "invalid_execution_input"
            missing = "invalid_execution_input"
            extra = "invalid_execution_input"
        }
        assurance_policy = "bounded or recoverable profiles prohibit infallible allocation or require an explicit allocator/budget capability"
    })

    Add-Json "prelude.json" ([ordered]@{
        schema = "anvl-prelude/$releaseVersion"
        primitive_types = @("unit", "bool", "i8", "i16", "i32", "i64", "i128", "u8", "u16", "u32", "u64", "u128", "usize", "f32", "f64", "char", "text", "never")
        integer_constants = @(
            [ordered]@{ path = "i8::MIN"; type = "i8"; values_by_pointer_width = [ordered]@{ "32" = "-128"; "64" = "-128" } },
            [ordered]@{ path = "i8::MAX"; type = "i8"; values_by_pointer_width = [ordered]@{ "32" = "127"; "64" = "127" } },
            [ordered]@{ path = "i16::MIN"; type = "i16"; values_by_pointer_width = [ordered]@{ "32" = "-32768"; "64" = "-32768" } },
            [ordered]@{ path = "i16::MAX"; type = "i16"; values_by_pointer_width = [ordered]@{ "32" = "32767"; "64" = "32767" } },
            [ordered]@{ path = "i32::MIN"; type = "i32"; values_by_pointer_width = [ordered]@{ "32" = "-2147483648"; "64" = "-2147483648" } },
            [ordered]@{ path = "i32::MAX"; type = "i32"; values_by_pointer_width = [ordered]@{ "32" = "2147483647"; "64" = "2147483647" } },
            [ordered]@{ path = "i64::MIN"; type = "i64"; values_by_pointer_width = [ordered]@{ "32" = "-9223372036854775808"; "64" = "-9223372036854775808" } },
            [ordered]@{ path = "i64::MAX"; type = "i64"; values_by_pointer_width = [ordered]@{ "32" = "9223372036854775807"; "64" = "9223372036854775807" } },
            [ordered]@{ path = "i128::MIN"; type = "i128"; values_by_pointer_width = [ordered]@{ "32" = "-170141183460469231731687303715884105728"; "64" = "-170141183460469231731687303715884105728" } },
            [ordered]@{ path = "i128::MAX"; type = "i128"; values_by_pointer_width = [ordered]@{ "32" = "170141183460469231731687303715884105727"; "64" = "170141183460469231731687303715884105727" } },
            [ordered]@{ path = "u8::MIN"; type = "u8"; values_by_pointer_width = [ordered]@{ "32" = "0"; "64" = "0" } },
            [ordered]@{ path = "u8::MAX"; type = "u8"; values_by_pointer_width = [ordered]@{ "32" = "255"; "64" = "255" } },
            [ordered]@{ path = "u16::MIN"; type = "u16"; values_by_pointer_width = [ordered]@{ "32" = "0"; "64" = "0" } },
            [ordered]@{ path = "u16::MAX"; type = "u16"; values_by_pointer_width = [ordered]@{ "32" = "65535"; "64" = "65535" } },
            [ordered]@{ path = "u32::MIN"; type = "u32"; values_by_pointer_width = [ordered]@{ "32" = "0"; "64" = "0" } },
            [ordered]@{ path = "u32::MAX"; type = "u32"; values_by_pointer_width = [ordered]@{ "32" = "4294967295"; "64" = "4294967295" } },
            [ordered]@{ path = "u64::MIN"; type = "u64"; values_by_pointer_width = [ordered]@{ "32" = "0"; "64" = "0" } },
            [ordered]@{ path = "u64::MAX"; type = "u64"; values_by_pointer_width = [ordered]@{ "32" = "18446744073709551615"; "64" = "18446744073709551615" } },
            [ordered]@{ path = "u128::MIN"; type = "u128"; values_by_pointer_width = [ordered]@{ "32" = "0"; "64" = "0" } },
            [ordered]@{ path = "u128::MAX"; type = "u128"; values_by_pointer_width = [ordered]@{ "32" = "340282366920938463463374607431768211455"; "64" = "340282366920938463463374607431768211455" } },
            [ordered]@{ path = "usize::MIN"; type = "usize"; values_by_pointer_width = [ordered]@{ "32" = "0"; "64" = "0" } },
            [ordered]@{ path = "usize::MAX"; type = "usize"; values_by_pointer_width = [ordered]@{ "32" = "4294967295"; "64" = "18446744073709551615" } }
        )
        nominal_symbol_scheme = "sha256(UTF8('anvl:prelude-symbol:1') || 0x00 || kind || 0x00 || NFC-name || 0x00 || generic-arity-decimal)"
        nominal_types = @(
            [ordered]@{
                name = "Option"; symbol = Get-PreludeSymbolId "enum" "Option" 1; kind = "enum"; parameters = @("T"); definition = "enum Option<T> { Some(T), None }"; copy = "iff T is Copy"
                variants = @(
                    [ordered]@{ name = "Some"; ordinal = 0; shape = "tuple"; parameter_ordinals = @(0) },
                    [ordered]@{ name = "None"; ordinal = 1; shape = "unit"; parameter_ordinals = @() }
                )
            },
            [ordered]@{
                name = "Result"; symbol = Get-PreludeSymbolId "enum" "Result" 2; kind = "enum"; parameters = @("T", "E"); definition = "enum Result<T,E> { Ok(T), Err(E) }"; copy = "iff T and E are Copy"
                variants = @(
                    [ordered]@{ name = "Ok"; ordinal = 0; shape = "tuple"; parameter_ordinals = @(0) },
                    [ordered]@{ name = "Err"; ordinal = 1; shape = "tuple"; parameter_ordinals = @(1) }
                )
            },
            [ordered]@{
                name = "AllocError"; symbol = Get-PreludeSymbolId "enum" "AllocError" 0; kind = "enum"; parameters = @(); definition = "enum AllocError { OutOfMemory, CapacityOverflow }"; copy = "always"
                variants = @(
                    [ordered]@{ name = "OutOfMemory"; ordinal = 0; shape = "unit"; parameter_ordinals = @() },
                    [ordered]@{ name = "CapacityOverflow"; ordinal = 1; shape = "unit"; parameter_ordinals = @() }
                )
            },
            [ordered]@{ name = "Box"; symbol = Get-PreludeSymbolId "opaque" "Box" 1; kind = "opaque"; parameters = @("T"); definition = "unique affine indirection"; copy = "never"; variants = @() }
        )
        host_boundary_types = @(
            [ordered]@{
                name = "PanicInfo"
                identity = @("exact_definition_subject", "exact_executable_node_subject")
                payloads = @("Explicit{text}", "Overflow", "DivideByZero", "InvalidShift", "Bounds", "AssertionFailed", "ContractViolation{phase,ordinal}")
                semantic_report_boundary = "only Explicit text is semantic; formatted messages, spans, backtraces, and provenance are report metadata"
            },
            [ordered]@{ name = "ResourceAbort"; payloads = @("OutOfMemory"); cleanup_promise = $false }
        )
        functions = @(
            [ordered]@{ name = "box"; status = "exact"; signature = "fn(take T) -> Box<T> !{alloc}"; resource_abort = $true },
            [ordered]@{ name = "try_box"; status = "exact"; signature = "fn(take T) -> Result<Box<T>,AllocError> !{alloc}"; resource_abort = $false },
            [ordered]@{ name = "unbox"; status = "exact"; signature = "fn(take Box<T>) -> T !{}"; resource_abort = $false },
            [ordered]@{ name = "assert"; status = "exact"; signature = "fn(bool) -> unit !{panic}"; panic = "AssertionFailed" },
            [ordered]@{ name = "panic"; status = "exact"; signature = "fn(text) -> never !{panic}" },
            [ordered]@{ name = "text::clone"; status = "exact"; signature = "fn(read text) -> text !{alloc}"; resource_abort = $true },
            [ordered]@{ name = "text::try_clone"; status = "exact"; signature = "fn(read text) -> Result<text,AllocError> !{alloc}"; resource_abort = $false },
            [ordered]@{ name = "text::concat"; status = "exact"; signature = "fn(read text, read text) -> text !{alloc}"; resource_abort = $true },
            [ordered]@{ name = "text::try_concat"; status = "exact"; signature = "fn(read text, read text) -> Result<text,AllocError> !{alloc}"; resource_abort = $false },
            [ordered]@{ name = "text::slice"; status = "exact"; signature = "fn(read text, usize, usize) -> Option<text> !{alloc}"; resource_abort = $true },
            [ordered]@{ name = "text::byte_len"; status = "exact"; signature = "fn(read text) -> usize !{}"; resource_abort = $false },
            [ordered]@{ name = "text::scalar_count"; status = "exact"; signature = "fn(read text) -> usize !{}"; resource_abort = $false },
            [ordered]@{ name = "text::scalar_at"; status = "exact"; signature = "fn(read text, usize) -> Option<char> !{}" }
        )
    })

    Add-Json "semantic-config.json" ([ordered]@{
        schema = "anvl-semantic-config/$releaseVersion"
        edition = $edition
        core_source_semantics = $coreVersion
        evaluation_order = "strict-left-to-right-once"
        integer_arithmetic = "checked"
        floating_point = "IEEE-754-strict-with-positive-canonical-arithmetic-NaN"
        truthiness = $false
        implicit_conversions = $false
        general_subtyping = $false
        effects = @("io", "alloc", "panic")
        panic = "unwinds Core-0 affine values to host boundary"
        infallible_resource_exhaustion = "host ResourceAbort outside ordinary semantic equivalence"
        concurrency = "absent"
        unsafe = "absent"
    })

    Add-Json "runtime-model.json" ([ordered]@{
        schema = "anvl-runtime-model/0.2"
        executable_graph = [ordered]@{
schema = "anvl-tsg-exec/0.3"
            v1_direct_execution = $false
            operation_shape = "closed_kind_specific_named_roles"
            binder_identity = @("exact_definition_subject", "structural_scope_ordinal", "structural_binder_ordinal")
            target_pointer_width = "explicit_32_or_64_never_host_inferred"
            match_order = "source_order"
            contract_order = @("requires_source_order", "body", "ensures_source_order")
        }
        interpreter = [ordered]@{
            engine = "iterative_direct_tsg_abstract_machine"
            implementation = "safe_rust"
            dependencies_added = @()
            explicit_state = @("control", "continuations", "call_frames", "environments", "places", "cleanup", "allocator_cursor", "host_cursor", "counters")
            forbidden_primary_control = @("rust_recursion", "rust_panic", "second_bytecode", "future_ssa")
        }
        runtime_values = @("unit", "bool", "unicode_scalar", "signed_integer", "unsigned_integer", "float_bits", "utf8_text", "tuple", "array", "nominal_record", "nominal_variant", "logical_box")
        panic_payloads = @("Explicit", "Overflow", "DivideByZero", "InvalidShift", "Bounds", "AssertionFailed", "ContractViolation")
        allocation = [ordered]@{
            operations = @("Box", "TextClone", "TextConcat", "TextSlice")
            fallible_errors = @("OutOfMemory", "CapacityOverflow")
            missing_extra_or_mismatch = "invalid_input"
            infallible_failure = "ResourceAbort::OutOfMemory"
        }
        host = [ordered]@{
            authority = "typed_capability_transcript"
            default = "absent"
            ambient_state = $false
            live_adapter_conformance_eligible = $false
        }
        limits = @("transitions", "frames", "continuations", "locals", "heap_objects", "value_depth", "value_elements", "value_bytes", "trace_events", "allocator_requests", "host_requests", "report_frames")
        arithmetic_nan = [ordered]@{ input_bits = "preserved"; generated_f32 = "0x7fc00000"; generated_f64 = "0x7ff8000000000000" }
        completed_outcomes = @("return", "PanicInfo", "ResourceAbort")
        incomplete = "EvaluationLimit"
        invalid_input_is_not_outcome = $true
        transport_status = "internal_inspection_and_conformance_not_m1e_wire_protocol"
    })

    Add-Json "conversation-traceability.json" ([ordered]@{
        schema = "anvl-conversation-traceability/$releaseVersion"
        policy = "completeness_and_change_control_not_core_semantics"
        themes = @(
            [ordered]@{ id = "CT-001"; theme = "AI-native and token-efficient programming"; governing_result = "Human source plus typed semantic views, slices, structural patches, verified semantic transactions, and task-level token metrics."; primary_locations = @("Parts 0, III, and X"); rule_ids = @("AGENT-001", "PRO-002", "AGENT-LIFE-002"); decision_ids = @("0009", "0019", "0033", "0034") },
            [ordered]@{ id = "CT-002"; theme = "High-level and low-level unification"; governing_result = "Core SSA and staged lowering bridge readable source to native and portable backends without hidden semantic changes."; primary_locations = @("Parts III, VII, and IX"); rule_ids = @("AGENT-007", "TSG-001"); decision_ids = @("0007", "0008") },
            [ordered]@{ id = "CT-003"; theme = "Hoare-aligned safety"; governing_result = "Non-null values, Option and Result, explicit effects and contracts, and no safe undefined behavior."; primary_locations = @("Parts I, II, and IV"); rule_ids = @("TST-002", "TST-004"); decision_ids = @("0006") },
            [ordered]@{ id = "CT-004"; theme = "Best ideas from established languages"; governing_result = "Evidence-based selection under one constitution, with serious baselines and a first-principles candidate at irreversible frontiers rather than wholesale feature accumulation."; primary_locations = @("Parts I, VI, X, and XII"); rule_ids = @("LAB-001", "LAB-002"); decision_ids = @("0017", "0019") },
            [ordered]@{ id = "CT-005"; theme = "Diagnostics and explanations for agents and humans"; governing_result = "Causal structured diagnostics, bounded explanations, ranked repairs, semantic impact, and a versioned machine protocol."; primary_locations = @("Part III"); rule_ids = @("PRO-001", "PRO-002"); decision_ids = @("0009", "0019", "0033", "0034") },
            [ordered]@{ id = "CT-006"; theme = "Cross-platform and processor support"; governing_result = "Target descriptors, support tiers, baselines, multiversioning, portable components, and native backends remain separable."; primary_locations = @("Part VII"); rule_ids = @("MODE-002", "AGENT-007"); decision_ids = @("0007", "0008") },
            [ordered]@{ id = "CT-007"; theme = "Bootstrap and self-hosting"; governing_result = "Reproducible staged bootstrap, convergence, diverse double compilation, and explicit certificates reduce distinct trust risks."; primary_locations = @("Part VIII"); rule_ids = @("BOOT-001", "BOOT-002", "BOOT-003", "BOOT-004", "BOOT-005"); decision_ids = @("0006", "0008") },
            [ordered]@{ id = "CT-008"; theme = "Adaptive optimization"; governing_result = "Validated candidates, explicit objectives, replayable tuning, obligation evidence, and a baseline fallback keep search outside the trusted kernel."; primary_locations = @("Part IX"); rule_ids = @("OPT-001", "OPT-002", "LAB-REVIEW-001"); decision_ids = @("0006", "0017", "0019") },
            [ordered]@{ id = "CT-009"; theme = "Agents designing the language"; governing_result = "Frozen evaluators, competing prototypes, Pareto frontiers, adversarial review, a first-principles candidate, and human promotion govern design search."; primary_locations = @("Parts 0 and X"); rule_ids = @("LAB-001", "LAB-002", "LAB-003", "LAB-004", "LAB-005"); decision_ids = @("0017", "0019") },
            [ordered]@{ id = "CT-010"; theme = "Multiple profiles"; governing_result = "Script, Application, Systems, and Critical remain capability selections or monotonic restrictions over one semantic constitution."; primary_locations = @("Part VI"); rule_ids = @("MODE-001", "MODE-002", "MODE-003", "MODE-004"); decision_ids = @("0007", "0019") },
            [ordered]@{ id = "CT-011"; theme = "Standing on the shoulders of giants"; governing_result = "Compiler, language, runtime, testing, construction, and security precedents are used within stated limits and do not substitute for ANVL evidence."; primary_locations = @("Parts IX and XII"); rule_ids = @("ENG-001", "ENG-002", "ENG-003"); decision_ids = @("0017") },
            [ordered]@{ id = "CT-012"; theme = "Fatal-error hardening"; governing_result = "One authority graph, bounded analyses, explicit resources, independent semantics, provenance gates, and fail-closed records prevent silent weakening."; primary_locations = @("Parts 0, II, IV, V, and VII"); rule_ids = @("AUTH-001", "SCHEMA-001", "PRO-002"); decision_ids = @("0001", "0003", "0006") },
            [ordered]@{ id = "CT-013"; theme = "Semantic transliteration"; governing_result = "A versioned Foreign Semantic Graph retains source-specific meaning, fidelity status, provenance, and unresolved obligations through staged migration."; primary_locations = @("Part XIII"); rule_ids = @("MIG-001", "MIG-002", "MIG-003", "MIG-008"); decision_ids = @("0010", "0019") },
            [ordered]@{ id = "CT-014"; theme = "Enterprise and startup fit"; governing_result = "Separate measured adoption contracts share one language, compatibility model, and evidence policy."; primary_locations = @("Part XIII"); rule_ids = @("MIG-009", "MIG-010", "MIG-011", "MIG-012"); decision_ids = @("0010", "0019") },
            [ordered]@{ id = "CT-015"; theme = "Broad application domains"; governing_result = "Embedded, OS, web, mobile, AI and ML, IoT, and other claims require evidence-qualified capability packs outside Core-0."; primary_locations = @("Part XIII"); rule_ids = @("DOMAIN-001", "DOMAIN-002", "DOMAIN-003", "DOMAIN-004", "DOMAIN-005", "DOMAIN-006"); decision_ids = @("0010") },
            [ordered]@{ id = "CT-016"; theme = "Small, fast, simple, and capable"; governing_result = "A freestanding pay-for-use runtime, footprint gates, cost attribution, and complexity budgets constrain growth."; primary_locations = @("Part XIII"); rule_ids = @("LEAN-001", "LEAN-004", "LEAN-005", "LEAN-006", "LEAN-007", "LEAN-008", "LEAN-009", "LEAN-010"); decision_ids = @("0006", "0019") },
            [ordered]@{ id = "CT-017"; theme = "Easy to build and adopt"; governing_result = "First-party tooling, migration, early reference applications, onboarding, and measured pilots provide evidence before broad claims."; primary_locations = @("Parts IX, XI, and XIII"); rule_ids = @("MIG-009", "DOMAIN-001"); decision_ids = @("0010", "0019") },
            [ordered]@{ id = "CT-018"; theme = "Verified semantic transactions and shared obligations"; governing_result = "Humans and optional agents propose changes outside a small deterministic kernel; authority, impact, obligations, evidence, approval, and rollback are checked before atomic application across the lifecycle."; primary_locations = @("Parts 0, III, and X"); rule_ids = @("AGENT-LIFE-001", "AGENT-LIFE-002", "AGENT-LIFE-003", "AGENT-LIFE-004", "PAT-001", "PAT-002", "PAT-003"); decision_ids = @("0009", "0019", "0033", "0034") },
            [ordered]@{ id = "CT-019"; theme = "Competitive floor and innovation ratchet"; governing_result = "Current end-to-end language and toolchain leaders set a refreshed adoption floor; ANVL separately tests measurable advantages and first-principles candidates before evidence-scoped public claims."; primary_locations = @("Parts X, XI, XII, and XIII"); rule_ids = @("ADOPT-009", "ADOPT-010", "ADOPT-011", "ADOPT-012", "ADOPT-013", "ADOPT-014", "ADOPT-015", "ADOPT-016", "ADOPT-017"); decision_ids = @("0010", "0017", "0019") },
            [ordered]@{ id = "CT-020"; theme = "Authority-bounded recovery and recovered design knowledge"; governing_result = "Subsystems name legitimate and quarantined states, explicit fault spans, finite convergence and closure, no-authority recovery, and executable fault injection; historical and adjacent ideas are adopted only with changed conditions, modern owners, conservative baselines, conflicts, evidence, and kill criteria."; primary_locations = @("Parts X and XII"); rule_ids = @("STAB-001", "STAB-002", "STAB-003", "STAB-004", "RESEARCH-001", "RESEARCH-003"); decision_ids = @("0019", "0033") }
        )
    })

    $protocolMethodRows = @(
        [ordered]@{ name = "anvl/initialize"; purpose = "Negotiate schema versions, authority hashes, supported views, limits, and security policy."; operation_class = "initialization"; document_version = "not_applicable"; authority_class = "read_only"; transaction_role = "none"; availability = "enabled"; availability_reason = "M1E-002"; transport_mapping = "LSP initialize initializationOptions.anvl"; request_schema = 'protocol-payloads.schema.json#/$defs/initialize_request'; result_schema = 'protocol-payloads.schema.json#/$defs/initialize_result' },
        [ordered]@{ name = "anvl/document/open"; purpose = "Open source text as a versioned in-memory document."; operation_class = "document"; document_version = "returns_new"; authority_class = "session_write"; transaction_role = "none"; availability = "enabled"; availability_reason = "M1E-002"; transport_mapping = "LSP textDocument/didOpen"; request_schema = 'protocol-payloads.schema.json#/$defs/document_open_request'; result_schema = 'protocol-payloads.schema.json#/$defs/document_open_result' },
        [ordered]@{ name = "anvl/document/change"; purpose = "Apply versioned text edits to an in-memory document and return syntax reuse information."; operation_class = "document"; document_version = "required_base_and_returns_new"; authority_class = "session_write"; transaction_role = "propose"; availability = "enabled"; availability_reason = "M1E-002"; transport_mapping = "LSP textDocument/didChange"; request_schema = 'protocol-payloads.schema.json#/$defs/document_change_request'; result_schema = 'protocol-payloads.schema.json#/$defs/document_change_result' },
        [ordered]@{ name = "anvl/parse"; purpose = "Return full-fidelity syntax or a requested subtree, including recovery nodes."; operation_class = "analysis"; document_version = "required_base"; authority_class = "read_only"; transaction_role = "none"; availability = "enabled"; availability_reason = "M1E-002"; transport_mapping = "LSP custom request"; request_schema = 'protocol-payloads.schema.json#/$defs/parse_request'; result_schema = 'protocol-payloads.schema.json#/$defs/parse_result' },
        [ordered]@{ name = "anvl/analyze"; purpose = "Return diagnostics and typed semantic nodes for a document or scope."; operation_class = "analysis"; document_version = "required_base"; authority_class = "read_only"; transaction_role = "none"; availability = "enabled"; availability_reason = "M1E-002"; transport_mapping = "LSP custom request"; request_schema = 'protocol-payloads.schema.json#/$defs/analyze_request'; result_schema = 'protocol-payloads.schema.json#/$defs/analyze_result' },
        [ordered]@{ name = "anvl/slice"; purpose = "Return a deterministic sufficient semantic slice under declared limits."; operation_class = "analysis"; document_version = "required_base"; authority_class = "read_only"; transaction_role = "none"; availability = "enabled"; availability_reason = "M1E-003"; transport_mapping = "LSP custom request"; request_schema = 'protocol-payloads.schema.json#/$defs/slice_request'; result_schema = 'protocol-payloads.schema.json#/$defs/slice_result' },
        [ordered]@{ name = "anvl/explain"; purpose = "Explain a diagnostic, rule, type, effect, access, or obligation from generated authority and checked facts."; operation_class = "analysis"; document_version = "required_base"; authority_class = "read_only"; transaction_role = "none"; availability = "enabled"; availability_reason = "M1E-003"; transport_mapping = "LSP custom request"; request_schema = 'protocol-payloads.schema.json#/$defs/explain_request'; result_schema = 'protocol-payloads.schema.json#/$defs/explain_result' },
        [ordered]@{ name = "anvl/hole/complete"; purpose = "Return a bounded unranked set of individually checked typed-hole candidates."; operation_class = "analysis"; document_version = "required_base"; authority_class = "read_only"; transaction_role = "propose"; availability = "enabled"; availability_reason = "M1E-003"; transport_mapping = "LSP custom request"; request_schema = 'protocol-payloads.schema.json#/$defs/hole_complete_request'; result_schema = 'protocol-payloads.schema.json#/$defs/hole_complete_result' },
        [ordered]@{ name = "anvl/patch/propose"; purpose = "Construct an immutable proposal bound to exact source or sealed-hole anchors and an exact base snapshot."; operation_class = "change_proposal"; document_version = "required_base"; authority_class = "read_only"; transaction_role = "propose"; availability = "enabled"; availability_reason = "M1E-003"; transport_mapping = "LSP custom request"; request_schema = 'protocol-payloads.schema.json#/$defs/patch_propose_request'; result_schema = 'protocol-payloads.schema.json#/$defs/patch_propose_result' },
        [ordered]@{ name = "anvl/patch/validate"; purpose = "Validate a semantic transaction against an isolated complete compiler state and report impact and obligations."; operation_class = "change_validation"; document_version = "required_base"; authority_class = "read_only"; transaction_role = "validate"; availability = "enabled"; availability_reason = "M1E-003"; transport_mapping = "LSP custom request"; request_schema = 'protocol-payloads.schema.json#/$defs/patch_validate_request'; result_schema = 'protocol-payloads.schema.json#/$defs/patch_validate_result' },
        [ordered]@{ name = "anvl/patch/approval/check"; purpose = "Check an externally issued approval and capability grant against current authenticated host authority without minting authority."; operation_class = "authorization"; document_version = "required_base"; authority_class = "workspace_write"; transaction_role = "approve"; availability = "enabled"; availability_reason = "M1E-003"; transport_mapping = "LSP custom request"; request_schema = 'protocol-payloads.schema.json#/$defs/patch_approval_check_request'; result_schema = 'protocol-payloads.schema.json#/$defs/patch_approval_check_result' },
        [ordered]@{ name = "anvl/patch/apply"; purpose = "Atomically apply a previously validated transaction when exact authority and snapshot preconditions still hold."; operation_class = "change_application"; document_version = "required_base_and_returns_new"; authority_class = "workspace_write"; transaction_role = "apply"; availability = "enabled"; availability_reason = "M1E-003"; transport_mapping = "LSP custom request"; request_schema = 'protocol-payloads.schema.json#/$defs/patch_apply_request'; result_schema = 'protocol-payloads.schema.json#/$defs/patch_apply_result' },
        [ordered]@{ name = "anvl/patch/replay"; purpose = "Recompute and verify ordinary transaction records and exact source inputs without mutating live state."; operation_class = "verification"; document_version = "required_base"; authority_class = "read_only"; transaction_role = "replay"; availability = "enabled"; availability_reason = "M1E-003"; transport_mapping = "LSP custom request"; request_schema = 'protocol-payloads.schema.json#/$defs/patch_replay_request'; result_schema = 'protocol-payloads.schema.json#/$defs/patch_replay_result' },
        [ordered]@{ name = "anvl/cost"; purpose = "Report source and semantic size, changed-node count, compile work, resource obligations, and selected runtime cost explanations."; operation_class = "analysis"; document_version = "required_base"; authority_class = "read_only"; transaction_role = "none"; availability = "enabled"; availability_reason = "M1E-002"; transport_mapping = "LSP custom request"; request_schema = 'protocol-payloads.schema.json#/$defs/cost_request'; result_schema = 'protocol-payloads.schema.json#/$defs/cost_result' }
    )
    foreach ($method in $protocolMethodRows) {
        $method["method_version"] = if ($method.name -ceq "anvl/hole/complete") { "2" } else { "1" }
    }
    Add-Json "protocol-methods.json" ([ordered]@{
        schema = "anvl-protocol-methods/$releaseVersion"
        protocol_version = $protocolVersion
        transport = "JSON-RPC 2.0"
        baseline = "transport-neutral kernel with LSP 3.18 stdio facade"
        status = "implemented_m1e_003_verified_transactions"
        payload_schema_gate = "satisfied_M1E-003"
        methods = $protocolMethodRows
    })

    Add-Json "semantic-transaction-model.json" ([ordered]@{
        schema = "anvl-semantic-transaction-model/$releaseVersion"
        status = "research_architecture_baseline"
        thesis = "Humans and optional agents propose capability-safe, evidence-carrying semantic transactions outside a small deterministic kernel; only the kernel validates obligations and authorizes atomic application."
        trust_boundary = "deterministic_validator"
        phases = @("propose", "validate", "approve", "apply", "replay")
        lifecycle_scopes = @("source", "dependencies", "artifacts", "infrastructure", "authority", "external_state")
        obligation_domains = @("type", "effect", "access", "contract", "resource", "interface_evolution", "unsafe_ffi", "package_supply_chain", "build", "deployment", "authority")
        discharge_modes = @("static_check", "mechanized_proof", "independent_semantics", "translation_validation", "conformance_test", "checked_runtime_guard", "human_approval")
        obligation_states = @("open", "discharged", "guarded", "deferred", "rejected")
        required_transaction_fields = @("authority_preconditions", "intent", "proposer", "change_payloads", "declared_effects", "requested_capabilities", "affected_targets", "impact", "obligations", "evidence", "rollback", "validation_result", "approval")
        invariants = @("ai_is_optional", "proposer_cannot_self_authorize", "unknown_authority_fields_fail_closed", "validation_uses_complete_compiler_state", "budget_limited_validation_cannot_apply", "apply_is_atomic", "unresolved_obligations_remain_explicit", "evidence_is_replayable", "capability_delta_is_transitive", "rollback_is_declared_before_apply")
        frontier_ids = @("F-M1B-OBLIGATION-FABRIC", "F-M1B-MEMORY-ARCH", "F-M1C-SEMANTIC-IDENTITY", "F-M1E-INCOMPLETE-PROGRAMS", "F-M1E-SEMANTIC-TRANSACTIONS", "F-M1E-CAPABILITY-LINEAGE", "F-MIG-FSG-ARCHITECTURE", "F-MODE-PROFILE-RUNTIME", "F-M1E-HUMAN-AGENT-USABILITY", "F-ADOPT-EARLY-VERTICAL")
    })

    $string = [ordered]@{ type = "string" }
    $hashString = [ordered]@{ type = "string"; pattern = '^sha256:[0-9a-f]{64}$' }
    $stringArray = [ordered]@{ type = "array"; items = [ordered]@{ type = "string" } }
    $schemas = [ordered]@{}

    $traceTheme = [ordered]@{
        type = "object"
        additionalProperties = $false
        required = @("id", "theme", "governing_result", "primary_locations", "rule_ids", "decision_ids")
        properties = [ordered]@{
            id = [ordered]@{ type = "string"; pattern = '^CT-[0-9]{3}$' }
            theme = [ordered]@{ type = "string"; minLength = 1 }
            governing_result = [ordered]@{ type = "string"; minLength = 1 }
            primary_locations = [ordered]@{ type = "array"; minItems = 1; uniqueItems = $true; items = [ordered]@{ type = "string"; minLength = 1 } }
            rule_ids = [ordered]@{ type = "array"; minItems = 1; uniqueItems = $true; items = [ordered]@{ type = "string"; pattern = '^[A-Z]+(?:-[A-Z]+)*-[0-9]{3}$' } }
            decision_ids = [ordered]@{ type = "array"; minItems = 1; uniqueItems = $true; items = [ordered]@{ type = "string"; pattern = '^[0-9]{4}$' } }
        }
    }
    $schemas["conversation-traceability.schema.json"] = New-StrictSchema "anvl-conversation-traceability" @("schema", "policy", "themes") ([ordered]@{
        schema = [ordered]@{ const = "anvl-conversation-traceability/$releaseVersion" }
        policy = [ordered]@{ const = "completeness_and_change_control_not_core_semantics" }
        themes = [ordered]@{ type = "array"; minItems = 1; items = $traceTheme }
    })
    $protocolMethod = [ordered]@{
        type = "object"
        additionalProperties = $false
        required = @("name", "purpose", "operation_class", "document_version", "authority_class", "transaction_role", "availability", "availability_reason", "transport_mapping", "request_schema", "result_schema", "method_version")
        properties = [ordered]@{
            name = [ordered]@{ type = "string"; pattern = '^anvl/[a-z]+(?:/[a-z]+)*$' }
            purpose = [ordered]@{ type = "string"; minLength = 1 }
            operation_class = [ordered]@{ enum = @("initialization", "document", "analysis", "change_proposal", "change_validation", "authorization", "change_application", "verification") }
            document_version = [ordered]@{ enum = @("not_applicable", "required_base", "returns_new", "required_base_and_returns_new") }
            authority_class = [ordered]@{ enum = @("read_only", "session_write", "workspace_write") }
            transaction_role = [ordered]@{ enum = @("none", "propose", "validate", "approve", "apply", "replay") }
            availability = [ordered]@{ enum = @("enabled", "unavailable") }
            availability_reason = [ordered]@{ enum = @("M1E-002", "M1E-003") }
            transport_mapping = [ordered]@{ type = "string"; minLength = 1 }
            request_schema = [ordered]@{ type = "string"; pattern = '^protocol-payloads\.schema\.json#/\$defs/[a-z][a-z0-9_]*$' }
            result_schema = [ordered]@{ type = "string"; pattern = '^protocol-payloads\.schema\.json#/\$defs/[a-z][a-z0-9_]*$' }
            method_version = [ordered]@{ type = "string"; pattern = '^[1-9][0-9]*$' }
        }
    }
    $schemas["protocol-methods.schema.json"] = New-StrictSchema "anvl-protocol-methods" @("schema", "protocol_version", "transport", "baseline", "status", "payload_schema_gate", "methods") ([ordered]@{
        schema = [ordered]@{ const = "anvl-protocol-methods/$releaseVersion" }
        protocol_version = [ordered]@{ const = $protocolVersion }
        transport = [ordered]@{ const = "JSON-RPC 2.0" }
        baseline = [ordered]@{ const = "transport-neutral kernel with LSP 3.18 stdio facade" }
        status = [ordered]@{ const = "implemented_m1e_003_verified_transactions" }
        payload_schema_gate = [ordered]@{ const = "satisfied_M1E-003" }
        methods = [ordered]@{ type = "array"; minItems = 1; items = $protocolMethod }
    })
    $schemas["semantic-transaction-model.schema.json"] = New-StrictSchema "anvl-semantic-transaction-model" @("schema", "status", "thesis", "trust_boundary", "phases", "lifecycle_scopes", "obligation_domains", "discharge_modes", "obligation_states", "required_transaction_fields", "invariants", "frontier_ids") ([ordered]@{
        schema = [ordered]@{ const = "anvl-semantic-transaction-model/$releaseVersion" }
        status = [ordered]@{ const = "research_architecture_baseline" }
        thesis = [ordered]@{ type = "string"; minLength = 1 }
        trust_boundary = [ordered]@{ const = "deterministic_validator" }
        phases = [ordered]@{ type = "array"; minItems = 5; uniqueItems = $true; items = [ordered]@{ enum = @("propose", "validate", "approve", "apply", "replay") } }
        lifecycle_scopes = [ordered]@{ type = "array"; minItems = 1; uniqueItems = $true; items = [ordered]@{ enum = @("source", "dependencies", "artifacts", "infrastructure", "authority", "external_state") } }
        obligation_domains = [ordered]@{ type = "array"; minItems = 1; uniqueItems = $true; items = [ordered]@{ enum = @("type", "effect", "access", "contract", "resource", "interface_evolution", "unsafe_ffi", "package_supply_chain", "build", "deployment", "authority") } }
        discharge_modes = [ordered]@{ type = "array"; minItems = 1; uniqueItems = $true; items = [ordered]@{ enum = @("static_check", "mechanized_proof", "independent_semantics", "translation_validation", "conformance_test", "checked_runtime_guard", "human_approval") } }
        obligation_states = [ordered]@{ type = "array"; minItems = 1; uniqueItems = $true; items = [ordered]@{ enum = @("open", "discharged", "guarded", "deferred", "rejected") } }
        required_transaction_fields = [ordered]@{ type = "array"; minItems = 1; uniqueItems = $true; items = [ordered]@{ enum = @("authority_preconditions", "intent", "proposer", "change_payloads", "declared_effects", "requested_capabilities", "affected_targets", "impact", "obligations", "evidence", "rollback", "validation_result", "approval") } }
        invariants = [ordered]@{ type = "array"; minItems = 1; uniqueItems = $true; items = [ordered]@{ enum = @("ai_is_optional", "proposer_cannot_self_authorize", "unknown_authority_fields_fail_closed", "validation_uses_complete_compiler_state", "budget_limited_validation_cannot_apply", "apply_is_atomic", "unresolved_obligations_remain_explicit", "evidence_is_replayable", "capability_delta_is_transitive", "rollback_is_declared_before_apply") } }
        frontier_ids = [ordered]@{ type = "array"; minItems = 1; uniqueItems = $true; items = [ordered]@{ type = "string"; pattern = '^F-[A-Z0-9-]+$' } }
    })

    $nonEmptyString = [ordered]@{ type = "string"; minLength = 1 }
    $protocolContextProperties = [ordered]@{
        schema = [ordered]@{ const = "anvl-protocol-context/1" }
        protocol_version = [ordered]@{ const = $protocolVersion }
        profile = [ordered]@{ const = "core0-analysis" }
        specification_graph_hash = $hashString
        rule_set_hash = $hashString
        semantic_configuration_hash = $hashString
        diagnostic_registry_hash = $hashString
        schema_set_hash = $hashString
        edition = [ordered]@{ const = $edition }
    }
    $protocolContext = [ordered]@{
        type = "object"; additionalProperties = $false
        required = @($protocolContextProperties.Keys)
        properties = $protocolContextProperties
    }
    $schemas["protocol-context.schema.json"] = New-StrictSchema "anvl-protocol-context" @($protocolContextProperties.Keys) $protocolContextProperties

    $snapshotProperties = [ordered]@{
        schema = [ordered]@{ const = "anvl-protocol-snapshot/1" }
        document = [ordered]@{ type = "string"; minLength = 1; maxLength = 4096 }
        version = [ordered]@{ type = "integer"; minimum = 0 }
        content_hash = $hashString
        byte_length = [ordered]@{ type = "integer"; minimum = 0 }
        generation = [ordered]@{ type = "integer"; minimum = 1 }
        state = [ordered]@{ enum = @("operational", "quarantined") }
    }
    $snapshot = [ordered]@{
        type = "object"; additionalProperties = $false
        required = @("schema", "document", "version", "content_hash")
        properties = $snapshotProperties
    }
    $schemas["protocol-snapshot.schema.json"] = New-StrictSchema "anvl-protocol-snapshot" @("schema", "document", "version", "content_hash") $snapshotProperties

    $limitNames = @("max_header_bytes", "max_message_bytes", "max_json_depth", "max_json_items", "max_documents", "max_source_bytes", "max_edits", "max_response_bytes", "max_operations", "max_nodes", "max_diagnostics")
    $limitProperties = [ordered]@{}
    foreach ($name in $limitNames) { $limitProperties[$name] = [ordered]@{ type = "integer"; minimum = 1 } }
    $protocolLimits = [ordered]@{ type = "object"; additionalProperties = $false; required = $limitNames; properties = $limitProperties }
    $schemas["protocol-limits.schema.json"] = New-StrictSchema "anvl-protocol-limits" $limitNames $limitProperties

    $completenessProperties = [ordered]@{
        schema = [ordered]@{ const = "anvl-protocol-completeness/1" }
        status = [ordered]@{ enum = @("complete", "approximate", "budget_limited") }
        reason = $nonEmptyString
        minimality = [ordered]@{ const = "not_claimed" }
        omissions = [ordered]@{ type = "array"; items = [ordered]@{ type = "object"; additionalProperties = $false; required = @("kind", "reason"); properties = [ordered]@{ kind = $nonEmptyString; reason = $nonEmptyString } } }
    }
    $protocolCompleteness = [ordered]@{ type = "object"; additionalProperties = $false; required = @($completenessProperties.Keys); properties = $completenessProperties }

    $protocolErrorCodes = @(
        "ambiguous_hole", "ambiguous_hole_anchor", "approval_revoked", "approval_scope_mismatch",
        "authenticated_host_required", "budget_limited", "candidate_source_rejected", "complete_build_required",
        "complete_slice_unavailable", "complete_syntax_required", "const_config_failed", "document_generation_overflow",
        "document_version_overflow", "duplicate_schema", "hole_span_invalid", "hole_type_unknown",
        "initialize_already_received", "invalid_analysis_limits", "invalid_analyze_query", "invalid_authority",
        "invalid_authority_hash", "invalid_completeness_policy", "invalid_cost_query", "invalid_edit_boundary",
        "invalid_edit_range", "invalid_explain_query", "invalid_hole_query", "invalid_input",
        "invalid_json_shape", "invalid_lifecycle", "invalid_limits", "invalid_params",
        "invalid_parse_query", "invalid_patch_proposal", "invalid_request", "invalid_revocation_record",
        "invalid_semantic_limits", "invalid_slice_query", "invalid_snapshot", "invalid_source_edits",
        "invalid_transaction_base", "invalid_transaction_identity", "invalid_transaction_validation", "invalid_utf8",
        "json_depth_limit", "json_item_limit", "lex_failed", "method_not_found",
        "method_unavailable", "missing_document", "module_identity_missing", "notification_required",
        "obligation_rule_missing", "parse_failed", "protocol_mismatch", "quarantined_document",
        "replay_application_mismatch", "replay_base_mismatch", "replay_stage_mismatch", "request_cancelled",
        "resolve_failed", "response_limit_before_commit", "semantic_anchor_missing", "semantic_context_failed",
        "semantic_materialization_failed", "server_not_initialized", "stale_anchor_bytes", "stale_authority_context",
        "stale_semantic_anchor", "stale_snapshot", "stale_transaction_base", "stale_transaction_snapshot",
        "transaction_already_applied", "transaction_limits_mismatch", "transport_mapping_only", "tree_projection_limit",
        "type_check_failed", "unknown_explanation_subject", "unknown_hole", "unknown_query",
        "unknown_slice_root", "unsupported_anchor_kind", "unsupported_authority_context", "unsupported_capability_mapping",
        "unsupported_schema"
    )
    $errorProperties = [ordered]@{
        schema = [ordered]@{ const = "anvl-protocol-error/1" }
        code = [ordered]@{ enum = $protocolErrorCodes }
        reason = $nonEmptyString
        retryable = [ordered]@{ type = "boolean" }
    }
    $schemas["protocol-error.schema.json"] = New-StrictSchema "anvl-protocol-error" @("schema", "code") $errorProperties

    $availabilityProperties = [ordered]@{
        schema = [ordered]@{ const = "anvl-protocol-method-availability/1" }
        method = [ordered]@{ type = "string"; pattern = '^anvl/[a-z]+(?:/[a-z]+)*$' }
        version = [ordered]@{ const = "1" }
        status = [ordered]@{ enum = @("enabled", "unavailable", "unsupported") }
        reason = [ordered]@{ enum = @("m1e_002", "m1e_003", "m1e_003_required", "unsupported") }
        request_schema = $nonEmptyString
        result_schema = $nonEmptyString
    }
    $methodAvailability = [ordered]@{ type = "object"; additionalProperties = $false; required = @($availabilityProperties.Keys); properties = $availabilityProperties }
    $schemas["protocol-method-availability.schema.json"] = New-StrictSchema "anvl-protocol-method-availability" @($availabilityProperties.Keys) $availabilityProperties

    $sourceEdit = [ordered]@{
        type = "object"; additionalProperties = $false
        required = @("byte_start", "byte_end", "original_hash", "replacement_utf8")
        properties = [ordered]@{
            byte_start = [ordered]@{ type = "integer"; minimum = 0 }
            byte_end = [ordered]@{ type = "integer"; minimum = 0 }
            original_hash = $hashString
            replacement_utf8 = [ordered]@{ type = "string" }
        }
    }
    $sourceEditPayloadProperties = [ordered]@{
        schema = [ordered]@{ const = "anvl-source-edit-payload/1" }
        id = $hashString
        document = $nonEmptyString
        base_version = [ordered]@{ type = "integer"; minimum = 0 }
        base_content_hash = $hashString
        edits = [ordered]@{ type = "array"; items = $sourceEdit }
    }
    $sourceEditPayload = [ordered]@{ type = "object"; additionalProperties = $false; required = @($sourceEditPayloadProperties.Keys); properties = $sourceEditPayloadProperties }

    $capabilityRequirementProperties = [ordered]@{
        schema = [ordered]@{ const = "anvl-capability-requirement/1" }
        id = $hashString
        source = $nonEmptyString
        resource = $nonEmptyString
        actions = [ordered]@{ type = "array"; minItems = 1; uniqueItems = $true; items = $nonEmptyString }
        scope = $nonEmptyString
        policy = $nonEmptyString
        transitive = [ordered]@{ type = "array"; uniqueItems = $true; items = $hashString }
    }
    $capabilityRequirement = [ordered]@{ type = "object"; additionalProperties = $false; required = @($capabilityRequirementProperties.Keys); properties = $capabilityRequirementProperties }
    $schemas["capability-requirement.schema.json"] = New-StrictSchema "anvl-capability-requirement" @($capabilityRequirementProperties.Keys) $capabilityRequirementProperties

    $capabilityDeltaProperties = [ordered]@{
        schema = [ordered]@{ const = "anvl-capability-delta/1" }
        id = $hashString
        before = [ordered]@{ type = "array"; uniqueItems = $true; items = $hashString }
        after = [ordered]@{ type = "array"; uniqueItems = $true; items = $hashString }
        added = [ordered]@{ type = "array"; uniqueItems = $true; items = $hashString }
        removed = [ordered]@{ type = "array"; uniqueItems = $true; items = $hashString }
    }
    $capabilityDelta = [ordered]@{ type = "object"; additionalProperties = $false; required = @($capabilityDeltaProperties.Keys); properties = $capabilityDeltaProperties }
    $schemas["capability-delta.schema.json"] = New-StrictSchema "anvl-capability-delta" @($capabilityDeltaProperties.Keys) $capabilityDeltaProperties

    $capabilityGrantProperties = [ordered]@{
        schema = [ordered]@{ const = "anvl-capability-grant/1" }
        id = $hashString
        issuer = $nonEmptyString
        subject = $nonEmptyString
        audience = $nonEmptyString
        resource = $nonEmptyString
        actions = [ordered]@{ type = "array"; minItems = 1; uniqueItems = $true; items = $nonEmptyString }
        scope = $nonEmptyString
        policy = $nonEmptyString
        not_before = [ordered]@{ type = "integer"; minimum = 0 }
        expires_at = [ordered]@{ type = "integer"; minimum = 0 }
        revocation_epoch = [ordered]@{ type = "integer"; minimum = 0 }
        approval = $hashString
    }
    $capabilityGrant = [ordered]@{ type = "object"; additionalProperties = $false; required = @($capabilityGrantProperties.Keys); properties = $capabilityGrantProperties }
    $schemas["capability-grant.schema.json"] = New-StrictSchema "anvl-capability-grant" @($capabilityGrantProperties.Keys) $capabilityGrantProperties

    $capabilityRevocationProperties = [ordered]@{
        schema = [ordered]@{ const = "anvl-capability-revocation/1" }
        id = $hashString
        grant = $hashString
        lineage = $hashString
        issuer = $nonEmptyString
        generation = [ordered]@{ type = "integer"; minimum = 0 }
        reason = $nonEmptyString
    }
    $schemas["capability-revocation.schema.json"] = New-StrictSchema "anvl-capability-revocation" @($capabilityRevocationProperties.Keys) $capabilityRevocationProperties

    $capabilityLineageProperties = [ordered]@{
        schema = [ordered]@{ const = "anvl-capability-lineage/1" }
        id = $hashString
        parent = [ordered]@{ type = @("string", "null"); pattern = '^sha256:[0-9a-f]{64}$' }
        grant = $hashString
        attenuation_depth = [ordered]@{ type = "integer"; minimum = 0 }
        revocation_epoch = [ordered]@{ type = "integer"; minimum = 0 }
    }
    $schemas["capability-lineage.schema.json"] = New-StrictSchema "anvl-capability-lineage" @($capabilityLineageProperties.Keys) $capabilityLineageProperties

    $proposalProperties = [ordered]@{
        schema = [ordered]@{ const = "anvl-transaction-proposal/1" }
        id = $hashString
        proposer = $nonEmptyString
        intent = $nonEmptyString
        context = $protocolContext
        bases = [ordered]@{ type = "array"; minItems = 1; items = $snapshot }
        payload = $sourceEditPayload
        declared_requirements = [ordered]@{ type = "array"; items = $capabilityRequirement }
        claimed_impact = [ordered]@{ type = "array"; uniqueItems = $true; items = $nonEmptyString }
        rollback_preimage_hash = $hashString
    }
    $transactionProposal = [ordered]@{ type = "object"; additionalProperties = $false; required = @($proposalProperties.Keys); properties = $proposalProperties }
    $schemas["transaction-proposal.schema.json"] = New-StrictSchema "anvl-transaction-proposal" @($proposalProperties.Keys) $proposalProperties

    $validationProperties = [ordered]@{
        schema = [ordered]@{ const = "anvl-transaction-validation-receipt/1" }
        id = $hashString
        proposal = $hashString
        validator = $nonEmptyString
        authority_context_hash = $hashString
        status = [ordered]@{ enum = @("accepted", "rejected", "incomplete") }
        complete = [ordered]@{ type = "boolean" }
        capability_delta = $capabilityDelta
        obligations = [ordered]@{ type = "array"; uniqueItems = $true; items = $nonEmptyString }
        evidence = [ordered]@{ type = "array"; uniqueItems = $true; items = $hashString }
    }
    $validationReceipt = [ordered]@{ type = "object"; additionalProperties = $false; required = @($validationProperties.Keys); properties = $validationProperties }
    $schemas["transaction-validation-receipt.schema.json"] = New-StrictSchema "anvl-transaction-validation-receipt" @($validationProperties.Keys) $validationProperties

    $approvalProperties = [ordered]@{
        schema = [ordered]@{ const = "anvl-transaction-approval-grant/1" }
        id = $hashString
        proposal = $hashString
        validation = $hashString
        approver = $nonEmptyString
        subject = $nonEmptyString
        audience = $nonEmptyString
        scope = $nonEmptyString
        capability_delta = $hashString
        policy = $nonEmptyString
        valid_after = [ordered]@{ type = "integer"; minimum = 0 }
        expires_at = [ordered]@{ type = "integer"; minimum = 0 }
        revocation_epoch = [ordered]@{ type = "integer"; minimum = 0 }
    }
    $approvalGrant = [ordered]@{ type = "object"; additionalProperties = $false; required = @($approvalProperties.Keys); properties = $approvalProperties }
    $schemas["transaction-approval-grant.schema.json"] = New-StrictSchema "anvl-transaction-approval-grant" @($approvalProperties.Keys) $approvalProperties

    $applicationProperties = [ordered]@{
        schema = [ordered]@{ const = "anvl-transaction-application-receipt/1" }
        id = $hashString
        proposal = $hashString
        validation = $hashString
        approval = $hashString
        pre_generation = [ordered]@{ type = "integer"; minimum = 0 }
        rollback_hash = $hashString
        outcome = [ordered]@{ enum = @("committed", "rolled_back", "not_applied") }
        post_generation = [ordered]@{ type = @("integer", "null"); minimum = 0 }
    }
    $applicationReceipt = [ordered]@{ type = "object"; additionalProperties = $false; required = @($applicationProperties.Keys); properties = $applicationProperties }
    $schemas["transaction-application-receipt.schema.json"] = New-StrictSchema "anvl-transaction-application-receipt" @($applicationProperties.Keys) $applicationProperties

    # Version 1 transaction records remain readable historical data. Only these
    # separately versioned Decision 0034 records are accepted by live change methods.
    $transactionSnapshot = [ordered]@{
        type = "object"; additionalProperties = $false
        required = @($snapshotProperties.Keys)
        properties = $snapshotProperties
    }
    $sourceAnchorV2Properties = [ordered]@{
        kind = [ordered]@{ enum = @("semantic", "syntax") }
        node_id = $hashString
        node_kind = $nonEmptyString
        node_content_hash = $hashString
        ordinal_path = [ordered]@{ type = "array"; items = [ordered]@{ type = "integer"; minimum = 0 } }
        byte_start = [ordered]@{ type = "integer"; minimum = 0 }
        byte_end = [ordered]@{ type = "integer"; minimum = 0 }
        original_hash = $hashString
        provenance_document = [ordered]@{ type = @("string", "null") }
        provenance_version = [ordered]@{ type = @("integer", "null"); minimum = 0 }
    }
    $sourceAnchorV2 = [ordered]@{ type = "object"; additionalProperties = $false; required = @($sourceAnchorV2Properties.Keys); properties = $sourceAnchorV2Properties }
    $schemas["source-anchor-v2.schema.json"] = New-StrictSchema "anvl-source-anchor-v2" @($sourceAnchorV2Properties.Keys) $sourceAnchorV2Properties

    $sourceEditV2 = [ordered]@{
        type = "object"; additionalProperties = $false
        required = @("operation", "anchor", "replacement_utf8")
        properties = [ordered]@{
            operation = [ordered]@{ const = "replace_node" }
            anchor = $sourceAnchorV2
            replacement_utf8 = [ordered]@{ type = "string" }
        }
    }
    $sourceEditPayloadV2Properties = [ordered]@{
        schema = [ordered]@{ const = "anvl-source-edit-payload/2" }
        id = $hashString
        document = $nonEmptyString
        base_version = [ordered]@{ type = "integer"; minimum = 0 }
        base_generation = [ordered]@{ type = "integer"; minimum = 1 }
        base_content_hash = $hashString
        base_byte_length = [ordered]@{ type = "integer"; minimum = 0 }
        edits = [ordered]@{ type = "array"; minItems = 1; items = $sourceEditV2 }
    }
    $sourceEditPayloadV2 = [ordered]@{ type = "object"; additionalProperties = $false; required = @($sourceEditPayloadV2Properties.Keys); properties = $sourceEditPayloadV2Properties }
    $schemas["source-edit-payload-v2.schema.json"] = New-StrictSchema "anvl-source-edit-payload-v2" @($sourceEditPayloadV2Properties.Keys) $sourceEditPayloadV2Properties

    $rollbackPlanV2 = [ordered]@{
        type = "object"; additionalProperties = $false
        required = @("strategy", "preimage_hash")
        properties = [ordered]@{ strategy = [ordered]@{ const = "validated_inverse_transaction" }; preimage_hash = $hashString }
    }
    $proposalV2Properties = [ordered]@{
        schema = [ordered]@{ const = "anvl-transaction-proposal/2" }
        id = $hashString
        proposer = $nonEmptyString
        intent = [ordered]@{ type = "string"; minLength = 1; maxLength = 512 }
        context = $protocolContext
        bases = [ordered]@{ type = "array"; minItems = 1; maxItems = 1; items = $transactionSnapshot }
        limits = $protocolLimits
        payload = $sourceEditPayloadV2
        declared_requirements = [ordered]@{ type = "array"; minItems = 1; items = $capabilityRequirement }
        claimed_impact = [ordered]@{ type = "array"; uniqueItems = $true; items = $nonEmptyString }
        rollback = $rollbackPlanV2
    }
    $transactionProposalV2 = [ordered]@{ type = "object"; additionalProperties = $false; required = @($proposalV2Properties.Keys); properties = $proposalV2Properties }
    $schemas["transaction-proposal-v2.schema.json"] = New-StrictSchema "anvl-transaction-proposal-v2" @($proposalV2Properties.Keys) $proposalV2Properties

    $capabilityDeltaV2Properties = [ordered]@{
        schema = [ordered]@{ const = "anvl-capability-delta/2" }
        id = $hashString
        before = [ordered]@{ type = "array"; uniqueItems = $true; items = $hashString }
        after = [ordered]@{ type = "array"; uniqueItems = $true; items = $hashString }
        added = [ordered]@{ type = "array"; uniqueItems = $true; items = $hashString }
        removed = [ordered]@{ type = "array"; uniqueItems = $true; items = $hashString }
        requirements = [ordered]@{ type = "array"; items = $capabilityRequirement }
    }
    $capabilityDeltaV2 = [ordered]@{ type = "object"; additionalProperties = $false; required = @($capabilityDeltaV2Properties.Keys); properties = $capabilityDeltaV2Properties }
    $schemas["capability-delta-v2.schema.json"] = New-StrictSchema "anvl-capability-delta-v2" @($capabilityDeltaV2Properties.Keys) $capabilityDeltaV2Properties

    $validationV2Properties = [ordered]@{
        schema = [ordered]@{ const = "anvl-transaction-validation-receipt/2" }
        id = $hashString
        proposal = $hashString
        validator = [ordered]@{ const = "anvl-service:complete-compiler" }
        authority_context_hash = $hashString
        status = [ordered]@{ enum = @("accepted", "rejected") }
        complete = [ordered]@{ const = $true }
        base = $transactionSnapshot
        candidate = $transactionSnapshot
        interface_before = [ordered]@{ type = "array"; uniqueItems = $true; items = $nonEmptyString }
        interface_after = [ordered]@{ type = "array"; uniqueItems = $true; items = $nonEmptyString }
        capability_delta = $capabilityDeltaV2
        obligations = [ordered]@{ type = "array"; uniqueItems = $true; items = $nonEmptyString }
        evidence = [ordered]@{ type = "array"; minItems = 1; uniqueItems = $true; items = $hashString }
    }
    $validationReceiptV2 = [ordered]@{ type = "object"; additionalProperties = $false; required = @($validationV2Properties.Keys); properties = $validationV2Properties }
    $schemas["transaction-validation-receipt-v2.schema.json"] = New-StrictSchema "anvl-transaction-validation-receipt-v2" @($validationV2Properties.Keys) $validationV2Properties

    $approvalV2Properties = [ordered]@{
        schema = [ordered]@{ const = "anvl-transaction-approval-grant/2" }
        id = $hashString
        proposal = $hashString
        validation = $hashString
        capability_delta = $hashString
        issuer = $nonEmptyString
        approver = $nonEmptyString
        subject = $nonEmptyString
        audience = $nonEmptyString
        resource = $nonEmptyString
        actions = [ordered]@{ type = "array"; minItems = 1; uniqueItems = $true; items = $nonEmptyString }
        scope = $nonEmptyString
        policy = $nonEmptyString
        valid_from_generation = [ordered]@{ type = "integer"; minimum = 1 }
        valid_through_generation = [ordered]@{ type = "integer"; minimum = 1 }
        parent = [ordered]@{ type = @("string", "null"); pattern = '^sha256:[0-9a-f]{64}$' }
        attenuation_depth = [ordered]@{ type = "integer"; minimum = 0 }
        revocation_epoch = [ordered]@{ type = "integer"; minimum = 0 }
    }
    $approvalGrantV2 = [ordered]@{ type = "object"; additionalProperties = $false; required = @($approvalV2Properties.Keys); properties = $approvalV2Properties }
    $schemas["transaction-approval-grant-v2.schema.json"] = New-StrictSchema "anvl-transaction-approval-grant-v2" @($approvalV2Properties.Keys) $approvalV2Properties

    $applicationV2Properties = [ordered]@{
        schema = [ordered]@{ const = "anvl-transaction-application-receipt/2" }
        id = $hashString
        proposal = $hashString
        validation = $hashString
        approval = $hashString
        pre = $transactionSnapshot
        post = $transactionSnapshot
        rollback_preimage_hash = $hashString
        outcome = [ordered]@{ const = "committed" }
        replay_evidence = $hashString
    }
    $applicationReceiptV2 = [ordered]@{ type = "object"; additionalProperties = $false; required = @($applicationV2Properties.Keys); properties = $applicationV2Properties }
    $schemas["transaction-application-receipt-v2.schema.json"] = New-StrictSchema "anvl-transaction-application-receipt-v2" @($applicationV2Properties.Keys) $applicationV2Properties

    $workUsed = [ordered]@{
        type = "object"; additionalProperties = $false
        required = @("operations", "nodes", "diagnostics", "response_bytes")
        properties = [ordered]@{
            operations = [ordered]@{ type = "integer"; minimum = 0 }
            nodes = [ordered]@{ type = "integer"; minimum = 0 }
            diagnostics = [ordered]@{ type = "integer"; minimum = 0 }
            response_bytes = [ordered]@{ type = "integer"; minimum = 0 }
        }
    }
    $queryBase = [ordered]@{
        context = $protocolContext
        snapshot = $snapshot
        limits = $protocolLimits
        completeness_policy = [ordered]@{ enum = @("complete_only", "allow_approximate") }
        scope = [ordered]@{ const = "document" }
    }
    $parseRequestProperties = [ordered]@{} + $queryBase
    $parseRequestProperties.view = [ordered]@{ enum = @("full_fidelity", "summary") }
    $parseRequest = [ordered]@{ type = "object"; additionalProperties = $false; required = @($parseRequestProperties.Keys); properties = $parseRequestProperties }
    $analyzeRequestProperties = [ordered]@{} + $queryBase
    $analyzeRequestProperties.view = [ordered]@{ const = "surface" }
    $analyzeRequestProperties.phases = [ordered]@{ type = "array"; uniqueItems = $true; items = $nonEmptyString }
    $analyzeRequestProperties.roots = [ordered]@{ type = "array"; uniqueItems = $true; items = $nonEmptyString }
    $analyzeRequest = [ordered]@{ type = "object"; additionalProperties = $false; required = @($queryBase.Keys); properties = $analyzeRequestProperties }
    $costRequest = [ordered]@{ type = "object"; additionalProperties = $false; required = @($queryBase.Keys); properties = $queryBase }
    $sliceRequestProperties = [ordered]@{} + $queryBase
    $sliceRequestProperties.roots = [ordered]@{ type = "array"; minItems = 1; uniqueItems = $true; items = $nonEmptyString }
    $sliceRequest = [ordered]@{ type = "object"; additionalProperties = $false; required = @($sliceRequestProperties.Keys); properties = $sliceRequestProperties }
    $explainRequestProperties = [ordered]@{} + $queryBase
    $explainRequestProperties.subject = $nonEmptyString
    $explainRequest = [ordered]@{ type = "object"; additionalProperties = $false; required = @($explainRequestProperties.Keys); properties = $explainRequestProperties }
    $holeRequestProperties = [ordered]@{} + $queryBase
    $holeRequestProperties.cursor = [ordered]@{ type = "integer"; minimum = 0 }
    $holeRequestProperties.subject = $nonEmptyString
    $holeCompleteRequest = [ordered]@{ type = "object"; additionalProperties = $false; required = @($queryBase.Keys); properties = $holeRequestProperties; oneOf = @([ordered]@{ required = @("cursor") }, [ordered]@{ required = @("subject") }) }

    $proposedEdit = [ordered]@{
        type = "object"; additionalProperties = $false
        required = @("operation", "anchor_kind", "byte_start", "byte_end", "replacement_utf8")
        properties = [ordered]@{
            operation = [ordered]@{ const = "replace_node" }
            anchor_kind = [ordered]@{ enum = @("semantic", "syntax") }
            byte_start = [ordered]@{ type = "integer"; minimum = 0 }
            byte_end = [ordered]@{ type = "integer"; minimum = 0 }
            replacement_utf8 = [ordered]@{ type = "string" }
        }
    }
    $patchProposeRequestProperties = [ordered]@{
        context = $protocolContext
        snapshot = $snapshot
        limits = $protocolLimits
        proposer = $nonEmptyString
        intent = [ordered]@{ type = "string"; minLength = 1; maxLength = 512 }
        edits = [ordered]@{ type = "array"; minItems = 1; items = $proposedEdit }
        declared_actions = [ordered]@{ type = "array"; uniqueItems = $true; items = [ordered]@{ enum = @("document:write", "program:effect:alloc", "program:effect:io", "program:effect:panic") } }
        claimed_impact = [ordered]@{ type = "array"; uniqueItems = $true; items = $nonEmptyString }
        rollback = [ordered]@{ const = "validated_inverse_transaction" }
    }
    $patchProposeRequest = [ordered]@{ type = "object"; additionalProperties = $false; required = @("context", "snapshot", "limits", "proposer", "intent", "edits", "claimed_impact", "rollback"); properties = $patchProposeRequestProperties }
    $patchValidateRequestProperties = [ordered]@{ context = $protocolContext; snapshot = $transactionSnapshot; limits = $protocolLimits; proposal = $transactionProposalV2 }
    $patchValidateRequest = [ordered]@{ type = "object"; additionalProperties = $false; required = @($patchValidateRequestProperties.Keys); properties = $patchValidateRequestProperties }
    $patchApplyRequestProperties = [ordered]@{ context = $protocolContext; snapshot = $transactionSnapshot; limits = $protocolLimits; proposal = $transactionProposalV2; validation = $validationReceiptV2; approval = $approvalGrantV2; revocations = [ordered]@{ type = "array"; items = [ordered]@{ type = "object"; additionalProperties = $false; required = @($capabilityRevocationProperties.Keys); properties = $capabilityRevocationProperties } }; current_revocation_epoch = [ordered]@{ type = "integer"; minimum = 0 } }
    $patchApplyRequest = [ordered]@{ type = "object"; additionalProperties = $false; required = @($patchApplyRequestProperties.Keys); properties = $patchApplyRequestProperties }
    $patchReplayRequestProperties = [ordered]@{ context = $protocolContext; limits = $protocolLimits; base_source = [ordered]@{ type = "string" }; proposal = $transactionProposalV2; validation = $validationReceiptV2; approval = $approvalGrantV2; application = $applicationReceiptV2 }
    $patchReplayRequest = [ordered]@{ type = "object"; additionalProperties = $false; required = @($patchReplayRequestProperties.Keys); properties = $patchReplayRequestProperties }

    $diagnosticRecord = [ordered]@{
        type = "object"; additionalProperties = $false
        required = @("code", "severity", "phase", "complete")
        properties = [ordered]@{
            code = $nonEmptyString; severity = [ordered]@{ enum = @("error", "warning", "info", "hint") }; phase = $nonEmptyString; complete = [ordered]@{ type = "boolean" }
            byte_start = [ordered]@{ type = "integer"; minimum = 0 }; byte_end = [ordered]@{ type = "integer"; minimum = 0 }; expression = $nonEmptyString
            expected_type_hex = [ordered]@{ type = @("string", "null"); pattern = '^(?:[0-9a-f]{2})*$' }; actual_type_hex = [ordered]@{ type = @("string", "null"); pattern = '^(?:[0-9a-f]{2})*$' }
        }
    }
    $parseElement = [ordered]@{
        type = "object"; additionalProperties = $false
        required = @("kind", "name", "byte_start", "byte_end")
        properties = [ordered]@{ kind = [ordered]@{ enum = @("node", "leaf") }; name = $nonEmptyString; byte_start = [ordered]@{ type = "integer"; minimum = 0 }; byte_end = [ordered]@{ type = "integer"; minimum = 0 }; text = [ordered]@{ type = "string" } }
    }
    $parseResult = [ordered]@{
        type = "object"; additionalProperties = $false; required = @("schema", "build_accepted", "recovered", "elements", "diagnostics")
        properties = [ordered]@{ schema = [ordered]@{ const = "anvl-parse-result/1" }; build_accepted = [ordered]@{ type = "boolean" }; recovered = [ordered]@{ type = "boolean" }; elements = [ordered]@{ type = "array"; items = $parseElement }; diagnostics = [ordered]@{ type = "array"; items = $diagnosticRecord } }
    }
    $semanticFact = [ordered]@{
        type = "object"; additionalProperties = $false; required = @("kind")
        properties = [ordered]@{ kind = [ordered]@{ enum = @("declaration", "expression") }; symbol = $nonEmptyString; id = $nonEmptyString; canonical_type_hex = [ordered]@{ type = @("string", "null"); pattern = '^(?:[0-9a-f]{2})*$' }; effects = [ordered]@{ type = "array"; uniqueItems = $true; items = [ordered]@{ enum = @("io", "alloc", "panic") } } }
    }
    $holeRecord = [ordered]@{
        type = "object"; additionalProperties = $false; required = @("name", "expression", "expected_type_hex", "complete")
        properties = [ordered]@{ name = $nonEmptyString; expression = $nonEmptyString; expected_type_hex = [ordered]@{ type = @("string", "null"); pattern = '^(?:[0-9a-f]{2})*$' }; complete = [ordered]@{ const = $false } }
    }
    $analyzeResult = [ordered]@{
        type = "object"; additionalProperties = $false; required = @("schema", "build_accepted", "semantic_facts", "holes", "diagnostics")
        properties = [ordered]@{ schema = [ordered]@{ const = "anvl-analyze-result/1" }; build_accepted = [ordered]@{ type = "boolean" }; semantic_facts = [ordered]@{ type = "array"; items = $semanticFact }; holes = [ordered]@{ type = "array"; items = $holeRecord }; diagnostics = [ordered]@{ type = "array"; items = $diagnosticRecord } }
    }
    $costWork = [ordered]@{ type = "object"; additionalProperties = $false; required = @("operations", "nodes", "diagnostics", "response_bytes"); properties = $workUsed.properties }
    $costResult = [ordered]@{
        type = "object"; additionalProperties = $false; required = @("schema", "source_bytes", "syntax_elements", "semantic_facts", "diagnostics", "parse_work", "analysis_work")
        properties = [ordered]@{ schema = [ordered]@{ const = "anvl-cost-result/1" }; source_bytes = [ordered]@{ type = "integer"; minimum = 0 }; syntax_elements = [ordered]@{ type = "integer"; minimum = 0 }; semantic_facts = [ordered]@{ type = "integer"; minimum = 0 }; diagnostics = [ordered]@{ type = "integer"; minimum = 0 }; parse_work = $costWork; analysis_work = $costWork }
    }
    $provenanceRecord = [ordered]@{
        type = "object"; additionalProperties = $false; required = @("kind")
        properties = [ordered]@{
            kind = [ordered]@{ enum = @("source", "derived") }
            document = $nonEmptyString; document_version = [ordered]@{ type = "integer"; minimum = 0 }
            byte_start = [ordered]@{ type = "integer"; minimum = 0 }; byte_end = [ordered]@{ type = "integer"; minimum = 0 }
            rule_id = $nonEmptyString; operation = $nonEmptyString
            inputs = [ordered]@{ type = "array"; items = [ordered]@{ type = "integer"; minimum = 0 } }
        }
    }
    $sliceValue = [ordered]@{
        type = "object"; additionalProperties = $false
        required = @("schema", "roots", "symbols", "subjects", "node_hashes", "provenance", "minimality")
        properties = [ordered]@{
            schema = [ordered]@{ const = "anvl-slice-result/1" }
            roots = [ordered]@{ type = "array"; minItems = 1; uniqueItems = $true; items = $nonEmptyString }
            symbols = [ordered]@{ type = "array"; uniqueItems = $true; items = $nonEmptyString }
            subjects = [ordered]@{ type = "array"; uniqueItems = $true; items = $hashString }
            node_hashes = [ordered]@{ type = "array"; uniqueItems = $true; items = $hashString }
            provenance = [ordered]@{ type = "array"; items = $provenanceRecord }
            minimality = [ordered]@{ const = "not_claimed" }
        }
    }
    $nullableRule = [ordered]@{ oneOf = @(
        [ordered]@{ type = "null" },
        [ordered]@{ type = "object"; additionalProperties = $false; required = @("id", "domain", "section"); properties = [ordered]@{ id = $nonEmptyString; domain = $nonEmptyString; section = $nonEmptyString; requirement_markdown = $nonEmptyString; source_path = $nonEmptyString; source_line = [ordered]@{ type = "integer"; minimum = 1 } } }
    ) }
    $obligationExplanation = [ordered]@{ type = "object"; additionalProperties = $false; required = @("id", "rule_id", "kind", "milestone", "expectation"); properties = [ordered]@{ id = $nonEmptyString; rule_id = $nonEmptyString; kind = $nonEmptyString; milestone = $nonEmptyString; expectation = $nonEmptyString } }
    $nullableObligations = [ordered]@{ oneOf = @([ordered]@{ type = "null" }, [ordered]@{ type = "array"; items = $obligationExplanation }) }
    $nullableDiagnostic = [ordered]@{ oneOf = @(
        [ordered]@{ type = "null" },
        [ordered]@{ type = "object"; additionalProperties = $false; required = @("code", "category", "summary", "observed_facts"); properties = [ordered]@{ code = $nonEmptyString; category = $nonEmptyString; summary = $nonEmptyString; observed_facts = [ordered]@{ type = "array"; items = $diagnosticRecord } } }
    ) }
    $nullableSemantic = [ordered]@{ oneOf = @([ordered]@{ type = "null" }, [ordered]@{ type = "object"; additionalProperties = $false; required = @("symbol", "subject"); properties = [ordered]@{ symbol = $nonEmptyString; subject = $hashString } }) }
    $explainValue = [ordered]@{
        type = "object"; additionalProperties = $false
        required = @("schema", "subject", "authority", "rule", "obligations", "diagnostic", "semantic", "invented_causes")
        properties = [ordered]@{
            schema = [ordered]@{ const = "anvl-explain-result/1" }; subject = $nonEmptyString
            authority = [ordered]@{ type = "object"; additionalProperties = $false; required = @("rule_set_hash", "semantic_configuration_hash", "diagnostic_registry_hash"); properties = [ordered]@{ rule_set_hash = $hashString; semantic_configuration_hash = $hashString; diagnostic_registry_hash = $hashString } }
            rule = $nullableRule; obligations = $nullableObligations; diagnostic = $nullableDiagnostic; semantic = $nullableSemantic
            invented_causes = [ordered]@{ const = $false }
        }
    }
    $holeCandidate = [ordered]@{ type = "object"; additionalProperties = $false; required = @("replacement_utf8", "candidate_content_hash", "build_accepted", "authority", "ordering"); properties = [ordered]@{ replacement_utf8 = [ordered]@{ type = "string" }; candidate_content_hash = $hashString; build_accepted = [ordered]@{ const = $true }; authority = [ordered]@{ const = "none" }; ordering = [ordered]@{ const = "canonical_utf8" } } }
    $holeValue = [ordered]@{
        type = "object"; additionalProperties = $false
        required = @("schema", "snapshot", "hole", "ambiguity", "valid_next_syntactic_categories", "candidates", "candidate_limit", "ranking_authority")
        properties = [ordered]@{
            schema = [ordered]@{ const = "anvl-hole-complete-result/2" }; snapshot = $snapshot
            hole = [ordered]@{ type = "object"; additionalProperties = $false; required = @("name", "expression", "expected_type_hex", "anchor"); properties = [ordered]@{ name = $nonEmptyString; expression = $nonEmptyString; expected_type_hex = [ordered]@{ type = @("string", "null"); pattern = '^(?:[0-9a-f]{2})+$' }; anchor = $sourceAnchorV2 } }
            ambiguity = [ordered]@{ const = "explicit_unranked_frontier" }
            valid_next_syntactic_categories = [ordered]@{ type = "array"; minItems = 1; maxItems = 1; uniqueItems = $true; items = [ordered]@{ const = "expression" } }
            candidates = [ordered]@{ type = "array"; items = $holeCandidate }
            candidate_limit = [ordered]@{ type = "integer"; minimum = 1; maximum = 16 }
            ranking_authority = [ordered]@{ const = $false }
        }
    }
    function New-QueryResult([string]$Method, [object]$Result, [string]$MethodVersion = "1") {
        [ordered]@{
            type = "object"; additionalProperties = $false
            required = @("schema", "context", "snapshot", "limits", "work_used", "completeness", "method", "method_version", "result")
            properties = [ordered]@{ schema = [ordered]@{ const = "anvl-protocol-response/1" }; context = $protocolContext; snapshot = $transactionSnapshot; limits = $protocolLimits; work_used = $workUsed; completeness = $protocolCompleteness; method = [ordered]@{ const = $Method }; method_version = [ordered]@{ const = $MethodVersion }; result = $Result }
        }
    }
    $sliceResult = New-QueryResult "anvl/slice" $sliceValue
    $explainResult = New-QueryResult "anvl/explain" $explainValue
    $holeCompleteResult = New-QueryResult "anvl/hole/complete" $holeValue "2"

    $patchProposeResult = [ordered]@{ type = "object"; additionalProperties = $false; required = @("schema", "context", "snapshot", "limits", "work_used", "proposal"); properties = [ordered]@{ schema = [ordered]@{ const = "anvl-patch-propose-result/1" }; context = $protocolContext; snapshot = $transactionSnapshot; limits = $protocolLimits; work_used = $workUsed; proposal = $transactionProposalV2 } }
    $patchValidateResult = [ordered]@{ type = "object"; additionalProperties = $false; required = @("schema", "context", "snapshot", "limits", "work_used", "validation"); properties = [ordered]@{ schema = [ordered]@{ const = "anvl-patch-validate-result/1" }; context = $protocolContext; snapshot = $transactionSnapshot; limits = $protocolLimits; work_used = $workUsed; validation = $validationReceiptV2 } }
    $patchApprovalCheckResult = [ordered]@{ type = "object"; additionalProperties = $false; required = @("schema", "context", "snapshot", "limits", "applicable", "proposal", "validation", "approval", "authenticated_by", "authority_minted_by_service"); properties = [ordered]@{ schema = [ordered]@{ const = "anvl-patch-approval-check-result/1" }; context = $protocolContext; snapshot = $transactionSnapshot; limits = $protocolLimits; applicable = [ordered]@{ const = $true }; proposal = $hashString; validation = $hashString; approval = $hashString; authenticated_by = [ordered]@{ const = "external_trusted_host" }; authority_minted_by_service = [ordered]@{ const = $false } } }
    $patchApplyResult = [ordered]@{ type = "object"; additionalProperties = $false; required = @("schema", "context", "snapshot", "limits", "application"); properties = [ordered]@{ schema = [ordered]@{ const = "anvl-patch-apply-result/1" }; context = $protocolContext; snapshot = $transactionSnapshot; limits = $protocolLimits; application = $applicationReceiptV2 } }
    $patchReplayResult = [ordered]@{ type = "object"; additionalProperties = $false; required = @("schema", "context", "limits", "verified", "mutation_performed", "proposal", "validation", "approval", "application", "replay_evidence", "host_authentication"); properties = [ordered]@{ schema = [ordered]@{ const = "anvl-patch-replay-result/1" }; context = $protocolContext; limits = $protocolLimits; verified = [ordered]@{ const = $true }; mutation_performed = [ordered]@{ const = $false }; proposal = $hashString; validation = $hashString; approval = $hashString; application = $hashString; replay_evidence = $hashString; host_authentication = [ordered]@{ const = "historical_external_record_not_reauthenticated" } } }
    $unavailableResult = [ordered]@{
        type = "object"; additionalProperties = $false; required = @("schema", "context", "snapshot", "limits", "work_used", "completeness", "method", "method_version", "failure")
        properties = [ordered]@{ schema = [ordered]@{ const = "anvl-protocol-response/1" }; context = $protocolContext; snapshot = $snapshot; limits = $protocolLimits; work_used = $workUsed; completeness = $protocolCompleteness; method = $nonEmptyString; method_version = [ordered]@{ const = "1" }; failure = [ordered]@{ type = "object"; additionalProperties = $false; required = @("schema", "code", "reason", "retryable"); properties = $errorProperties } }
    }
    $initializeRequestProperties = [ordered]@{ context = $protocolContext; required_schemas = [ordered]@{ type = "array"; minItems = 1; uniqueItems = $true; items = $nonEmptyString }; requested_limits = $protocolLimits }
    $initializeRequest = [ordered]@{ type = "object"; additionalProperties = $false; required = @($initializeRequestProperties.Keys); properties = $initializeRequestProperties }
    $initializeResultProperties = [ordered]@{ schema = [ordered]@{ const = "anvl-initialize-result/1" }; context = $protocolContext; lsp_version = [ordered]@{ const = "3.18" }; core_source_semantics = [ordered]@{ const = $coreVersion }; limits = $protocolLimits; schemas = [ordered]@{ type = "array"; minItems = 1; uniqueItems = $true; items = $nonEmptyString }; methods = [ordered]@{ type = "array"; minItems = 14; maxItems = 14; items = $methodAvailability } }
    $initializeResult = [ordered]@{ type = "object"; additionalProperties = $false; required = @($initializeResultProperties.Keys); properties = $initializeResultProperties }
    $documentOpenRequestProperties = [ordered]@{ document = $nonEmptyString; language = [ordered]@{ const = "anvl" }; version = [ordered]@{ type = "integer"; minimum = 0 }; text = [ordered]@{ type = "string" }; content_hash = $hashString }
    $documentOpenRequest = [ordered]@{ type = "object"; additionalProperties = $false; required = @($documentOpenRequestProperties.Keys); properties = $documentOpenRequestProperties }
    $documentOpenResult = [ordered]@{ type = "object"; additionalProperties = $false; required = @("snapshot"); properties = [ordered]@{ snapshot = $snapshot } }
    $documentChangeRequestProperties = [ordered]@{ base = $snapshot; version = [ordered]@{ type = "integer"; minimum = 1 }; result_content_hash = $hashString; edits = [ordered]@{ type = "array"; minItems = 1; items = $sourceEdit } }
    $documentChangeRequest = [ordered]@{ type = "object"; additionalProperties = $false; required = @($documentChangeRequestProperties.Keys); properties = $documentChangeRequestProperties }
    $documentChangeResult = [ordered]@{ type = "object"; additionalProperties = $false; required = @("snapshot", "reused_nodes", "reused_bytes"); properties = [ordered]@{ snapshot = $snapshot; reused_nodes = [ordered]@{ type = "integer"; minimum = 0 }; reused_bytes = [ordered]@{ type = "integer"; minimum = 0 } } }

    $payloadDefinitions = [ordered]@{
        initialize_request = $initializeRequest; initialize_result = $initializeResult
        document_open_request = $documentOpenRequest; document_open_result = $documentOpenResult
        document_change_request = $documentChangeRequest; document_change_result = $documentChangeResult
        parse_request = $parseRequest; parse_result = $parseResult
        analyze_request = $analyzeRequest; analyze_result = $analyzeResult
        slice_request = $sliceRequest; slice_result = $sliceResult
        explain_request = $explainRequest; explain_result = $explainResult
        hole_complete_request = $holeCompleteRequest; hole_complete_result = $holeCompleteResult
        patch_propose_request = $patchProposeRequest; patch_propose_result = $patchProposeResult
        patch_validate_request = $patchValidateRequest; patch_validate_result = $patchValidateResult
        patch_approval_check_request = $patchApplyRequest; patch_approval_check_result = $patchApprovalCheckResult
        patch_apply_request = $patchApplyRequest; patch_apply_result = $patchApplyResult
        patch_replay_request = $patchReplayRequest; patch_replay_result = $patchReplayResult
        cost_request = $costRequest; cost_result = $costResult
        unavailable_result = $unavailableResult
    }
    $schemas["protocol-payloads.schema.json"] = [ordered]@{
        '$schema' = "https://json-schema.org/draft/2020-12/schema"
        '$id' = "https://anvl.dev/schemas/anvl-protocol-payloads/1"
        title = "anvl-protocol-payloads"
        type = "object"
        additionalProperties = $false
        required = @("schema")
        properties = [ordered]@{ schema = [ordered]@{ const = "anvl-protocol-payloads/1" } }
        '$defs' = $payloadDefinitions
    }

    $schemas["spec-graph.schema.json"] = New-StrictSchema "anvl-spec-graph" @("schema", "specification_version", "core_source_semantics", "edition", "release_date", "status", "migration", "generation", "rule_set_hash", "semantic_configuration_hash", "rule_count", "obligation_count", "diagnostic_count", "schema_ids", "normative_assets", "known_limits") ([ordered]@{
        schema = [ordered]@{ const = "anvl-spec-graph/$releaseVersion" }; specification_version = [ordered]@{ const = $releaseVersion }; core_source_semantics = [ordered]@{ const = $coreVersion }; edition = [ordered]@{ const = $edition }; release_date = [ordered]@{ type = "string"; format = "date" }; status = $string
        migration = [ordered]@{ type = "object"; additionalProperties = $false; required = @("source_guide_version", "unavailable_declared_graph_hash", "decision", "semantics_changed"); properties = [ordered]@{ source_guide_version = $string; unavailable_declared_graph_hash = $hashString; decision = $string; semantics_changed = [ordered]@{ type = "boolean" } } }
        generation = [ordered]@{ type = "object"; additionalProperties = $false; required = @("tool", "tool_hash", "serializer", "source_rendering", "source_rendering_hash", "decision_hash"); properties = [ordered]@{ tool = $string; tool_hash = $hashString; serializer = [ordered]@{ const = "anvl-canonical-json/1" }; source_rendering = $string; source_rendering_hash = $hashString; decision_hash = $hashString } }
        rule_set_hash = $hashString; semantic_configuration_hash = $hashString; rule_count = [ordered]@{ type = "integer"; minimum = 1 }; obligation_count = [ordered]@{ type = "integer"; minimum = 1 }; diagnostic_count = [ordered]@{ type = "integer"; minimum = 1 }; schema_ids = $stringArray
        normative_assets = [ordered]@{ type = "array"; minItems = 1; items = [ordered]@{ type = "object"; additionalProperties = $false; required = @("path", "sha256", "kind"); properties = [ordered]@{ path = $string; sha256 = $hashString; kind = [ordered]@{ enum = @("data", "decision", "grammar", "registry", "schema") } } } }
        known_limits = $stringArray
    })
    $schemas["rule-registry.schema.json"] = New-StrictSchema "anvl-rules" @("schema", "core_source_semantics", "source_rendering", "rules") ([ordered]@{
        schema = [ordered]@{ const = "anvl-rules/$releaseVersion" }; core_source_semantics = [ordered]@{ const = $coreVersion }; source_rendering = $string
        rules = [ordered]@{ type = "array"; minItems = 1; items = [ordered]@{ type = "object"; additionalProperties = $false; required = @("id", "domain", "section", "requirement_markdown", "source"); properties = [ordered]@{ id = [ordered]@{ type = "string"; pattern = '^[A-Z]+(?:-[A-Z]+)*-[0-9]{3}$' }; domain = $string; section = $string; requirement_markdown = $string; source = [ordered]@{ type = "object"; additionalProperties = $false; required = @("path", "line"); properties = [ordered]@{ path = $string; line = [ordered]@{ type = "integer"; minimum = 1 } } } } } }
    })
    $schemas["obligation-registry.schema.json"] = New-StrictSchema "anvl-rule-obligations" @("schema", "policy", "obligations") ([ordered]@{
        schema = [ordered]@{ const = "anvl-rule-obligations/$releaseVersion" }; policy = $string
        obligations = [ordered]@{ type = "array"; minItems = 1; items = [ordered]@{ type = "object"; additionalProperties = $false; required = @("id", "rule_id", "kind", "milestone", "expectation"); properties = [ordered]@{ id = $string; rule_id = $string; kind = [ordered]@{ enum = @("acceptance_rejection", "execution", "schema", "protocol", "property", "policy", "review") }; milestone = $string; expectation = $string } } }
    })
    $schemas["rule-coverage.schema.json"] = New-StrictSchema "anvl-rule-coverage" @("schema", "rule_set_hash", "obligation_set_hash", "rule_count", "obligation_count", "covered_rule_count", "registration_complete", "uncovered_rule_ids", "orphan_obligation_ids", "duplicate_obligation_ids", "stale_obligation_ids", "by_domain") ([ordered]@{
        schema = [ordered]@{ const = "anvl-rule-coverage/$releaseVersion" }
        rule_set_hash = $hashString
        obligation_set_hash = $hashString
        rule_count = [ordered]@{ type = "integer"; minimum = 1 }
        obligation_count = [ordered]@{ type = "integer"; minimum = 1 }
        covered_rule_count = [ordered]@{ type = "integer"; minimum = 0 }
        registration_complete = [ordered]@{ const = $true }
        uncovered_rule_ids = [ordered]@{ type = "array"; uniqueItems = $true; items = $string }
        orphan_obligation_ids = [ordered]@{ type = "array"; uniqueItems = $true; items = $string }
        duplicate_obligation_ids = [ordered]@{ type = "array"; uniqueItems = $true; items = $string }
        stale_obligation_ids = [ordered]@{ type = "array"; uniqueItems = $true; items = $string }
        by_domain = [ordered]@{ type = "array"; minItems = 1; items = [ordered]@{ type = "object"; additionalProperties = $false; required = @("domain", "rule_count", "covered_rule_count"); properties = [ordered]@{ domain = $string; rule_count = [ordered]@{ type = "integer"; minimum = 1 }; covered_rule_count = [ordered]@{ type = "integer"; minimum = 0 } } } }
    })
    $schemas["authority-context.schema.json"] = New-StrictSchema "anvl-authority-context" @("schema", "specification_graph_hash", "rule_set_hash", "semantic_configuration_hash", "edition", "schema_versions") ([ordered]@{
        schema = [ordered]@{ const = "anvl-authority-context/$releaseVersion" }
        specification_graph_hash = $hashString
        rule_set_hash = $hashString
        semantic_configuration_hash = $hashString
        edition = $string
        schema_versions = [ordered]@{ type = "array"; items = $string; uniqueItems = $true }
    })
    $externalDependencyClasses = @("owner_decision", "independent_review", "real_user_evidence", "physical_hardware", "legal_or_certification", "external_account_or_credential")
    $externalAttestorKinds = @("repository_owner", "independent_person_or_organization", "real_user_or_design_partner", "physical_hardware_operator", "qualified_legal_or_certification_authority", "external_account_or_credential_owner")
    $schemas["task.schema.json"] = New-StrictSchema "anvl-task" @("schema", "id", "status", "objective", "non_goals", "rules", "depends_on", "allowed_paths", "acceptance", "required_outputs", "constraints") ([ordered]@{
        schema = [ordered]@{ const = "anvl-task/$releaseVersion" }
        id = $string; status = $string; objective = $string
        non_goals = $stringArray; rules = $stringArray; depends_on = $stringArray; allowed_paths = $stringArray; acceptance = $stringArray; required_outputs = $stringArray
        development = [ordered]@{ type = "object"; additionalProperties = $false; required = @("behavior_change", "strategy", "rationale"); properties = [ordered]@{ behavior_change = [ordered]@{ type = "boolean" }; strategy = [ordered]@{ enum = @("tdd", "validation_first") }; rationale = [ordered]@{ type = "string"; minLength = 1 } } }
        completion_dependencies = [ordered]@{ type = "object"; additionalProperties = $false; required = @("agent_executable", "external"); properties = [ordered]@{ agent_executable = [ordered]@{ type = "boolean" }; external = [ordered]@{ type = "array"; uniqueItems = $true; items = [ordered]@{ enum = $externalDependencyClasses } } } }
        constraints = [ordered]@{ type = "object"; additionalProperties = $false; required = @("semantic_change", "public_schema_change", "network"); properties = [ordered]@{ semantic_change = [ordered]@{ type = "boolean" }; public_schema_change = [ordered]@{ type = "boolean" }; network = [ordered]@{ enum = @("denied", "allowed") } } }
    })
    $commandCapture = [ordered]@{
        type = "object"
        additionalProperties = $false
        required = @("encoding", "data", "captured_byte_count", "truncated")
        properties = [ordered]@{
            encoding = [ordered]@{ const = "base64" }
            data = [ordered]@{ type = "string"; pattern = '^[A-Za-z0-9+/]*={0,2}$' }
            captured_byte_count = [ordered]@{ type = "integer"; minimum = 0 }
            truncated = [ordered]@{ type = "boolean" }
        }
    }
    $schemas["command-result.schema.json"] = New-StrictSchema "anvl-command-result" @("schema", "runner_version", "argv", "cwd", "environment", "timeout_ms", "max_output_bytes", "status", "exit_code", "error", "stdout", "stderr") ([ordered]@{
        schema = [ordered]@{ const = "anvl-command-result/$releaseVersion" }
        runner_version = $string
        argv = [ordered]@{ type = "array"; minItems = 1; items = $string }
        cwd = $string
        environment = [ordered]@{ type = "object"; additionalProperties = $string }
        timeout_ms = [ordered]@{ type = "integer"; minimum = 1 }
        max_output_bytes = [ordered]@{ type = "integer"; minimum = 1 }
        status = [ordered]@{ enum = @("exited", "timed_out", "output_limit_exceeded", "spawn_failed", "runner_error") }
        exit_code = [ordered]@{ type = @("integer", "null") }
        error = [ordered]@{ type = @("string", "null") }
        stdout = $commandCapture
        stderr = $commandCapture
    })
    $oracleAuthority = [ordered]@{
        type = "object"
        additionalProperties = $false
        required = @("specification_graph_hash", "rule_set_hash", "semantic_configuration_hash")
        properties = [ordered]@{
            specification_graph_hash = $hashString
            rule_set_hash = $hashString
            semantic_configuration_hash = $hashString
        }
    }
    $schemas["oracle-corpus.schema.json"] = New-StrictSchema "anvl-oracle-corpus" @("schema", "model", "authority", "cases") ([ordered]@{
        schema = [ordered]@{ const = "anvl-oracle-corpus/$releaseVersion" }
        model = [ordered]@{ const = "checked-i8-add/1" }
        authority = $oracleAuthority
        cases = [ordered]@{ type = "array"; minItems = 1; items = [ordered]@{ type = "object"; additionalProperties = $false; required = @("id", "operation", "lhs", "rhs"); properties = [ordered]@{ id = $string; operation = [ordered]@{ const = "i8_add" }; lhs = [ordered]@{ type = "integer"; minimum = -128; maximum = 127 }; rhs = [ordered]@{ type = "integer"; minimum = -128; maximum = 127 } } } }
    })
    $schemas["oracle-result.schema.json"] = New-StrictSchema "anvl-oracle-result" @("schema", "model", "authority", "results") ([ordered]@{
        schema = [ordered]@{ const = "anvl-oracle-result/$releaseVersion" }
        model = [ordered]@{ const = "checked-i8-add/1" }
        authority = $oracleAuthority
        results = [ordered]@{ type = "array"; minItems = 1; items = [ordered]@{ type = "object"; additionalProperties = $false; required = @("id", "outcome", "value", "panic_code"); properties = [ordered]@{ id = $string; outcome = [ordered]@{ enum = @("value", "panic") }; value = [ordered]@{ type = @("integer", "null"); minimum = -128; maximum = 127 }; panic_code = [ordered]@{ type = @("string", "null") } } } }
    })
    $schemas["oracle-dossier.schema.json"] = New-StrictSchema "anvl-oracle-dossier" @("schema", "status", "provenance", "claimed_subset", "overlap", "assumptions", "promotion_gates") ([ordered]@{
        schema = [ordered]@{ const = "anvl-oracle-dossier/$releaseVersion" }
        status = [ordered]@{ const = "skeleton" }
        provenance = [ordered]@{ type = "object"; additionalProperties = $false; required = @("track", "implementation", "language", "runtime", "primary_language", "authorship"); properties = [ordered]@{ track = [ordered]@{ const = "independent-semantics" }; implementation = $string; language = $string; runtime = $string; primary_language = $string; authorship = $string } }
        claimed_subset = [ordered]@{ type = "object"; additionalProperties = $false; required = @("model", "rules", "operations", "core0_conformance"); properties = [ordered]@{ model = [ordered]@{ const = "checked-i8-add/1" }; rules = $stringArray; operations = [ordered]@{ type = "array"; items = [ordered]@{ const = "i8_add" }; minItems = 1; maxItems = 1 }; core0_conformance = [ordered]@{ const = $false } } }
        overlap = [ordered]@{ type = "object"; additionalProperties = $false; required = @("shared", "excluded"); properties = [ordered]@{ shared = $stringArray; excluded = $stringArray } }
        assumptions = $stringArray
        promotion_gates = $stringArray
    })
    $conformanceAuthority = [ordered]@{
        type = "object"
        additionalProperties = $false
        required = @("specification_graph_hash", "rule_set_hash", "semantic_configuration_hash")
        properties = [ordered]@{
            specification_graph_hash = $hashString
            rule_set_hash = $hashString
            semantic_configuration_hash = $hashString
        }
    }
    $schemas["conformance-case-index.schema.json"] = New-StrictSchema "anvl-conformance-case-index" @("schema", "authority", "cases") ([ordered]@{
        schema = [ordered]@{ const = "anvl-conformance-case-index/$releaseVersion" }
        authority = $conformanceAuthority
        cases = [ordered]@{ type = "array"; uniqueItems = $true; items = [ordered]@{ type = "object"; additionalProperties = $false; required = @("id", "path", "rules"); properties = [ordered]@{ id = [ordered]@{ type = "string"; pattern = '^[a-z0-9][a-z0-9._-]*$' }; path = [ordered]@{ type = "string"; pattern = '^conformance/cases/[A-Za-z0-9._/-]+\.json$' }; rules = [ordered]@{ type = "array"; minItems = 1; uniqueItems = $true; items = $string } } } }
    })
    $schemas["conformance-implementation.schema.json"] = New-StrictSchema "anvl-conformance-implementation" @("schema", "implementation", "authority", "claims") ([ordered]@{
        schema = [ordered]@{ const = "anvl-conformance-implementation/$releaseVersion" }
        implementation = [ordered]@{ type = "string"; pattern = '^[a-z0-9][a-z0-9._-]*$' }
        authority = $conformanceAuthority
        claims = [ordered]@{ type = "array"; uniqueItems = $true; items = [ordered]@{ type = "object"; additionalProperties = $false; required = @("obligation_id", "case_ids"); properties = [ordered]@{ obligation_id = [ordered]@{ type = "string"; pattern = '^OBL-[A-Z]+(?:-[A-Z]+)*-[0-9]{3}$' }; case_ids = [ordered]@{ type = "array"; minItems = 1; uniqueItems = $true; items = [ordered]@{ type = "string" } } } } }
    })
    $sourcePosition = [ordered]@{ oneOf = @(
        [ordered]@{ type = "object"; additionalProperties = $false; required = @("offset", "line", "column", "human_line", "human_column"); properties = [ordered]@{ offset = [ordered]@{ type = "integer"; minimum = 0 }; line = [ordered]@{ type = "integer"; minimum = 0 }; column = [ordered]@{ type = "integer"; minimum = 0 }; human_line = [ordered]@{ type = "integer"; minimum = 1 }; human_column = [ordered]@{ type = "integer"; minimum = 1 } } },
        [ordered]@{ type = "object"; additionalProperties = $false; required = @("offset", "error"); properties = [ordered]@{ offset = [ordered]@{ type = "integer"; minimum = 0 }; error = [ordered]@{ enum = @("invalid_utf8", "out_of_bounds", "not_scalar_boundary") } } }
    ) }
    $schemas["source-conformance-case.schema.json"] = New-StrictSchema "anvl-source-conformance-case" @("schema", "id", "input_hex", "expected") ([ordered]@{
        schema = [ordered]@{ const = "anvl-source-conformance-case/$releaseVersion" }
        id = [ordered]@{ type = "string"; pattern = '^source\.[a-z0-9][a-z0-9._-]*$' }
        input_hex = [ordered]@{ type = "string"; pattern = '^(?:[0-9a-f]{2})*$' }
        expected = [ordered]@{ type = "object"; additionalProperties = $false; required = @("accepted", "diagnostics", "positions"); properties = [ordered]@{
            accepted = [ordered]@{ type = "boolean" }
            diagnostics = [ordered]@{ type = "array"; uniqueItems = $true; items = [ordered]@{ type = "object"; additionalProperties = $false; required = @("code", "severity", "start", "end"); properties = [ordered]@{ code = [ordered]@{ enum = @("L1001", "L1003", "L1004") }; severity = [ordered]@{ enum = @("error", "warning") }; start = [ordered]@{ type = "integer"; minimum = 0 }; end = [ordered]@{ type = "integer"; minimum = 0 } } } }
            positions = [ordered]@{ type = "array"; uniqueItems = $true; items = $sourcePosition }
        } }
    })
    $schemas["lexer-conformance-case.schema.json"] = New-StrictSchema "anvl-lexer-conformance-case" @("schema", "id", "input_hex", "max_source_bytes", "expected") ([ordered]@{
        schema = [ordered]@{ const = "anvl-lexer-conformance-case/$releaseVersion" }
        id = [ordered]@{ type = "string"; pattern = '^lexer\.[a-z0-9][a-z0-9._-]*$' }
        input_hex = [ordered]@{ type = "string"; pattern = '^(?:[0-9a-f]{2})*$' }
        max_source_bytes = [ordered]@{ type = "integer"; minimum = 0 }
        expected = [ordered]@{ type = "object"; additionalProperties = $false; required = @("complete", "diagnostics", "items"); properties = [ordered]@{
            complete = [ordered]@{ type = "boolean" }
            diagnostics = [ordered]@{ type = "array"; items = [ordered]@{ type = "object"; additionalProperties = $false; required = @("code", "severity", "start", "end"); properties = [ordered]@{ code = [ordered]@{ enum = @("L1002", "L1004", "L1005", "L1006", "L1007", "L1008", "L1009", "L1010", "L1011", "L1012", "L1013") }; severity = [ordered]@{ enum = @("error", "warning") }; start = [ordered]@{ type = "integer"; minimum = 0 }; end = [ordered]@{ type = "integer"; minimum = 0 } } } }
            items = [ordered]@{ type = "array"; minItems = 1; items = [ordered]@{ type = "object"; additionalProperties = $false; required = @("kind", "name", "start", "end", "normalized"); properties = [ordered]@{ kind = [ordered]@{ enum = @("token", "trivia") }; name = [ordered]@{ enum = @($tokenDefinitions.kind) + @($triviaDefinitions.kind) }; start = [ordered]@{ type = "integer"; minimum = 0 }; end = [ordered]@{ type = "integer"; minimum = 0 }; normalized = [ordered]@{ type = @("string", "null") } } } }
        } }
    })
    $parserLimits = [ordered]@{ type = "object"; additionalProperties = $false; required = @("max_source_bytes", "max_operations", "max_nodes", "max_depth", "max_tree_elements", "max_tree_depth"); properties = [ordered]@{
        max_source_bytes = [ordered]@{ type = "integer"; minimum = 0 }
        max_operations = [ordered]@{ type = "integer"; minimum = 0 }
        max_nodes = [ordered]@{ type = "integer"; minimum = 0 }
        max_depth = [ordered]@{ type = "integer"; minimum = 0 }
        max_tree_elements = [ordered]@{ type = "integer"; minimum = 0 }
        max_tree_depth = [ordered]@{ type = "integer"; minimum = 0 }
    } }
    $parserDiagnostic = [ordered]@{ type = "object"; additionalProperties = $false; required = @("code", "start", "end", "expected", "found"); properties = [ordered]@{
        code = [ordered]@{ enum = @("P1101", "P1102", "P1103") }
        start = [ordered]@{ type = "integer"; minimum = 0 }
        end = [ordered]@{ type = "integer"; minimum = 0 }
        expected = [ordered]@{ type = @("string", "null") }
        found = [ordered]@{ type = @("string", "null") }
    } }
    $parserLeaf = [ordered]@{ type = "object"; additionalProperties = $false; required = @("kind", "name", "text_hex", "count"); properties = [ordered]@{
        kind = [ordered]@{ enum = @("token", "trivia", "missing", "skipped") }
        name = [ordered]@{ enum = @($tokenDefinitions.kind) + @($triviaDefinitions.kind) }
        text_hex = [ordered]@{ type = "string"; pattern = '^(?:[0-9a-f]{2})*$' }
        count = [ordered]@{ type = "integer"; minimum = 1 }
    } }
    $parserOperator = [ordered]@{ type = "object"; additionalProperties = $false; required = @("name", "parent"); properties = [ordered]@{
        name = [ordered]@{ enum = @("logical_or", "logical_and", "equal_equal", "bang_equal", "less", "less_equal", "greater", "greater_equal", "pipe", "caret", "ampersand", "shift_left", "shift_right", "plus", "minus", "star", "slash", "percent", "bang", "tilde", "kw_take") }
        parent = [ordered]@{ enum = $syntaxKinds }
    } }
    $schemas["parser-conformance-case.schema.json"] = New-StrictSchema "anvl-parser-conformance-case" @("schema", "id", "input_hex", "limits", "expected") ([ordered]@{
        schema = [ordered]@{ const = "anvl-parser-conformance-case/$releaseVersion" }
        id = [ordered]@{ type = "string"; pattern = '^parser\.[a-z0-9][a-z0-9._-]*$' }
        input_hex = [ordered]@{ type = "string"; pattern = '^(?:[0-9a-f]{2})*$' }
        limits = $parserLimits
        expected = [ordered]@{ type = "object"; additionalProperties = $false; required = @("complete", "recovered", "build_accepted", "diagnostics", "required_nodes", "forbidden_nodes", "required_leaves", "operators"); properties = [ordered]@{
            complete = [ordered]@{ type = "boolean" }
            recovered = [ordered]@{ type = "boolean" }
            build_accepted = [ordered]@{ type = "boolean" }
            diagnostics = [ordered]@{ type = "array"; items = $parserDiagnostic }
            required_nodes = [ordered]@{ type = "array"; uniqueItems = $true; items = [ordered]@{ enum = @($syntaxKinds) + @("error") } }
            forbidden_nodes = [ordered]@{ type = "array"; uniqueItems = $true; items = [ordered]@{ enum = @($syntaxKinds) + @("error") } }
            required_leaves = [ordered]@{ type = "array"; uniqueItems = $true; items = $parserLeaf }
            operators = [ordered]@{ type = "array"; items = $parserOperator }
        } }
    })
    $resolverLimits = [ordered]@{ type = "object"; additionalProperties = $false; required = @("max_modules", "max_declarations", "max_imports", "max_operations", "max_diagnostics", "max_input_bytes"); properties = [ordered]@{
        max_modules = [ordered]@{ type = "integer"; minimum = 0 }
        max_declarations = [ordered]@{ type = "integer"; minimum = 0 }
        max_imports = [ordered]@{ type = "integer"; minimum = 0 }
        max_operations = [ordered]@{ type = "integer"; minimum = 0 }
        max_diagnostics = [ordered]@{ type = "integer"; minimum = 0 }
        max_input_bytes = [ordered]@{ type = "integer"; minimum = 0 }
    } }
    $resolverInput = [ordered]@{ type = "object"; additionalProperties = $false; required = @("package_id_hex", "module_path", "source_hex"); properties = [ordered]@{
        package_id_hex = [ordered]@{ type = "string"; pattern = '^(?:[0-9a-f]{2})*$' }
        module_path = [ordered]@{ type = "string" }
        source_hex = [ordered]@{ type = "string"; pattern = '^(?:[0-9a-f]{2})*$' }
    } }
    $resolverBinding = [ordered]@{ type = "object"; additionalProperties = $false; required = @("name", "normalized_name", "target_id", "public"); properties = [ordered]@{
        name = $string; normalized_name = $string; target_id = [ordered]@{ type = "string"; pattern = '^s:sha256:[0-9a-f]{64}$' }; public = [ordered]@{ type = "boolean" }
    } }
    $resolverSymbol = [ordered]@{ type = "object"; additionalProperties = $false; required = @("name", "normalized_name", "kind", "generic_arity", "public", "id"); properties = [ordered]@{
        name = $string; normalized_name = $string; kind = [ordered]@{ enum = @("struct", "enum", "type", "const", "fn") }; generic_arity = [ordered]@{ type = "integer"; minimum = 0 }; public = [ordered]@{ type = "boolean" }; id = [ordered]@{ type = "string"; pattern = '^s:sha256:[0-9a-f]{64}$' }
    } }
    $resolverModule = [ordered]@{ type = "object"; additionalProperties = $false; required = @("package_id", "module_path", "symbols", "bindings", "exports"); properties = [ordered]@{
        package_id = $string; module_path = $string
        symbols = [ordered]@{ type = "array"; items = $resolverSymbol }
        bindings = [ordered]@{ type = "array"; items = $resolverBinding }
        exports = [ordered]@{ type = "array"; items = $resolverBinding }
    } }
    $resolverDiagnostic = [ordered]@{ type = "object"; additionalProperties = $false; required = @("module_path", "code", "severity", "start", "end"); properties = [ordered]@{
        module_path = $string; code = [ordered]@{ enum = @("N2001", "N2002", "N2003", "N2004", "N2005", "N2006") }; severity = [ordered]@{ enum = @("error", "warning") }; start = [ordered]@{ type = "integer"; minimum = 0 }; end = [ordered]@{ type = "integer"; minimum = 0 }
    } }
    $schemas["resolver-conformance-case.schema.json"] = New-StrictSchema "anvl-resolver-conformance-case" @("schema", "id", "modules", "limits", "expected") ([ordered]@{
        schema = [ordered]@{ const = "anvl-resolver-conformance-case/$releaseVersion" }
        id = [ordered]@{ type = "string"; pattern = '^resolver\.[a-z0-9][a-z0-9._-]*$' }
        modules = [ordered]@{ type = "array"; items = $resolverInput }
        limits = $resolverLimits
        expected = [ordered]@{ type = "object"; additionalProperties = $false; required = @("outcome", "build_accepted", "modules", "diagnostics"); properties = [ordered]@{
            outcome = [ordered]@{ type = "string" }
            build_accepted = [ordered]@{ type = @("boolean", "null") }
            modules = [ordered]@{ type = @("array", "null"); items = $resolverModule }
            diagnostics = [ordered]@{ type = @("array", "null"); items = $resolverDiagnostic }
        } }
    })
    $patternTypeLimits = [ordered]@{ type = "object"; additionalProperties = $false; required = @("max_pattern_depth", "max_specialization_steps", "max_live_matrix_cells", "max_witness_nodes", "max_witnesses_per_match"); properties = [ordered]@{
        max_pattern_depth = [ordered]@{ type = "integer"; minimum = 1 }
        max_specialization_steps = [ordered]@{ type = "integer"; minimum = 1 }
        max_live_matrix_cells = [ordered]@{ type = "integer"; minimum = 1 }
        max_witness_nodes = [ordered]@{ type = "integer"; minimum = 1 }
        max_witnesses_per_match = [ordered]@{ const = 1 }
    } }
    $typeLimits = [ordered]@{ type = "object"; additionalProperties = $false; required = @("max_type_depth", "max_operations", "max_inference_variables", "max_evidence", "max_diagnostics", "max_explanation_operations", "max_response_bytes"); properties = [ordered]@{
        max_type_depth = [ordered]@{ type = "integer"; minimum = 1 }
        max_operations = [ordered]@{ type = "integer"; minimum = 1 }
        max_inference_variables = [ordered]@{ type = "integer"; minimum = 1 }
        max_evidence = [ordered]@{ type = "integer"; minimum = 1 }
        max_diagnostics = [ordered]@{ type = "integer"; minimum = 1 }
        max_explanation_operations = [ordered]@{ type = "integer"; minimum = 1 }
        max_response_bytes = [ordered]@{ type = "integer"; minimum = 1 }
        pattern_limits = $patternTypeLimits
    } }
    $typeDeclaration = [ordered]@{ type = "object"; additionalProperties = $false; required = @("symbol", "type"); properties = [ordered]@{
        symbol = [ordered]@{ type = "string"; pattern = '^s:sha256:[0-9a-f]{64}$' }
        type = [ordered]@{ type = @("array", "null") }
    } }
    $typeDiagnosticCodes = @($diagnostics | Where-Object { $_.code -match '^(?:A|C|E|K|N|O|T)' } | ForEach-Object { $_.code })
    $patternLimitFact = [ordered]@{ type = "object"; additionalProperties = $false; required = @("resource", "limit", "attempted"); properties = [ordered]@{
        resource = [ordered]@{ enum = @("pattern_depth", "specialization_steps", "live_matrix_cells", "witness_nodes") }
        limit = [ordered]@{ type = "integer"; minimum = 1 }
        attempted = [ordered]@{ type = "integer"; minimum = 1 }
    } }
    $accessConflictFact = [ordered]@{ type = "object"; additionalProperties = $false; required = @("prior_mode", "prior_expression", "prior_place", "later_mode", "later_place"); properties = [ordered]@{
        prior_mode = [ordered]@{ enum = @("read", "inout") }
        prior_expression = $string
        prior_place = $string
        later_mode = [ordered]@{ enum = @("read", "inout") }
        later_place = $string
    } }
    $typeDiagnostic = [ordered]@{ type = "object"; additionalProperties = $false; required = @("code", "complete", "expression"); properties = [ordered]@{
        code = [ordered]@{ enum = $typeDiagnosticCodes }
        complete = [ordered]@{ type = "boolean" }
        expression = $string
        suggested_name = $string
        declaration = [ordered]@{ type = "string"; pattern = '^s:sha256:[0-9a-f]{64}$' }
        reason = $string
        effect_excess = [ordered]@{ type = "array"; items = [ordered]@{ enum = @("alloc", "io", "panic") } }
        effect_causal_path = [ordered]@{ type = "array"; items = $string }
        pattern_witness = $string
        pattern_arm = $string
        pattern_limit = $patternLimitFact
        access_conflict = $accessConflictFact
    } }
    $typeHole = [ordered]@{ type = "object"; additionalProperties = $false; required = @("name", "expected"); properties = [ordered]@{
        name = $string
        expected = [ordered]@{ type = @("array", "null") }
    } }
    $typeConstant = [ordered]@{ type = "object"; additionalProperties = $false; required = @("symbol", "type", "kind", "value"); properties = [ordered]@{
        symbol = [ordered]@{ type = "string"; pattern = '^s:sha256:[0-9a-f]{64}$' }
        type = [ordered]@{ type = "array" }
        kind = [ordered]@{ enum = @("unit", "bool", "signed", "unsigned", "f32", "f64", "char", "tuple", "array", "record", "variant") }
        value = [ordered]@{ type = @("string", "null") }
    } }
    $schemas["type-conformance-case.schema.json"] = New-StrictSchema "anvl-type-conformance-case" @("schema", "id", "package_id_hex", "module_path", "source_hex", "target_pointer_width", "mode", "limits", "expected") ([ordered]@{
        schema = [ordered]@{ const = "anvl-type-conformance-case/$releaseVersion" }
        id = [ordered]@{ type = "string"; pattern = '^type\.[a-z0-9][a-z0-9._-]*$' }
        package_id_hex = [ordered]@{ type = "string"; pattern = '^(?:[0-9a-f]{2})+$' }
        module_path = [ordered]@{ type = "string"; minLength = 1 }
        source_hex = [ordered]@{ type = "string"; pattern = '^(?:[0-9a-f]{2})+$' }
        target_pointer_width = [ordered]@{ enum = @(32, 64) }
        mode = [ordered]@{ enum = @("build", "analysis") }
        limits = $typeLimits
        expected = [ordered]@{ type = "object"; additionalProperties = $false; required = @("outcome", "build_accepted", "declarations", "diagnostics", "holes"); properties = [ordered]@{
            outcome = [ordered]@{ const = "ok" }
            build_accepted = [ordered]@{ type = "boolean" }
            declarations = [ordered]@{ type = "array"; items = $typeDeclaration }
            diagnostics = [ordered]@{ type = "array"; items = $typeDiagnostic }
            holes = [ordered]@{ type = "array"; items = $typeHole }
            constants = [ordered]@{ type = "array"; items = $typeConstant }
        } }
    })
    $schemas["semantic-conformance-case.schema.json"] = New-StrictSchema "anvl-semantic-conformance-case" @("schema", "id", "scenario", "rust_tests", "expected") ([ordered]@{
        schema = [ordered]@{ const = "anvl-semantic-conformance-case/$releaseVersion" }
        id = [ordered]@{ type = "string"; pattern = '^semantic\.[a-z0-9][a-z0-9._-]*$' }
        scenario = [ordered]@{ enum = @("materialization", "identity", "completeness_and_limits", "source_interface", "projection_and_provenance") }
        rust_tests = [ordered]@{ type = "array"; minItems = 1; uniqueItems = $true; items = [ordered]@{ type = "string"; pattern = '^[a-z][a-z0-9_]+$' } }
        expected = [ordered]@{ type = "object"; additionalProperties = $false; required = @("outcome", "invariants"); properties = [ordered]@{
            outcome = [ordered]@{ const = "ok" }
            invariants = [ordered]@{ type = "array"; minItems = 1; uniqueItems = $true; items = [ordered]@{ type = "string"; minLength = 1 } }
        } }
    })
    $formatterLimits = [ordered]@{ type = "object"; additionalProperties = $false; required = @("max_operations", "max_output_bytes"); properties = [ordered]@{
        max_operations = [ordered]@{ type = "integer"; minimum = 0 }
        max_output_bytes = [ordered]@{ type = "integer"; minimum = 0 }
    } }
    $schemas["formatter-conformance-case.schema.json"] = New-StrictSchema "anvl-formatter-conformance-case" @("schema", "id", "input_hex", "limits", "expected") ([ordered]@{
        schema = [ordered]@{ const = "anvl-formatter-conformance-case/$releaseVersion" }
        id = [ordered]@{ type = "string"; pattern = '^formatter\.[a-z0-9][a-z0-9._-]*$' }
        input_hex = [ordered]@{ type = "string"; pattern = '^(?:[0-9a-f]{2})*$' }
        limits = $formatterLimits
        expected = [ordered]@{ type = "object"; additionalProperties = $false; required = @("outcome", "output_hex", "idempotent", "syntax_equivalent"); properties = [ordered]@{
            outcome = [ordered]@{ enum = @("formatted", "syntax_rejected", "limit_exceeded") }
            output_hex = [ordered]@{ type = @("string", "null"); pattern = '^(?:[0-9a-f]{2})*$' }
            idempotent = [ordered]@{ type = @("boolean", "null") }
            syntax_equivalent = [ordered]@{ type = @("boolean", "null") }
        } }
    })
    $incrementalEdit = [ordered]@{ type = "object"; additionalProperties = $false; required = @("start", "end", "replacement_hex"); properties = [ordered]@{
        start = [ordered]@{ type = "integer"; minimum = 0 }
        end = [ordered]@{ type = "integer"; minimum = 0 }
        replacement_hex = [ordered]@{ type = "string"; pattern = '^(?:[0-9a-f]{2})*$' }
    } }
    $nullableBoolean = [ordered]@{ type = @("boolean", "null") }
    $nullableInteger = [ordered]@{ type = @("integer", "null"); minimum = 0 }
    $schemas["incremental-conformance-case.schema.json"] = New-StrictSchema "anvl-incremental-conformance-case" @("schema", "id", "old_input_hex", "edit", "limits", "expected") ([ordered]@{
        schema = [ordered]@{ const = "anvl-incremental-conformance-case/$releaseVersion" }
        id = [ordered]@{ type = "string"; pattern = '^incremental\.[a-z0-9][a-z0-9._-]*$' }
        old_input_hex = [ordered]@{ type = "string"; pattern = '^(?:[0-9a-f]{2})*$' }
        edit = $incrementalEdit
        limits = $parserLimits
        expected = [ordered]@{ type = "object"; additionalProperties = $false; required = @("outcome", "new_input_hex", "clean_equivalent", "complete", "recovered", "build_accepted", "min_reused_nodes", "min_reused_bytes"); properties = [ordered]@{
            outcome = [ordered]@{ enum = @("reparsed", "old_source_rejected", "prior_incomplete", "prior_mismatch", "edit_out_of_bounds", "edit_not_scalar_boundary", "new_source_rejected", "lex_error", "parse_error") }
            new_input_hex = [ordered]@{ type = @("string", "null"); pattern = '^(?:[0-9a-f]{2})*$' }
            clean_equivalent = $nullableBoolean
            complete = $nullableBoolean
            recovered = $nullableBoolean
            build_accepted = $nullableBoolean
            min_reused_nodes = $nullableInteger
            min_reused_bytes = $nullableInteger
        } }
    })
    $treePath = [ordered]@{ type = "string"; pattern = '^(?:[0-9]+(?:/[0-9]+)*)?$' }
    $treeNode = [ordered]@{ type = "object"; additionalProperties = $false; required = @("path", "kind", "start", "end", "parent"); properties = [ordered]@{
        path = $treePath
        kind = [ordered]@{ enum = @($syntaxKinds) + @("error") }
        start = [ordered]@{ type = "integer"; minimum = 0 }
        end = [ordered]@{ type = "integer"; minimum = 0 }
        parent = [ordered]@{ type = @("string", "null"); pattern = '^(?:[0-9]+(?:/[0-9]+)*)?$' }
    } }
    $treeLeaf = [ordered]@{ type = "object"; additionalProperties = $false; required = @("path", "kind", "name", "start", "end", "text_hex"); properties = [ordered]@{
        path = $treePath
        kind = [ordered]@{ enum = @("token", "trivia", "missing", "skipped") }
        name = [ordered]@{ enum = @($tokenDefinitions.kind) + @($triviaDefinitions.kind) }
        start = [ordered]@{ type = "integer"; minimum = 0 }
        end = [ordered]@{ type = "integer"; minimum = 0 }
        text_hex = [ordered]@{ type = "string"; pattern = '^(?:[0-9a-f]{2})*$' }
    } }
    $treeCheck = [ordered]@{ type = "object"; additionalProperties = $false; required = @("name", "passed"); properties = [ordered]@{
        name = $string
        passed = [ordered]@{ type = "boolean" }
    } }
    $treeErrorNames = @("invalid_leaf_text", "invalid_lexical_span", "leaf_outside_node", "finish_without_node", "root_already_complete", "no_root", "unclosed_node", "invalid_child_index", "width_overflow", "text_bytes", "elements", "open_node_depth")
    $treeLimits = [ordered]@{ type = "object"; additionalProperties = $false; required = @("max_text_bytes", "max_elements", "max_open_node_depth"); properties = [ordered]@{
        max_text_bytes = [ordered]@{ type = "integer"; minimum = 0 }
        max_elements = [ordered]@{ type = "integer"; minimum = 0 }
        max_open_node_depth = [ordered]@{ type = "integer"; minimum = 0 }
    } }
    $treeStartEvent = [ordered]@{ type = "object"; additionalProperties = $false; required = @("op", "kind"); properties = [ordered]@{
        op = [ordered]@{ const = "start" }
        kind = [ordered]@{ enum = @($syntaxKinds) + @("error") }
    } }
    $treeLeafEvent = [ordered]@{ type = "object"; additionalProperties = $false; required = @("op", "kind", "name", "text_hex"); properties = [ordered]@{
        op = [ordered]@{ const = "leaf" }
        kind = [ordered]@{ enum = @("token", "trivia", "missing", "skipped") }
        name = [ordered]@{ enum = @($tokenDefinitions.kind) + @($triviaDefinitions.kind) }
        text_hex = [ordered]@{ type = "string"; pattern = '^(?:[0-9a-f]{2})*$' }
    } }
    $treeLexicalEvent = [ordered]@{ type = "object"; additionalProperties = $false; required = @("op", "kind", "name", "source_hex", "start", "end"); properties = [ordered]@{
        op = [ordered]@{ const = "lexical" }
        kind = [ordered]@{ enum = @("token", "trivia") }
        name = [ordered]@{ enum = @($tokenDefinitions.kind) + @($triviaDefinitions.kind) }
        source_hex = [ordered]@{ type = "string"; pattern = '^(?:[0-9a-f]{2})*$' }
        start = [ordered]@{ type = "integer"; minimum = 0 }
        end = [ordered]@{ type = "integer"; minimum = 0 }
    } }
    $treeFinishNodeEvent = [ordered]@{ type = "object"; additionalProperties = $false; required = @("op"); properties = [ordered]@{ op = [ordered]@{ const = "finish_node" } } }
    $treeFinishTreeEvent = [ordered]@{ type = "object"; additionalProperties = $false; required = @("op"); properties = [ordered]@{ op = [ordered]@{ const = "finish_tree" } } }
    $treeProgram = [ordered]@{ type = "object"; additionalProperties = $false; required = @("id", "limits", "expected_error", "events"); properties = [ordered]@{
        id = [ordered]@{ type = "string"; pattern = '^[a-z][a-z0-9_]*$' }
        limits = $treeLimits
        expected_error = [ordered]@{ enum = @($null) + $treeErrorNames }
        events = [ordered]@{ type = "array"; minItems = 1; items = [ordered]@{ oneOf = @($treeStartEvent, $treeLeafEvent, $treeLexicalEvent, $treeFinishNodeEvent, $treeFinishTreeEvent) } }
    } }
    $treeTokenEdit = [ordered]@{ type = "object"; additionalProperties = $false; required = @("source_tree", "path", "kind", "name", "text_hex", "result_tree"); properties = [ordered]@{
        source_tree = [ordered]@{ type = "string"; pattern = '^[a-z][a-z0-9_]*$' }
        path = $treePath
        kind = [ordered]@{ enum = @("token", "trivia", "missing", "skipped") }
        name = [ordered]@{ enum = @($tokenDefinitions.kind) + @($triviaDefinitions.kind) }
        text_hex = [ordered]@{ type = "string"; pattern = '^(?:[0-9a-f]{2})*$' }
        result_tree = [ordered]@{ type = "string"; pattern = '^[a-z][a-z0-9_]*$' }
    } }
    $treeNodeEdit = [ordered]@{ type = "object"; additionalProperties = $false; required = @("source_tree", "path", "replacement_tree", "result_tree"); properties = [ordered]@{
        source_tree = [ordered]@{ type = "string"; pattern = '^[a-z][a-z0-9_]*$' }
        path = $treePath
        replacement_tree = [ordered]@{ type = "string"; pattern = '^[a-z][a-z0-9_]*$' }
        result_tree = [ordered]@{ type = "string"; pattern = '^[a-z][a-z0-9_]*$' }
    } }
    $treeAssertion = [ordered]@{ type = "object"; additionalProperties = $false; required = @("name", "predicate", "left_tree", "left_path", "right_tree", "right_path", "text_hex", "other_text_hex"); properties = [ordered]@{
        name = [ordered]@{ type = "string"; pattern = '^[a-z][a-z0-9_]*$' }
        predicate = [ordered]@{ enum = @("text_eq", "parent_id_eq", "siblings_text_eq", "width_eq", "node_id_eq", "node_id_ne") }
        left_tree = [ordered]@{ type = "string"; pattern = '^[a-z][a-z0-9_]*$' }
        left_path = $treePath
        right_tree = [ordered]@{ type = "string"; pattern = '^(?:[a-z][a-z0-9_]*)?$' }
        right_path = $treePath
        text_hex = [ordered]@{ type = "string"; pattern = '^(?:[0-9a-f]{2})*$' }
        other_text_hex = [ordered]@{ type = "string"; pattern = '^(?:[0-9a-f]{2})*$' }
    } }
    $treeInput = [ordered]@{ type = "object"; additionalProperties = $false; required = @("programs", "token_edits", "node_edits", "report_tree", "assertions"); properties = [ordered]@{
        programs = [ordered]@{ type = "array"; minItems = 1; items = $treeProgram }
        token_edits = [ordered]@{ type = "array"; items = $treeTokenEdit }
        node_edits = [ordered]@{ type = "array"; items = $treeNodeEdit }
        report_tree = [ordered]@{ type = @("string", "null"); pattern = '^[a-z][a-z0-9_]*$' }
        assertions = [ordered]@{ type = "array"; items = $treeAssertion }
    } }
    $schemas["tree-conformance-case.schema.json"] = New-StrictSchema "anvl-tree-conformance-case" @("schema", "id", "scenario", "input", "expected") ([ordered]@{
        schema = [ordered]@{ const = "anvl-tree-conformance-case/$releaseVersion" }
        id = [ordered]@{ type = "string"; pattern = '^tree\.[a-z0-9][a-z0-9._-]*$' }
        scenario = [ordered]@{ enum = @("navigation", "reuse", "limits") }
        input = $treeInput
        expected = [ordered]@{ type = "object"; additionalProperties = $false; required = @("text_hex", "nodes", "leaves", "checks", "errors"); properties = [ordered]@{
            text_hex = [ordered]@{ type = "string"; pattern = '^(?:[0-9a-f]{2})*$' }
            nodes = [ordered]@{ type = "array"; items = $treeNode }
            leaves = [ordered]@{ type = "array"; items = $treeLeaf }
            checks = [ordered]@{ type = "array"; items = $treeCheck }
            errors = [ordered]@{ type = "array"; items = [ordered]@{ enum = $treeErrorNames } }
        } }
    })
    $evidenceCommandCapture = [ordered]@{ type = "object"; additionalProperties = $false; required = @("argv", "exit_code", "output_hash"); properties = [ordered]@{ argv = $stringArray; exit_code = [ordered]@{ type = "integer" }; output_hash = $hashString } }
    $redCommandCapture = [ordered]@{ type = @("object", "null"); additionalProperties = $false; required = @("argv", "exit_code", "output_hash", "expected_failure"); properties = [ordered]@{ argv = $stringArray; exit_code = [ordered]@{ type = "integer" }; output_hash = $hashString; expected_failure = [ordered]@{ type = "string"; minLength = 1 } } }
    $schemas["evidence.schema.json"] = New-StrictSchema "anvl-evidence" @("schema", "task_id", "base_revision", "result_revision", "agent", "inputs", "changes", "commands", "results", "known_limits", "review") ([ordered]@{
        schema = [ordered]@{ const = "anvl-evidence/$releaseVersion" }; task_id = $string; base_revision = $string; result_revision = $string
        agent = [ordered]@{ type = "object"; additionalProperties = $false; required = @("system", "model", "policy"); properties = [ordered]@{ system = $string; model = $string; policy = $string } }
        inputs = [ordered]@{ type = "object"; additionalProperties = $false; required = @("spec_rules", "context_hash"); properties = [ordered]@{ spec_rules = $stringArray; context_hash = $hashString } }
        changes = [ordered]@{ type = "object"; additionalProperties = $false; required = @("files", "semantic_change"); properties = [ordered]@{ files = $stringArray; semantic_change = [ordered]@{ type = "boolean" } } }
        development = [ordered]@{ type = "object"; additionalProperties = $false; required = @("strategy", "red", "green"); properties = [ordered]@{ strategy = [ordered]@{ enum = @("tdd", "validation_first") }; red = $redCommandCapture; green = $evidenceCommandCapture } }
        external_validations = [ordered]@{ type = "array"; uniqueItems = $true; items = [ordered]@{ type = "object"; additionalProperties = $false; required = @("class", "status", "attestor_kind", "attested_by", "artifact"); properties = [ordered]@{ class = [ordered]@{ enum = $externalDependencyClasses }; status = [ordered]@{ const = "satisfied" }; attestor_kind = [ordered]@{ enum = $externalAttestorKinds }; attested_by = [ordered]@{ type = "string"; minLength = 1 }; artifact = [ordered]@{ type = "string"; minLength = 1 } } } }
        commands = [ordered]@{ type = "array"; items = $evidenceCommandCapture }
        results = [ordered]@{ type = "object"; additionalProperties = $false; required = @("tests_passed", "tests_failed", "schema_valid"); properties = [ordered]@{ tests_passed = [ordered]@{ type = "integer"; minimum = 0 }; tests_failed = [ordered]@{ type = "integer"; minimum = 0 }; schema_valid = [ordered]@{ type = "boolean" } } }
        known_limits = $stringArray
        review = [ordered]@{ type = "object"; additionalProperties = $false; required = @("reviewer", "status"); properties = [ordered]@{ reviewer = $string; status = $string } }
    })
    $schemas["slice-completeness.schema.json"] = New-StrictSchema "anvl-slice-completeness" @("complete", "budget_exhausted", "included_roots", "omitted_dependencies") ([ordered]@{
        complete = [ordered]@{ type = "boolean" }; budget_exhausted = [ordered]@{ type = "boolean" }; included_roots = $stringArray; omitted_dependencies = $stringArray
    })
    $schemas["target.schema.json"] = New-StrictSchema "anvl-target" @("schema", "triple", "architecture", "operating_system", "environment", "pointer_width", "endianness", "baseline_cpu", "optional_features", "atomic_widths", "object_format", "calling_convention", "unwind_model", "standard_library_profile") ([ordered]@{
        schema = [ordered]@{ const = "anvl-target/$releaseVersion" }; triple = $string; architecture = $string; operating_system = $string; environment = $string
        pointer_width = [ordered]@{ type = "integer"; minimum = 1 }; endianness = [ordered]@{ enum = @("little", "big") }; baseline_cpu = $string; optional_features = $stringArray
        atomic_widths = [ordered]@{ type = "array"; items = [ordered]@{ type = "integer"; minimum = 1 }; uniqueItems = $true }; object_format = $string; calling_convention = $string; unwind_model = $string; standard_library_profile = $string
    })
    # Decision 0040: an experimental, closed M2 contract, not a change to generic descriptors.
    $emptyArray = [ordered]@{ type = "array"; maxItems = 0 }
    $m2Hash = @{ type = "string"; pattern = '^sha256:[0-9a-f]{64}$'; minLength = 71; maxLength = 71 }
    $m2TargetProperties = [ordered]@{
        schema = @{ const = "anvl-m2-target/0.1" }; name = @{ const = "wasm32-core1-experimental" }
        architecture = @{ const = "wasm32" }; pointer_width = @{ const = 32 }; endianness = @{ const = "little" }
        operating_system = @{ const = "none" }; environment = @{ const = "freestanding" }
        object_format = @{ const = "wasm-core" }; core_version = @{ const = "1.0" }
        optional_features = $emptyArray; atomic_widths = $emptyArray
        calling_convention = @{ const = "anvl-core-wasm-experimental/0.1" }; portability_tier = @{ const = "experimental" }
    }
    $schemas["m2-target.schema.json"] = New-StrictSchema "anvl-m2-target" @($m2TargetProperties.Keys) $m2TargetProperties
    $schemas["m2-target.schema.json"]['$id'] = "https://anvl.dev/schemas/anvl-m2-target/0.1"
    $m2Limits = [ordered]@{
        type = "object"; additionalProperties = $false
        required = @("module_bytes", "functions", "total_locals", "memory_pages", "tables", "instances", "host_resources", "fuel", "deadline_ms")
        properties = [ordered]@{
            module_bytes = @{ type = "integer"; minimum = 1; maximum = 1048576 }
            functions = @{ type = "integer"; minimum = 1; maximum = 256 }
            total_locals = @{ type = "integer"; minimum = 0; maximum = 4096 }
            memory_pages = @{ const = 0 }; tables = @{ const = 0 }; instances = @{ const = 1 }; host_resources = @{ const = 0 }
            fuel = @{ type = "integer"; minimum = 1; maximum = 1000000 }
            deadline_ms = @{ type = "integer"; minimum = 1; maximum = 1000 }
        }
    }
    $m2Enforcement = @("independent-validation", "structural-limits", "fuel", "deadline", "cancellation", "revocation", "trap-containment")
    $m2ProfileProperties = [ordered]@{
        schema = @{ const = "anvl-m2-profile/0.1" }; name = @{ const = "core0-wasm-no-capabilities" }
        edition = @{ const = $edition }; projection = @{ const = "restricted-core" }
        capabilities = $emptyArray; imports = $emptyArray; optional_features = $emptyArray; limits = $m2Limits
        required_enforcement = @{ type = "array"; minItems = 7; maxItems = 7; uniqueItems = $true; items = @{ enum = $m2Enforcement } }
        component_adapter = @{ type = "null" }; wasi = @{ type = "null" }
    }
    $schemas["m2-profile.schema.json"] = New-StrictSchema "anvl-m2-profile" @($m2ProfileProperties.Keys) $m2ProfileProperties
    $schemas["m2-profile.schema.json"]['$id'] = "https://anvl.dev/schemas/anvl-m2-profile/0.1"
    $m2Binding = [ordered]@{
        type = "object"; additionalProperties = $false; required = @("sha256", "bytes")
        properties = @{ sha256 = $m2Hash; bytes = @{ type = "integer"; minimum = 0; maximum = 2147483647 } }
    }
    $m2Bindings = [ordered]@{}
    foreach ($role in @("source", "semantic_graph", "core_ssa", "target", "profile", "interface", "dependency_lock", "compiler_configuration", "environment", "debug", "provenance", "producer", "payload")) {
        $m2Bindings[$role] = $m2Binding
    }
    $m2ArtifactProperties = [ordered]@{
        schema = @{ const = "anvl-m2-artifact/0.1" }; edition = @{ const = $edition }; projection = @{ const = "restricted-core" }
        specification_graph_hash = $m2Hash; semantic_configuration_hash = $m2Hash
        target = @{ type = "string"; minLength = 1; maxLength = 128 }; profile = @{ type = "string"; minLength = 1; maxLength = 128 }
        pointer_width = @{ type = "integer"; enum = @(32, 64) }
        producer = @{
            type = "object"; additionalProperties = $false; required = @("name", "version")
            properties = @{
                name = @{ const = "anvl-stage0" }
                version = @{ type = "string"; maxLength = 64; pattern = '^(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)(?![\s\S])' }
            }
        }
        capabilities = $emptyArray; imports = $emptyArray; optional_features = $emptyArray
        bindings = @{ type = "object"; additionalProperties = $false; required = @($m2Bindings.Keys); properties = $m2Bindings }
        predecessor = @{ anyOf = @($m2Hash, @{ type = "null" }) }
        rollback = @{ anyOf = @($m2Hash, @{ type = "null" }) }
    }
    $schemas["m2-artifact.schema.json"] = New-StrictSchema "anvl-m2-artifact" @($m2ArtifactProperties.Keys) $m2ArtifactProperties
    $schemas["m2-artifact.schema.json"]['$id'] = "https://anvl.dev/schemas/anvl-m2-artifact/0.1"

    # Decision 0041: separate synchronous Component authority. Never broaden the old /0.1 objects.
    $componentAdapter = @{ const = "anvl-component-adapter/0.1" }
    $componentCapabilities = @{ type = "array"; maxItems = 1; uniqueItems = $true; items = @{ const = "anvl:test/trace@0.1.0" } }
    $componentImports = @{ type = "array"; maxItems = 1; uniqueItems = $true; items = @{ const = "anvl:test/trace@0.1.0#echo" } }
    $componentTargetProperties = [ordered]@{
        schema = @{ const = "anvl-m2-component-target/0.1" }; name = @{ const = "wasm32-component-sync-experimental" }
        architecture = @{ const = "wasm32" }; pointer_width = @{ const = 32 }; endianness = @{ const = "little" }
        operating_system = @{ const = "none" }; environment = @{ const = "freestanding" }
        object_format = @{ const = "wasm-component" }; core_version = @{ const = "1.0" }
        optional_features = $emptyArray; atomic_widths = $emptyArray
        calling_convention = $componentAdapter; portability_tier = @{ const = "experimental" }
    }
    $componentResourceProperties = [ordered]@{
        component_bytes = @{ type = "integer"; minimum = 1; maximum = 1048576 }
        core_functions = @{ type = "integer"; minimum = 0; maximum = 256 }
        function_locals = @{ type = "integer"; minimum = 0; maximum = 4096 }
        function_operators = @{ type = "integer"; minimum = 0; maximum = 100000 }
        control_depth = @{ type = "integer"; minimum = 0; maximum = 64 }
        operand_stack = @{ type = "integer"; minimum = 0; maximum = 4096 }
        memory_pages = @{ type = "integer"; minimum = 0; maximum = 2 }
        core_instances = @{ type = "integer"; minimum = 0; maximum = 4 }
        tables = @{ const = 0 }; handles = @{ const = 0 }
    }
    # Function fields are per-function maxima; memory/instances/functions charge the entire closure.
    $componentResources = @{ type = "object"; additionalProperties = $false; required = @($componentResourceProperties.Keys); properties = $componentResourceProperties }
    $componentLimitProperties = [ordered]@{}
    foreach ($key in $componentResourceProperties.Keys) { $componentLimitProperties[$key] = $componentResourceProperties[$key] }
    $componentLimitProperties.fuel = @{ type = "integer"; minimum = 1; maximum = 1000000 }
    $componentLimitProperties.deadline_ms = @{ type = "integer"; minimum = 1; maximum = 1000 }
    $componentLimitProperties.host_requests = @{ type = "integer"; minimum = 0; maximum = 128 }
    $componentLimitProperties.host_trace_bytes = @{ type = "integer"; minimum = 0; maximum = 16384 }
    $componentProfileProperties = [ordered]@{
        schema = @{ const = "anvl-m2-component-profile/0.1" }; name = @{ const = "core0-component-scalar-test" }
        edition = @{ const = $edition }; projection = @{ const = "component" }
        capabilities = $componentCapabilities; imports = $componentImports; optional_features = $emptyArray
        limits = @{ type = "object"; additionalProperties = $false; required = @($componentLimitProperties.Keys); properties = $componentLimitProperties }
        required_enforcement = @{ type = "array"; minItems = 7; maxItems = 7; uniqueItems = $true; items = @{ enum = $m2Enforcement } }
        component_adapter = $componentAdapter; wasi = @{ type = "null" }
        guest_memory_growth = @{ const = $false }; reentrant = @{ const = $false }; asynchronous = @{ const = $false }
    }
    $componentAdapterProperties = [ordered]@{
        schema = @{ const = "anvl-m2-component-adapter/0.1" }; name = $componentAdapter
        canonical_abi_revision = @{ const = "7c676115e93cd7d54c1732d95c54c6a3de7c5ae0" }
        canonical_abi_subset = @{ const = "synchronous-scalars-records-results/0.1" }
        digest_word_order = @{ const = "little-endian-u64" }; updates = @{ const = "parameter-order-on-normal-and-anvl-panic" }
        wasm_tools = @{ const = @{ version = "1.258.0"; sha256 = "sha256:c04da4981b66aa92f56d71a5f033f86265273b42f27724fb5a3c3638306fe991" } }
        wasmtime = @{ const = @{ version = "48.0.1"; windows_sha256 = "sha256:330d446f804341e3c3614c871b928ddb2813a37c37f78039ad10de87c16138c4"; linux_sha256 = "sha256:5a61e28214e31c2a52154103407bae5265a36732b3af502609e5ffe19f249463" } }
        wasi = @{ type = "null" }
    }
    $componentBindings = [ordered]@{}
    foreach ($role in @("source", "semantic_graph", "core_ssa", "target", "profile", "interface", "dependency_lock", "compiler_configuration", "environment", "debug", "provenance", "producer", "semantic_core", "wit", "adapter", "adapter_configuration", "payload")) {
        $componentBindings[$role] = $m2Binding
    }
    $componentArtifactProperties = [ordered]@{
        schema = @{ const = "anvl-m2-component-artifact/0.1" }; edition = @{ const = $edition }; projection = @{ const = "component" }
        specification_graph_hash = $m2Hash; semantic_configuration_hash = $m2Hash
        target = @{ type = "string"; minLength = 1; maxLength = 128 }; profile = @{ type = "string"; minLength = 1; maxLength = 128 }
        pointer_width = @{ const = 32 }; producer = $m2ArtifactProperties.producer; component_adapter = $componentAdapter
        capabilities = $componentCapabilities; imports = $componentImports; optional_features = $emptyArray
        bindings = @{ type = "object"; additionalProperties = $false; required = @($componentBindings.Keys); properties = $componentBindings }
        resources = $componentResources
        predecessor = @{ anyOf = @($m2Hash, @{ type = "null" }) }; rollback = @{ anyOf = @($m2Hash, @{ type = "null" }) }
    }
    foreach ($entry in @(
        @{ name = "target"; properties = $componentTargetProperties },
        @{ name = "profile"; properties = $componentProfileProperties },
        @{ name = "adapter"; properties = $componentAdapterProperties },
        @{ name = "artifact"; properties = $componentArtifactProperties }
    )) {
        $key = "m2-component-$($entry.name).schema.json"
        $schemas[$key] = New-StrictSchema "anvl-m2-component-$($entry.name)" @($entry.properties.Keys) $entry.properties
        $schemas[$key]['$id'] = "https://anvl.dev/schemas/anvl-m2-component-$($entry.name)/0.1"
    }

    # Decision 0042: a capability-sealed fresh-worker host. These objects are a
    # separate experimental authority surface; they do not widen either older
    # M2 profile. Keep transport ceilings here identical to the implementation.
    $hostId = @{ type = "string"; minLength = 1; maxLength = 128; pattern = '^[A-Za-z0-9._:-]+$' }
    $hostU8 = @{ type = "integer"; minimum = 0; maximum = 255 }
    $hostI64 = @{ type = "integer"; minimum = -9223372036854775808; maximum = 9223372036854775807 }
    $hostU64 = @{ type = "integer"; minimum = 0 }
    $hostClasses = @("success", "language_panic", "capability_denied", "capability_revoked", "cancelled", "deadline_exceeded", "fuel_exhausted", "guest_trap", "resource_exhausted", "worker_crash", "protocol_violation")
    $hostFailureClasses = @($hostClasses | Where-Object { $_ -cne "success" })
    $hostEngine = @{ enum = @("wasmtime", "wasmi") }
    $hostEngineVersion = @{ type = "string"; minLength = 5; maxLength = 32; pattern = '^(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)$' }
    $hostRevocation = @{
        type = "object"; additionalProperties = $false; required = @("lineage", "through_generation")
        properties = @{ lineage = $hostId; through_generation = @{ type = "integer"; minimum = 1 } }
    }
    $hostGrantProperties = [ordered]@{
        schema = @{ const = "anvl-capability-grant/0.1" }; id = $hostId
        issuer = @{ const = "anvl-trusted-local-supervisor/0.1" }; subject_sha256 = $m2Hash
        audience = @{ const = "anvl-host-worker/0.1" }; resource = @{ const = "anvl:test/trace@0.1.0" }
        action = @{ const = "echo" }; scope = @{ const = "canonical-u8-identity" }
        policy = @{ const = "anvl-complete-mediation-no-retry/0.1" }
        not_before = $hostU64; not_after = $hostU64; lineage = $hostId
        generation = @{ type = "integer"; minimum = 1 }
    }
    $schemas["m2-restricted-capability-grant.schema.json"] = New-StrictSchema "anvl-capability-grant" @($hostGrantProperties.Keys) $hostGrantProperties
    $schemas["m2-restricted-capability-grant.schema.json"]['$id'] = "https://anvl.dev/schemas/anvl-capability-grant/0.1"

    $hostLimitProperties = [ordered]@{
        module_bytes = @{ const = 1048576 }; functions = @{ const = 256 }; total_locals = @{ const = 4096 }
        operators_per_function = @{ const = 100000 }; control_depth = @{ const = 64 }; operand_stack = @{ const = 4096 }
        guest_memory_pages = @{ const = 0 }; compiler_private_transport_memory_pages = @{ const = 1 }
        tables = @{ const = 0 }; instances = @{ const = 1 }; fuel = @{ const = 1000000 }
        host_requests = @{ const = 128 }; host_trace_bytes = @{ const = 16384 }
        setup_deadline_ms = @{ const = 5000 }; running_deadline_ms = @{ const = 1000 }
        worker_committed_memory_bytes = @{ const = 268435456 }; cpu_logical_cores = @{ const = 1 }
        active_worker_processes = @{ const = 1 }; child_processes = @{ const = 0 }
        protocol_input_bytes = @{ const = 2097152 }; protocol_output_bytes = @{ const = 65536 }
    }
    $hostProfileProperties = [ordered]@{
        schema = @{ const = "anvl-restricted-host-profile/0.1" }; name = @{ const = "trace-echo-fresh-worker" }
        edition = @{ const = $edition }; projection = @{ const = "restricted-host" }
        capabilities = @{ type = "array"; minItems = 1; maxItems = 1; uniqueItems = $true; items = @{ const = "anvl:test/trace@0.1.0" } }
        imports = @{ type = "array"; minItems = 1; maxItems = 1; uniqueItems = $true; items = @{ const = "anvl:test/trace@0.1.0#echo" } }
        optional_features = $emptyArray
        engines = @{
            type = "object"; additionalProperties = $false; required = @("primary", "independent")
            properties = @{
                primary = @{ type = "object"; additionalProperties = $false; required = @("name", "version"); properties = @{ name = @{ const = "wasmtime" }; version = $hostEngineVersion } }
                independent = @{ type = "object"; additionalProperties = $false; required = @("name", "version", "extra_checks"); properties = @{ name = @{ const = "wasmi" }; version = $hostEngineVersion; extra_checks = @{ const = $true } } }
            }
        }
        limits = @{ type = "object"; additionalProperties = $false; required = @($hostLimitProperties.Keys); properties = $hostLimitProperties }
        containment = @{
            type = "object"; additionalProperties = $false; required = @("windows", "ubuntu", "missing_mechanism")
            properties = @{
                windows = @{ type = "array"; minItems = 2; maxItems = 2; uniqueItems = $true; items = @{ enum = @("no-capability-appcontainer", "creation-time-job") } }
                ubuntu = @{ type = "array"; minItems = 2; maxItems = 2; uniqueItems = $true; items = @{ enum = @("bubblewrap-namespaces", "systemd-user-cgroup-v2") } }
                missing_mechanism = @{ const = "fail_closed" }
            }
        }
        worker_lifecycle = @{ const = "fresh-per-invocation" }; retry = @{ const = "never" }; wasi = @{ type = "null" }
    }
    $schemas["m2-restricted-host-profile.schema.json"] = New-StrictSchema "anvl-restricted-host-profile" @($hostProfileProperties.Keys) $hostProfileProperties
    $schemas["m2-restricted-host-profile.schema.json"]['$id'] = "https://anvl.dev/schemas/anvl-restricted-host-profile/0.1"

    $hostRequestProperties = [ordered]@{
        schema = @{ const = "anvl-host-request/0.1" }; invocation_id = $hostId; engine = $hostEngine
        module_base64 = @{ type = "string"; minLength = 4; maxLength = 1398104; pattern = '^(?:[A-Za-z0-9+/]{4})*(?:[A-Za-z0-9+/]{2}==|[A-Za-z0-9+/]{3}=)?$' }
        arguments = @{ type = "array"; maxItems = 128; items = $hostI64 }
        inout_offset = @{ type = "integer"; minimum = 0; maximum = 65536; multipleOf = 8 }
        inout_count = @{ type = "integer"; minimum = 0; maximum = 128 }
        now = $hostU64
        grant = @{ type = "object"; additionalProperties = $false; required = @($hostGrantProperties.Keys); properties = $hostGrantProperties }
        revocations = @{ type = "array"; maxItems = 128; items = $hostRevocation }
    }
    $schemas["m2-host-request.schema.json"] = New-StrictSchema "anvl-host-request" @($hostRequestProperties.Keys) $hostRequestProperties
    $schemas["m2-host-request.schema.json"]['$id'] = "https://anvl.dev/schemas/anvl-host-request/0.1"

    $hostControlProperties = [ordered]@{
        schema = @{ const = "anvl-host-control/0.1" }; invocation_id = $hostId
        kind = @{ enum = @("continue", "revoke", "cancel") }; sequence = $hostU64
    }
    $schemas["m2-host-control.schema.json"] = New-StrictSchema "anvl-host-control" @($hostControlProperties.Keys) $hostControlProperties
    $schemas["m2-host-control.schema.json"]['$id'] = "https://anvl.dev/schemas/anvl-host-control/0.1"

    $hostExecution = @{
        type = "object"; additionalProperties = $false; required = @("encoded", "inout", "trace", "fuel_consumed")
        properties = @{
            encoded = $hostI64; inout = @{ type = "array"; maxItems = 128; items = $hostI64 }
            trace = @{ type = "array"; maxItems = 128; items = $hostU8 }
            fuel_consumed = @{ type = "integer"; minimum = 0; maximum = 1000000 }
        }
    }
    $hostWorkerProperties = [ordered]@{
        schema = @{ const = "anvl-host-worker/0.1" }; invocation_id = $hostId
        kind = @{ enum = @("ready", "effect", "final") }; sequence = $hostU64
        pid = @{ type = "integer"; minimum = 1 }; value = @{ type = @("integer", "null"); minimum = 0; maximum = 255 }
        class = @{ anyOf = @(@{ type = "null" }, @{ enum = $hostClasses }) }
        execution = @{ anyOf = @(@{ type = "null" }, $hostExecution) }
    }
    $schemas["m2-host-worker.schema.json"] = New-StrictSchema "anvl-host-worker" @($hostWorkerProperties.Keys) $hostWorkerProperties
    $schemas["m2-host-worker.schema.json"]['$id'] = "https://anvl.dev/schemas/anvl-host-worker/0.1"

    $hostPreflightProperties = [ordered]@{
        schema = @{ const = "anvl-host-preflight/0.1" }; invocation_id = $hostId
        class = @{ enum = @("accepted") + $hostFailureClasses }
    }
    $schemas["m2-host-preflight.schema.json"] = New-StrictSchema "anvl-host-preflight" @($hostPreflightProperties.Keys) $hostPreflightProperties
    $schemas["m2-host-preflight.schema.json"]['$id'] = "https://anvl.dev/schemas/anvl-host-preflight/0.1"

    $hostResultProperties = [ordered]@{
        schema = @{ const = "anvl-restricted-host-result/0.1" }; invocation_id = $hostId; class = @{ enum = $hostClasses }
        engine = @{ anyOf = @(@{ type = "null" }, $hostEngine) }; worker_started = @{ type = "boolean" }
        effect_prefix = @{ type = "array"; maxItems = 128; items = $hostU8 }
        execution = @{ anyOf = @(@{ type = "null" }, $hostExecution) }
        operational = @{
            type = "object"; additionalProperties = $false; required = @("platform", "contained", "elapsed_ms", "peak_worker_memory_bytes", "cpu_ns")
            properties = @{
                platform = @{ enum = @("windows", "ubuntu") }; contained = @{ type = "boolean" }
                elapsed_ms = $hostU64; peak_worker_memory_bytes = @{ type = "integer"; minimum = 0 }
                cpu_ns = @{ anyOf = @(@{ type = "null" }, $hostU64) }
            }
        }
    }
    $schemas["m2-host-result.schema.json"] = New-StrictSchema "anvl-restricted-host-result" @($hostResultProperties.Keys) $hostResultProperties
    $schemas["m2-host-result.schema.json"]['$id'] = "https://anvl.dev/schemas/anvl-restricted-host-result/0.1"

    $schemas["profile.schema.json"] = New-StrictSchema "anvl-profile" @("schema", "name", "edition", "capabilities", "assurance", "runtime_tiers") ([ordered]@{
        schema = [ordered]@{ const = "anvl-profile/$releaseVersion" }; name = $string; edition = $string; capabilities = $stringArray; assurance = $stringArray; runtime_tiers = $stringArray
    })
    $schemas["experiment.schema.json"] = New-StrictSchema "anvl-experiment" @("schema", "experiment_id", "question", "baseline", "hard_constraints", "candidates", "common_subset", "metrics", "holdouts", "targets", "models_or_agents", "search_method", "selection", "human_gate") ([ordered]@{
        schema = [ordered]@{ const = "anvl-experiment/$releaseVersion" }; experiment_id = $string; question = $string; baseline = $string; hard_constraints = $stringArray; candidates = $stringArray; common_subset = $string; metrics = $stringArray; holdouts = $string; targets = $stringArray; models_or_agents = $stringArray; search_method = $string; selection = $string; human_gate = [ordered]@{ const = "required" }
    })
    $designSource = [ordered]@{
        type = "object"
        additionalProperties = $false
        required = @("id", "kind", "title", "url", "pin", "accessed_on", "supports", "caution")
        properties = [ordered]@{
            id = [ordered]@{ type = "string"; pattern = '^S[0-9]{3}$' }
            kind = [ordered]@{ enum = @("specification", "paper", "official_documentation", "local_evidence") }
            title = [ordered]@{ type = "string"; minLength = 1 }
            url = [ordered]@{ type = "string"; minLength = 1 }
            pin = [ordered]@{ type = "string"; minLength = 1 }
            accessed_on = [ordered]@{ type = "string"; format = "date" }
            supports = [ordered]@{ type = "array"; minItems = 1; uniqueItems = $true; items = [ordered]@{ type = "string"; minLength = 1 } }
            caution = [ordered]@{ type = "string"; minLength = 1 }
        }
    }
    $designDecision = [ordered]@{
        type = "object"
        additionalProperties = $false
        required = @("id", "path", "content_hash", "status", "risk", "coverage_level", "source_ids", "alternatives_reviewed", "executable_evidence", "migration_and_rollback", "revisit_triggers", "owner_gate", "disposition", "notes")
        properties = [ordered]@{
            id = [ordered]@{ type = "string"; pattern = '^[0-9]{4}$' }
            path = [ordered]@{ type = "string"; pattern = '^spec/decisions/[0-9]{4}-[a-z0-9-]+\.md$' }
            content_hash = $hashString
            status = [ordered]@{ enum = @("accepted", "proposed") }
            risk = [ordered]@{ enum = @("low", "medium", "high", "critical") }
            coverage_level = [ordered]@{ enum = @("local_evidence", "bounded_primary_research", "competing_design_experiment", "formal_or_independent_evidence") }
            source_ids = [ordered]@{ type = "array"; minItems = 1; uniqueItems = $true; items = [ordered]@{ type = "string"; pattern = '^S[0-9]{3}$' } }
            alternatives_reviewed = [ordered]@{ type = "array"; minItems = 1; uniqueItems = $true; items = [ordered]@{ type = "string"; minLength = 1 } }
            executable_evidence = [ordered]@{ type = "array"; minItems = 1; uniqueItems = $true; items = [ordered]@{ type = "string"; minLength = 1 } }
            migration_and_rollback = [ordered]@{ type = "string"; minLength = 1 }
            revisit_triggers = [ordered]@{ type = "array"; minItems = 1; uniqueItems = $true; items = [ordered]@{ type = "string"; minLength = 1 } }
            owner_gate = [ordered]@{ const = "repository_owner" }
            disposition = [ordered]@{ enum = @("sufficient", "sufficient_with_trigger", "bounded_repair_required", "owner_review_required") }
            notes = [ordered]@{ type = "string"; minLength = 1 }
        }
    }
    $designFrontier = [ordered]@{
        type = "object"
        additionalProperties = $false
        required = @("id", "scope", "risk", "review_state", "earliest_review_point", "latest_safe_point", "activation_tasks", "evidence_trigger", "review_depth", "blocking_effect", "owner_gate", "source_ids", "alternatives_to_compare", "experiment_required", "migration_and_rollback", "notes")
        properties = [ordered]@{
            id = [ordered]@{ type = "string"; pattern = '^F-[A-Z0-9-]+$' }
            scope = [ordered]@{ type = "string"; minLength = 1 }
            risk = [ordered]@{ enum = @("medium", "high", "critical") }
            review_state = [ordered]@{ enum = @("active", "researched_deferred", "owner_decision_required", "satisfied", "blocked") }
            earliest_review_point = [ordered]@{ type = "string"; minLength = 1 }
            latest_safe_point = [ordered]@{ type = "string"; minLength = 1 }
            activation_tasks = [ordered]@{ type = "array"; minItems = 1; uniqueItems = $true; items = [ordered]@{ type = "string"; pattern = '^[A-Z0-9]+(?:-[A-Z0-9]+)*$' } }
            evidence_trigger = [ordered]@{ type = "string"; minLength = 1 }
            review_depth = [ordered]@{ enum = @("bounded_primary_research", "competing_design_experiment", "formal_or_independent_evidence") }
            blocking_effect = [ordered]@{ type = "string"; minLength = 1 }
            owner_gate = [ordered]@{ const = "repository_owner" }
            source_ids = [ordered]@{ type = "array"; minItems = 1; uniqueItems = $true; items = [ordered]@{ type = "string"; pattern = '^S[0-9]{3}$' } }
            alternatives_to_compare = [ordered]@{ type = "array"; minItems = 2; uniqueItems = $true; items = [ordered]@{ type = "string"; minLength = 1 } }
            experiment_required = [ordered]@{ type = "boolean" }
            migration_and_rollback = [ordered]@{ type = "string"; minLength = 1 }
            notes = [ordered]@{ type = "string"; minLength = 1 }
        }
    }
    $innovationPolicy = [ordered]@{
        type = "object"
        additionalProperties = $false
        required = @("accepted_baselines_are_controls", "difficult_to_reverse_frontiers_require_first_principles_candidate", "search_stays_outside_trusted_kernel", "activation_rule")
        properties = [ordered]@{
            accepted_baselines_are_controls = [ordered]@{ const = $true }
            difficult_to_reverse_frontiers_require_first_principles_candidate = [ordered]@{ const = $true }
            search_stays_outside_trusted_kernel = [ordered]@{ const = $true }
            activation_rule = [ordered]@{ type = "string"; minLength = 1 }
        }
    }
    $schemas["design-review-ledger.schema.json"] = New-StrictSchema "anvl-design-review-ledger" @("schema", "policy", "innovation_policy", "reviewed_on", "decision_root", "sources", "decisions", "frontiers") ([ordered]@{
        schema = [ordered]@{ const = "anvl-design-review-ledger/$releaseVersion" }
        policy = [ordered]@{ const = "risk_tiered_machine_checked_triggers" }
        innovation_policy = $innovationPolicy
        reviewed_on = [ordered]@{ type = "string"; format = "date" }
        decision_root = [ordered]@{ const = "spec/decisions" }
        sources = [ordered]@{ type = "array"; minItems = 1; items = $designSource }
        decisions = [ordered]@{ type = "array"; minItems = 1; items = $designDecision }
        frontiers = [ordered]@{ type = "array"; minItems = 1; items = $designFrontier }
    })
    $schemas["capability.schema.json"] = New-StrictSchema "anvl-capability" @("schema", "name", "version", "effects", "authority") ([ordered]@{
        schema = [ordered]@{ const = "anvl-capability/$releaseVersion" }; name = $string; version = $string; effects = $stringArray; authority = $stringArray
    })
    $safeToken = [ordered]@{ type = "string"; pattern = '^[A-Za-z0-9_.:/-]{1,256}$' }
    $diagnosticCode = [ordered]@{ type = "string"; pattern = '^[A-Z][0-9]{4}$' }
    $ruleId = [ordered]@{ type = "string"; pattern = '^[A-Z]+(?:-[A-Z]+)*-[0-9]{3}$' }
    $diagnosticAuthority = [ordered]@{
        type = "object"; additionalProperties = $false
        required = @("specification_graph_hash", "rule_set_hash", "diagnostic_registry_hash", "schema_set_hash", "edition")
        properties = [ordered]@{
            specification_graph_hash = $hashString; rule_set_hash = $hashString
            diagnostic_registry_hash = $hashString; schema_set_hash = $hashString; edition = $safeToken
        }
    }
    $diagnosticCompletion = [ordered]@{
        type = "object"; additionalProperties = $false
        required = @("schema", "status", "reason", "minimality", "certificate_kind", "limit_name", "limit_value", "used", "omissions")
        properties = [ordered]@{
            schema = [ordered]@{ const = "anvl-semantic-completeness/2" }
            status = [ordered]@{ enum = @("complete", "approximate", "budget_limited") }
            reason = $safeToken
            minimality = [ordered]@{ enum = @("not_claimed", "locally_sufficient", "certified") }
            certificate_kind = [ordered]@{ oneOf = @([ordered]@{ type = "null" }, $safeToken) }
            limit_name = [ordered]@{ oneOf = @([ordered]@{ type = "null" }, $safeToken) }
            limit_value = [ordered]@{ oneOf = @([ordered]@{ type = "null" }, [ordered]@{ type = "integer"; minimum = 1 }) }
            used = [ordered]@{ oneOf = @([ordered]@{ type = "null" }, [ordered]@{ type = "integer"; minimum = 0 }) }
            omissions = [ordered]@{ type = "array"; uniqueItems = $true; items = $safeToken }
        }
    }
    $documentSnapshot = [ordered]@{
        type = "object"; additionalProperties = $false
        required = @("identity", "version", "content_hash", "byte_length")
        properties = [ordered]@{
            identity = $safeToken; version = [ordered]@{ type = "integer"; minimum = 0 }
            content_hash = $hashString; byte_length = [ordered]@{ type = "integer"; minimum = 0 }
        }
    }
    $byteSpan = [ordered]@{
        type = "object"; additionalProperties = $false; required = @("byte_start", "byte_end")
        properties = [ordered]@{ byte_start = [ordered]@{ type = "integer"; minimum = 0 }; byte_end = [ordered]@{ type = "integer"; minimum = 0 } }
    }
    $semanticAnchor = [ordered]@{
        type = "object"; additionalProperties = $false; required = @("kind", "digest", "ordinal")
        properties = [ordered]@{
            kind = [ordered]@{ enum = @("none", "syntax", "expression", "binder", "declaration", "symbol", "subject", "verified_operation") }
            digest = [ordered]@{ oneOf = @([ordered]@{ type = "null" }, $hashString) }
            ordinal = [ordered]@{ oneOf = @([ordered]@{ type = "null" }, [ordered]@{ type = "integer"; minimum = 0 }) }
        }
    }
    $primaryOrigin = [ordered]@{
        type = "object"; additionalProperties = $false; required = @("kind", "document", "span", "anchor")
        properties = [ordered]@{ kind = [ordered]@{ const = "primary" }; document = $safeToken; span = $byteSpan; anchor = $semanticAnchor }
    }
    $derivedOrigin = [ordered]@{
        type = "object"; additionalProperties = $false; required = @("kind", "rule_id", "inputs")
        properties = [ordered]@{
            kind = [ordered]@{ const = "derived" }; rule_id = $ruleId
            inputs = [ordered]@{ type = "array"; minItems = 1; uniqueItems = $true; items = [ordered]@{ type = "integer"; minimum = 0 } }
        }
    }
    $origin = [ordered]@{ oneOf = @($primaryOrigin, $derivedOrigin) }
    $factValue = [ordered]@{
        type = "object"; additionalProperties = $false
        required = @("kind", "boolean", "integer", "token", "digest", "origin", "resource", "limit", "used", "items")
        properties = [ordered]@{
            kind = [ordered]@{ enum = @("boolean", "integer", "stable_token", "diagnostic_code", "token_kind", "canonical_type", "effect_set", "access_mode", "place", "symbol", "subject", "origin", "variant_witness", "limit", "list") }
            boolean = [ordered]@{ oneOf = @([ordered]@{ type = "null" }, [ordered]@{ type = "boolean" }) }
            integer = [ordered]@{ oneOf = @([ordered]@{ type = "null" }, [ordered]@{ type = "integer" }) }
            token = [ordered]@{ oneOf = @([ordered]@{ type = "null" }, $string) }
            digest = [ordered]@{ oneOf = @([ordered]@{ type = "null" }, $hashString) }
            origin = [ordered]@{ oneOf = @([ordered]@{ type = "null" }, [ordered]@{ type = "integer"; minimum = 0 }) }
            resource = [ordered]@{ oneOf = @([ordered]@{ type = "null" }, $safeToken) }
            limit = [ordered]@{ oneOf = @([ordered]@{ type = "null" }, [ordered]@{ type = "integer"; minimum = 0 }) }
            used = [ordered]@{ oneOf = @([ordered]@{ type = "null" }, [ordered]@{ type = "integer"; minimum = 0 }) }
            items = [ordered]@{
                type = "array"
                items = [ordered]@{
                    type = "object"; additionalProperties = $false; required = @("kind", "token")
                    properties = [ordered]@{
                        kind = [ordered]@{ enum = @("stable_token", "diagnostic_code", "token_kind", "canonical_type", "access_mode", "place", "variant_witness") }
                        token = [ordered]@{ type = "string" }
                    }
                }
            }
        }
    }
    $fact = [ordered]@{
        type = "object"; additionalProperties = $false; required = @("kind", "value")
        properties = [ordered]@{
            kind = [ordered]@{ enum = @("complete", "parameter_ordinal", "causal_count", "expected_type", "actual_type", "expected_token", "found_token", "effect_excess", "access_mode", "place", "symbol", "subject", "related_origin", "variant_witness", "limit", "incident", "reason") }
            value = $factValue
        }
    }
    $message = [ordered]@{
        type = "object"; additionalProperties = $false; required = @("template_id", "arguments")
        properties = [ordered]@{ template_id = $safeToken; arguments = [ordered]@{ type = "array"; items = $factValue } }
    }
    $relatedOrigin = [ordered]@{
        type = "object"; additionalProperties = $false; required = @("role", "origin")
        properties = [ordered]@{ role = $safeToken; origin = [ordered]@{ type = "integer"; minimum = 0 } }
    }
    $diagnosticRecord = [ordered]@{
        type = "object"; additionalProperties = $false
        required = @("schema", "id", "code", "severity", "phase", "category", "rules", "primary_origin", "related", "facts", "causes", "explanation", "repair_ids", "message")
        properties = [ordered]@{
            schema = [ordered]@{ const = "anvl-diagnostic/1" }; id = $hashString; code = $diagnosticCode
            severity = [ordered]@{ enum = @("error", "warning", "information", "hint") }
            phase = [ordered]@{ enum = @("source", "lexer", "parser", "resolver", "type", "constant", "pattern", "ownership", "access", "effect", "contract", "semantic", "lowering", "verifier", "internal") }
            category = $safeToken; rules = [ordered]@{ type = "array"; minItems = 1; uniqueItems = $true; items = $ruleId }
            primary_origin = [ordered]@{ type = "integer"; minimum = 0 }; related = [ordered]@{ type = "array"; items = $relatedOrigin }
            facts = [ordered]@{ type = "array"; items = $fact }; causes = [ordered]@{ type = "array"; uniqueItems = $true; items = $hashString }
            explanation = $diagnosticCompletion; repair_ids = [ordered]@{ type = "array"; uniqueItems = $true; items = $hashString }; message = $message
        }
    }
    $schemas["diagnostic.schema.json"] = [ordered]@{
        '$schema' = "https://json-schema.org/draft/2020-12/schema"
        '$id' = "https://anvl.dev/schemas/anvl-diagnostic/1"
        title = "anvl-diagnostic"; type = $diagnosticRecord.type; additionalProperties = $false
        required = $diagnosticRecord.required; properties = $diagnosticRecord.properties
    }

    $replacement = [ordered]@{
        type = "object"; additionalProperties = $false
        required = @("kind", "document", "span", "original_hash", "replacement_utf8_hex")
        properties = [ordered]@{
            kind = [ordered]@{ const = "replace_bytes" }; document = $documentSnapshot; span = $byteSpan
            original_hash = $hashString; replacement_utf8_hex = [ordered]@{ type = "string"; pattern = '^(?:[0-9a-f]{2})*$' }
        }
    }
    $validationReceipt = [ordered]@{
        type = "object"; additionalProperties = $false
        required = @("id", "kind", "authority", "documents", "outcome", "completeness")
        properties = [ordered]@{
            id = $hashString; kind = $safeToken; authority = $diagnosticAuthority
            documents = [ordered]@{ type = "array"; minItems = 1; items = $documentSnapshot }
            outcome = [ordered]@{ enum = @("accepted", "rejected") }; completeness = $diagnosticCompletion
        }
    }
    $repairClaim = [ordered]@{
        type = "object"; additionalProperties = $false
        required = @("schema", "id", "key", "automation", "semantic_impact", "state", "authority", "target_origin", "operations", "required_validations", "receipts", "rank")
        properties = [ordered]@{
            schema = [ordered]@{ const = "anvl-repair-claim/1" }; id = $hashString; key = $safeToken
            automation = [ordered]@{ enum = @("machine_safe", "requires_choice", "unsafe") }
            semantic_impact = [ordered]@{ enum = @("preserving", "interface_change", "behavior_change", "authority_change") }
            state = [ordered]@{ enum = @("ready", "stale", "unvalidated", "unavailable") }; authority = $diagnosticAuthority
            target_origin = [ordered]@{ oneOf = @([ordered]@{ type = "null" }, [ordered]@{ type = "integer"; minimum = 0 }) }
            operations = [ordered]@{ type = "array"; minItems = 1; items = $replacement }
            required_validations = [ordered]@{ type = "array"; uniqueItems = $true; items = $safeToken }
            receipts = [ordered]@{ type = "array"; items = $validationReceipt }; rank = [ordered]@{ type = "integer"; minimum = 0 }
        }
    }
    $schemas["repair-claim.schema.json"] = [ordered]@{
        '$schema' = "https://json-schema.org/draft/2020-12/schema"
        '$id' = "https://anvl.dev/schemas/anvl-repair-claim/1"
        title = "anvl-repair-claim"; type = $repairClaim.type; additionalProperties = $false
        required = $repairClaim.required; properties = $repairClaim.properties
    }

    $reportCounter = [ordered]@{ type = "integer"; minimum = 0 }
    $reportLimits = [ordered]@{
        type = "object"; additionalProperties = $false
        required = @("documents", "diagnostics", "origins", "edges", "suppressions", "facts", "repairs", "operations", "validations", "message_arguments", "nesting_depth", "canonical_bytes", "projected_bytes")
        properties = [ordered]@{
            documents = [ordered]@{ type = "integer"; minimum = 1 }; diagnostics = [ordered]@{ type = "integer"; minimum = 1 }
            origins = [ordered]@{ type = "integer"; minimum = 1 }; edges = [ordered]@{ type = "integer"; minimum = 1 }
            suppressions = [ordered]@{ type = "integer"; minimum = 1 }; facts = [ordered]@{ type = "integer"; minimum = 1 }
            repairs = [ordered]@{ type = "integer"; minimum = 1 }; operations = [ordered]@{ type = "integer"; minimum = 1 }
            validations = [ordered]@{ type = "integer"; minimum = 1 }; message_arguments = [ordered]@{ type = "integer"; minimum = 1 }
            nesting_depth = [ordered]@{ type = "integer"; minimum = 1 }; canonical_bytes = [ordered]@{ type = "integer"; minimum = 1 }
            projected_bytes = [ordered]@{ type = "integer"; minimum = 1 }
        }
    }
    $workUsed = [ordered]@{
        type = "object"; additionalProperties = $false
        required = @("documents", "diagnostics", "origins", "edges", "suppressions", "facts", "repairs", "operations", "validations", "message_arguments", "maximum_nesting_depth", "canonical_bytes")
        properties = [ordered]@{
            documents = $reportCounter; diagnostics = $reportCounter; origins = $reportCounter; edges = $reportCounter
            suppressions = $reportCounter; facts = $reportCounter; repairs = $reportCounter; operations = $reportCounter
            validations = $reportCounter; message_arguments = $reportCounter; maximum_nesting_depth = $reportCounter; canonical_bytes = $reportCounter
        }
    }
    $analysisScope = [ordered]@{
        type = "object"; additionalProperties = $false; required = @("mode", "semantic_view", "phases", "roots")
        properties = [ordered]@{
            mode = [ordered]@{ enum = @("interactive", "build", "audit") }; semantic_view = [ordered]@{ enum = @("surface", "elaborated") }
            phases = [ordered]@{ type = "array"; minItems = 1; uniqueItems = $true; items = $safeToken }
            roots = [ordered]@{ type = "array"; minItems = 1; uniqueItems = $true; items = $safeToken }
        }
    }
    $suppressedCascade = [ordered]@{
        type = "object"; additionalProperties = $false; required = @("code", "origin", "cause_id")
        properties = [ordered]@{ code = $diagnosticCode; origin = [ordered]@{ type = "integer"; minimum = 0 }; cause_id = $hashString }
    }
    $diagnosticReport = [ordered]@{
        type = "object"; additionalProperties = $false
        required = @("schema", "id", "authority", "documents", "scope", "limits", "work_used", "completeness", "origins", "diagnostics", "suppressions", "repairs", "export_policy", "redactions")
        properties = [ordered]@{
            schema = [ordered]@{ const = "anvl-diagnostic-report/1" }; id = $hashString; authority = $diagnosticAuthority
            documents = [ordered]@{ type = "array"; minItems = 1; items = $documentSnapshot }; scope = $analysisScope
            limits = $reportLimits; work_used = $workUsed; completeness = $diagnosticCompletion
            origins = [ordered]@{ type = "array"; items = $origin }; diagnostics = [ordered]@{ type = "array"; items = $diagnosticRecord }
            suppressions = [ordered]@{ type = "array"; items = $suppressedCascade }; repairs = [ordered]@{ type = "array"; items = $repairClaim }
            export_policy = [ordered]@{ enum = @("canonical", "presentation", "redacted", "lsp", "sarif") }
            redactions = [ordered]@{ type = "array"; items = [ordered]@{ type = "object"; additionalProperties = $false; required = @("field", "reason", "replay_lost"); properties = [ordered]@{ field = $safeToken; reason = $safeToken; replay_lost = [ordered]@{ type = "boolean" } } } }
        }
    }
    $schemas["diagnostic-report.schema.json"] = [ordered]@{
        '$schema' = "https://json-schema.org/draft/2020-12/schema"
        '$id' = "https://anvl.dev/schemas/anvl-diagnostic-report/1"
        title = "anvl-diagnostic-report"; type = $diagnosticReport.type; additionalProperties = $false
        required = $diagnosticReport.required; properties = $diagnosticReport.properties
    }
    $semanticDigest = [ordered]@{
        type = "object"
        additionalProperties = $false
        required = @("schema", "domain", "algorithm", "digest")
        properties = [ordered]@{
            schema = [ordered]@{ const = "anvl-digest/1" }
            domain = [ordered]@{ enum = @("node-v1", "definition-v1", "recursive-component-v1", "definition-v2", "recursive-component-v2", "core0-source-interface-v1", "anvl-rule-set-v1", "anvl-semantic-configuration-v1", "agent-projection-v1") }
            algorithm = [ordered]@{ const = "sha256" }
            digest = [ordered]@{ type = "string"; pattern = '^[0-9a-f]{64}$' }
        }
    }
    $schemas["semantic-digest.schema.json"] = [ordered]@{
        '$schema' = "https://json-schema.org/draft/2020-12/schema"
        '$id' = "https://anvl.dev/schemas/anvl-semantic-digest/$releaseVersion"
        title = "anvl-semantic-digest"
        type = $semanticDigest.type
        additionalProperties = $semanticDigest.additionalProperties
        required = $semanticDigest.required
        properties = $semanticDigest.properties
    }

    $sourceProvenance = [ordered]@{
        type = "object"; additionalProperties = $false
        required = @("kind", "document", "document_version", "byte_start", "byte_end")
        properties = [ordered]@{
            kind = [ordered]@{ const = "source" }; document = $string
            document_version = [ordered]@{ type = "integer"; minimum = 0 }
            byte_start = [ordered]@{ type = "integer"; minimum = 0 }
            byte_end = [ordered]@{ type = "integer"; minimum = 0 }
        }
    }
    $derivedProvenance = [ordered]@{
        type = "object"; additionalProperties = $false
        required = @("kind", "rule_id", "operation", "inputs")
        properties = [ordered]@{
            kind = [ordered]@{ const = "derived" }
            rule_id = [ordered]@{ type = "string"; pattern = '^[A-Z]+(?:-[A-Z]+)*-[0-9]{3}$' }
            operation = $string
            inputs = [ordered]@{ type = "array"; uniqueItems = $true; items = [ordered]@{ type = "integer"; minimum = 0 } }
        }
    }
    $semanticProvenance = [ordered]@{ oneOf = @($sourceProvenance, $derivedProvenance) }
    $schemas["semantic-provenance.schema.json"] = [ordered]@{
        '$schema' = "https://json-schema.org/draft/2020-12/schema"
        '$id' = "https://anvl.dev/schemas/anvl-semantic-provenance/$releaseVersion"
        title = "anvl-semantic-provenance"
        oneOf = $semanticProvenance.oneOf
    }

    $schemas["semantic-completeness.schema.json"] = [ordered]@{
        '$schema' = "https://json-schema.org/draft/2020-12/schema"
        '$id' = "https://anvl.dev/schemas/anvl-semantic-completeness/2"
        title = "anvl-semantic-completeness"; type = $diagnosticCompletion.type; additionalProperties = $false
        required = $diagnosticCompletion.required; properties = $diagnosticCompletion.properties
    }

    $nonePayload = [ordered]@{
        type = "object"; additionalProperties = $false; required = @("kind")
        properties = [ordered]@{ kind = [ordered]@{ const = "none" } }
    }
    $textPayload = [ordered]@{
        type = "object"; additionalProperties = $false; required = @("kind", "value")
        properties = [ordered]@{ kind = [ordered]@{ const = "text" }; value = $string }
    }
    $booleanPayload = [ordered]@{
        type = "object"; additionalProperties = $false; required = @("kind", "value")
        properties = [ordered]@{ kind = [ordered]@{ const = "boolean" }; value = [ordered]@{ type = "boolean" } }
    }
    $integerPayload = [ordered]@{
        type = "object"; additionalProperties = $false; required = @("kind", "signed", "width", "target_width", "value")
        properties = [ordered]@{
            kind = [ordered]@{ const = "integer" }
            signed = [ordered]@{ type = "boolean" }
            width = [ordered]@{ enum = @(8, 16, 32, 64, 128) }
            target_width = [ordered]@{ oneOf = @([ordered]@{ type = "null" }, [ordered]@{ enum = @(32, 64) }) }
            value = [ordered]@{ type = "string"; pattern = '^(?:[0-9a-f]{2}|[0-9a-f]{4}|[0-9a-f]{8}|[0-9a-f]{16}|[0-9a-f]{32})$' }
        }
    }
    $floatPayload = [ordered]@{
        type = "object"; additionalProperties = $false; required = @("kind", "width", "bits")
        properties = [ordered]@{
            kind = [ordered]@{ const = "float" }
            width = [ordered]@{ enum = @(32, 64) }
            bits = [ordered]@{ type = "string"; pattern = '^(?:[0-9a-f]{8}|[0-9a-f]{16})$' }
        }
    }
    $characterPayload = [ordered]@{
        type = "object"; additionalProperties = $false; required = @("kind", "scalar")
        properties = [ordered]@{
            kind = [ordered]@{ const = "character" }
            scalar = [ordered]@{ type = "integer"; minimum = 0; maximum = 1114111; not = [ordered]@{ minimum = 55296; maximum = 57343 } }
        }
    }
    $resolvedSymbol = [ordered]@{ oneOf = @([ordered]@{ type = "null" }, [ordered]@{ type = "string"; pattern = '^s:sha256:[0-9a-f]{64}$' }) }
    $semanticNodeVariants = @()
    $nodeGroups = @(
        [ordered]@{ kinds = @("reference", "operator", "call", "copy", "move", "drop", "replacement_drop", "checked_arithmetic", "allocation_boundary"); payload = $textPayload },
        [ordered]@{ kinds = @("literal"); payload = [ordered]@{ oneOf = @($nonePayload, $textPayload, $booleanPayload, $integerPayload, $floatPayload, $characterPayload) } },
        [ordered]@{ kinds = @("tuple", "array", "array_repeat", "record", "variant", "field", "index", "if", "match", "loop", "while", "for", "block", "binding", "assignment", "return", "break", "continue", "checked_index", "propagate", "contract_check", "hole", "error"); payload = $nonePayload }
    )
    foreach ($group in $nodeGroups) {
        $semanticNodeVariants += [ordered]@{
            type = "object"; additionalProperties = $false
            required = @("kind", "type", "effects", "value_category", "access", "resolved_symbol", "properties", "children", "provenance", "content_hash")
            properties = [ordered]@{
                kind = [ordered]@{ enum = $group.kinds }
                type = [ordered]@{ type = "array" }
                effects = [ordered]@{ type = "array"; uniqueItems = $true; items = [ordered]@{ enum = @("alloc", "io", "panic") } }
                value_category = [ordered]@{ enum = @("value", "place", "never") }
                access = [ordered]@{ enum = @("none", "read", "inout", "take", "initialize", "assign", "release") }
                resolved_symbol = $resolvedSymbol
                properties = $group.payload
                children = [ordered]@{ type = "array"; items = [ordered]@{ type = "integer"; minimum = 0 } }
                provenance = [ordered]@{ type = "integer"; minimum = 0 }
                content_hash = $semanticDigest
            }
        }
    }
    $semanticNode = [ordered]@{ oneOf = $semanticNodeVariants }
    $schemas["semantic-node.schema.json"] = [ordered]@{
        '$schema' = "https://json-schema.org/draft/2020-12/schema"
        '$id' = "https://anvl.dev/schemas/anvl-semantic-node/$releaseVersion"
        title = "anvl-semantic-node"
        oneOf = $semanticNode.oneOf
    }

    $semanticDefinition = [ordered]@{
        type = "object"; additionalProperties = $false
        required = @("symbol", "subject", "component", "ordinal")
        properties = [ordered]@{
            symbol = [ordered]@{ type = "string"; pattern = '^s:sha256:[0-9a-f]{64}$' }
            subject = [ordered]@{ allOf = @($semanticDigest, [ordered]@{ properties = [ordered]@{ domain = [ordered]@{ const = "definition-v2" } } }) }
            component = [ordered]@{ allOf = @($semanticDigest, [ordered]@{ properties = [ordered]@{ domain = [ordered]@{ const = "recursive-component-v2" } } }) }
            ordinal = [ordered]@{ type = "integer"; minimum = 0 }
        }
    }
    $completenessObject = [ordered]@{
        type = "object"; additionalProperties = $false; required = @("schema", "level", "complete")
        properties = [ordered]@{
            schema = [ordered]@{ const = "anvl-semantic-completeness/1" }
            level = [ordered]@{ enum = @("surface", "elaborated") }
            complete = [ordered]@{ type = "boolean" }
        }
    }
    $schemas["semantic-graph.schema.json"] = New-StrictSchema "anvl-semantic-graph" @("schema", "edition", "semantic_schema", "level", "completeness", "rule_set", "semantic_configuration", "provenance", "nodes", "definitions") ([ordered]@{
        schema = [ordered]@{ const = "anvl-semantic-graph/1" }
        edition = $string; semantic_schema = $string
        level = [ordered]@{ enum = @("surface", "elaborated") }
        completeness = $completenessObject
        rule_set = $semanticDigest; semantic_configuration = $semanticDigest
        provenance = [ordered]@{ type = "array"; items = $semanticProvenance }
        nodes = [ordered]@{ type = "array"; items = $semanticNode }
        definitions = [ordered]@{ type = "array"; items = $semanticDefinition }
    })

    $schemas["runtime-model.schema.json"] = New-StrictSchema "anvl-runtime-model" @("schema", "executable_graph", "interpreter", "runtime_values", "panic_payloads", "allocation", "host", "limits", "arithmetic_nan", "completed_outcomes", "incomplete", "invalid_input_is_not_outcome", "transport_status") ([ordered]@{
        schema = [ordered]@{ const = "anvl-runtime-model/0.2" }
        executable_graph = [ordered]@{ type = "object" }
        interpreter = [ordered]@{ type = "object" }
        runtime_values = $stringArray
        panic_payloads = $stringArray
        allocation = [ordered]@{ type = "object" }
        host = [ordered]@{ type = "object" }
        limits = $stringArray
        arithmetic_nan = [ordered]@{ type = "object" }
        completed_outcomes = $stringArray
        incomplete = $string
        invalid_input_is_not_outcome = [ordered]@{ const = $true }
        transport_status = [ordered]@{ const = "internal_inspection_and_conformance_not_m1e_wire_protocol" }
    })

    $execRoleSets = [ordered]@{
        literal = @("value")
        local_read = @("binder")
        local_write = @("binder", "value")
        block = @("statements", "tail")
        let = @("binder", "initializer", "body", "affine")
        binary = @("operator", "left", "right")
        unary = @("operator", "operand")
        short_circuit = @("operator", "left", "right")
        if = @("condition", "then", "else")
        loop = @("body")
        while = @("condition", "body")
        break = @("value")
        continue = @()
        return = @("value")
        call = @("definition", "arguments")
        construct_record = @("definition", "field_count", "fields_in_evaluation_order")
        project_field = @("base", "field_ordinal")
        construct_variant = @("definition", "variant_ordinal", "payload")
        match = @("scrutinee", "arms")
        tuple = @("elements")
        array = @("elements")
        array_repeat = @("seed", "length")
        index = @("base", "index")
        propagate = @("family", "operand")
        contract_check = @("phase", "ordinal", "proof_status", "condition")
        assert = @("condition")
        allocation = @("operation", "arguments")
        copy = @("operand")
        move = @("binder")
        drop = @("binder")
        replace_drop = @("binder", "value")
        host_call = @("capability", "operation", "arguments")
        panic = @("payload")
        panic_explicit = @("message")
    }
    $execOperationVariants = @()
    foreach ($operationName in $execRoleSets.Keys) {
        $properties = [ordered]@{ kind = [ordered]@{ const = $operationName } }
        foreach ($role in $execRoleSets[$operationName]) { $properties[$role] = @{} }
        $execOperationVariants += [ordered]@{
            type = "object"
            additionalProperties = $false
            required = @("kind") + @($execRoleSets[$operationName])
            properties = $properties
        }
    }
    $execNodeSubject = [ordered]@{
        type = "object"; additionalProperties = $false; required = @("owner", "structural_ordinal")
        properties = [ordered]@{ owner = $semanticDigest; structural_ordinal = [ordered]@{ type = "integer"; minimum = 0 } }
    }
    $execBinder = [ordered]@{
        type = "object"; additionalProperties = $false; required = @("owner", "scope_ordinal", "binder_ordinal")
        properties = [ordered]@{
            owner = $semanticDigest
            scope_ordinal = [ordered]@{ type = "integer"; minimum = 0 }
            binder_ordinal = [ordered]@{ type = "integer"; minimum = 0 }
        }
    }
    $execNode = [ordered]@{
        type = "object"; additionalProperties = $false
        required = @("subject", "canonical_type", "effects", "value_category", "access", "provenance", "operation")
        properties = [ordered]@{
            subject = $execNodeSubject
            canonical_type = [ordered]@{ type = "array" }
            effects = [ordered]@{ type = "array"; uniqueItems = $true; items = [ordered]@{ enum = @("alloc", "io", "panic") } }
            value_category = [ordered]@{ enum = @("value", "place", "never") }
            access = [ordered]@{ enum = @("none", "read", "inout", "take", "initialize", "assign", "release") }
            provenance = [ordered]@{ oneOf = @([ordered]@{ type = "null" }, [ordered]@{ type = "integer"; minimum = 0 }) }
            operation = [ordered]@{ oneOf = $execOperationVariants }
        }
    }
    $execDefinition = [ordered]@{
        type = "object"; additionalProperties = $false; required = @("subject", "parameters", "body", "requires", "ensures", "result_binder")
        properties = [ordered]@{
            subject = $semanticDigest
            parameters = [ordered]@{
                type = "array"
                items = [ordered]@{
                    type = "object"; additionalProperties = $false; required = @("binder", "mode")
                    properties = [ordered]@{
                        binder = $execBinder
                        mode = [ordered]@{ enum = @("read", "inout", "take") }
                    }
                }
            }
            body = [ordered]@{ type = "integer"; minimum = 0 }
            requires = [ordered]@{ type = "array"; items = [ordered]@{ type = "integer"; minimum = 0 } }
            ensures = [ordered]@{ type = "array"; items = [ordered]@{ type = "integer"; minimum = 0 } }
            result_binder = [ordered]@{ oneOf = @([ordered]@{ type = "null" }, $execBinder) }
        }
    }
    $runtimeNominals = [ordered]@{
        oneOf = @(
            [ordered]@{ type = "null" },
            [ordered]@{
                type = "object"; additionalProperties = $false; required = @("result", "alloc_error")
                properties = [ordered]@{ result = $semanticDigest; alloc_error = $semanticDigest }
            }
        )
    }
    $schemas["executable-semantic-graph.schema.json"] = New-StrictSchema "anvl-executable-semantic-graph" @("schema", "nodes", "definitions", "entry", "runtime_nominals", "target_pointer_width") ([ordered]@{
        schema = [ordered]@{ const = "anvl-tsg-exec/0.3" }
        nodes = [ordered]@{ type = "array"; items = $execNode }
        definitions = [ordered]@{ type = "array"; minItems = 1; items = $execDefinition }
        entry = [ordered]@{ type = "integer"; minimum = 0 }
        runtime_nominals = $runtimeNominals
        target_pointer_width = [ordered]@{ enum = @(32, 64) }
    })

    $runtimeValueRoleSets = [ordered]@{
        unit = @()
        bool = @("value")
        unicode_scalar = @("value")
        signed_integer = @("width", "target_width", "value")
        unsigned_integer = @("width", "target_width", "value")
        float = @("width", "bits")
        text = @("utf8")
        tuple = @("elements")
        array = @("elements")
        record = @("definition", "fields")
        variant = @("definition", "variant_ordinal", "payload")
        logical_box = @("allocation_ordinal", "value")
    }
    $runtimeValueVariants = @()
    foreach ($valueKind in $runtimeValueRoleSets.Keys) {
        $properties = [ordered]@{ kind = [ordered]@{ const = $valueKind } }
        foreach ($role in $runtimeValueRoleSets[$valueKind]) { $properties[$role] = @{} }
        $runtimeValueVariants += [ordered]@{
            type = "object"; additionalProperties = $false
            required = @("kind") + @($runtimeValueRoleSets[$valueKind])
            properties = $properties
        }
    }
    $schemas["runtime-value.schema.json"] = [ordered]@{
        '$schema' = "https://json-schema.org/draft/2020-12/schema"
        '$id' = "https://anvl.dev/schemas/anvl-runtime-value/$releaseVersion"
        title = "anvl-runtime-value"
        oneOf = $runtimeValueVariants
    }
    $schemas["runtime-observation.schema.json"] = New-StrictSchema "anvl-runtime-observation" @("schema", "status", "outcome", "limit", "invalid", "host_events", "inout_outputs", "allocation_events", "audit") ([ordered]@{
        schema = [ordered]@{ const = "anvl-runtime-observation/0.2" }
        status = [ordered]@{ enum = @("completed", "incomplete", "invalid") }
        outcome = [ordered]@{ oneOf = @([ordered]@{ type = "null" }, [ordered]@{ type = "object"; additionalProperties = $false; required = @("kind", "value"); properties = [ordered]@{ kind = [ordered]@{ enum = @("return", "panic", "resource_abort") }; value = @{} } }) }
        limit = [ordered]@{ oneOf = @([ordered]@{ type = "null" }, $string) }
        invalid = [ordered]@{ oneOf = @([ordered]@{ type = "null" }, $string) }
        host_events = [ordered]@{ type = "array"; items = [ordered]@{ type = "object" } }
        inout_outputs = [ordered]@{ type = "array"; items = [ordered]@{ oneOf = $runtimeValueVariants } }
        allocation_events = [ordered]@{ type = "array"; items = [ordered]@{ type = "object" } }
        audit = [ordered]@{ type = "object" }
    })

    $semanticInterfaceEntry = [ordered]@{
        type = "object"; additionalProperties = $false
        required = @("public_name", "target_symbol", "declaration_kind", "generic_arity", "canonical_type", "public_shape", "constant_value", "contracts")
        properties = [ordered]@{
            public_name = $string
            target_symbol = [ordered]@{ type = "string"; pattern = '^s:sha256:[0-9a-f]{64}$' }
            declaration_kind = [ordered]@{ enum = @("struct", "enum", "type", "const", "fn") }
            generic_arity = [ordered]@{ type = "integer"; minimum = 0 }
            canonical_type = [ordered]@{ type = "array" }
            public_shape = [ordered]@{ type = "string" }
            constant_value = [ordered]@{ type = "string" }
            contracts = [ordered]@{ type = "array"; items = [ordered]@{ type = "string" } }
        }
    }
    $schemas["semantic-interface.schema.json"] = New-StrictSchema "anvl-semantic-interface" @("schema", "class", "entries", "fingerprint") ([ordered]@{
        schema = [ordered]@{ const = "anvl-semantic-interface/1" }
        class = [ordered]@{ const = "core0-source-interface-v1" }
        entries = [ordered]@{ type = "array"; items = $semanticInterfaceEntry }
        fingerprint = $semanticDigest
    })
    $schemas["patch-envelope.schema.json"] = New-StrictSchema "anvl-patch-envelope" @("schema", "document", "base_version", "specification_graph_hash", "rule_set_hash", "semantic_configuration_hash", "operations") ([ordered]@{
        schema = [ordered]@{ const = "anvl-patch/$releaseVersion" }; document = $string; base_version = [ordered]@{ type = "integer"; minimum = 0 }; specification_graph_hash = $hashString; rule_set_hash = $hashString; semantic_configuration_hash = $hashString
        operations = [ordered]@{ type = "array"; items = [ordered]@{ type = "object" }; minItems = 1 }
    })
    $schemas["package.schema.json"] = New-StrictSchema "anvl-package" @("schema", "name", "publisher", "source_revision", "content_hash", "edition", "profile", "specification_graph_hash", "rule_set_hash", "capabilities") ([ordered]@{
        schema = [ordered]@{ const = "anvl-package/$releaseVersion" }; name = $string; publisher = $string; source_revision = $string; content_hash = $hashString; edition = $string; profile = $string; specification_graph_hash = $hashString; rule_set_hash = $hashString; capabilities = $stringArray
    })
    $schemas["executable-manifest.schema.json"] = New-StrictSchema "anvl-executable-manifest" @("schema", "edition", "profile", "capabilities", "target_descriptor_hash", "backend", "assurance_policy", "semantic_configuration_hash", "compiler_version", "dependency_lock_hash") ([ordered]@{
        schema = [ordered]@{ const = "anvl-executable-manifest/$releaseVersion" }; edition = $string; profile = $string; capabilities = $stringArray; target_descriptor_hash = $hashString; backend = $string; assurance_policy = $stringArray; semantic_configuration_hash = $hashString; compiler_version = $string; dependency_lock_hash = $hashString
    })

    # Decision 0045: build explicit successors without changing the published 0.4.1 schemas.
    function Update-SessionSchema([object]$Node) {
        if ($Node -is [System.Collections.IDictionary]) {
            foreach ($key in @($Node.Keys)) { Update-SessionSchema $Node[$key] }
            if ($Node.Contains('properties')) {
                $properties = $Node['properties']
                if ($properties.Contains('max_header_bytes') -and $properties.Contains('max_diagnostics')) {
                    foreach ($name in @('max_retained_cancellations', 'max_applied_transactions')) {
                        $properties[$name] = [ordered]@{ type = 'integer'; minimum = 1 }
                        $Node['required'] = @($Node['required']) + @($name)
                    }
                }
                if ($properties.Contains('protocol_version')) { $properties['protocol_version']['const'] = '0.4.2' }
                if ($properties.Contains('method_version') -and $properties['method_version'].Contains('const')) {
                    $properties['method_version']['const'] = '2'
                }
            }
            if ($Node.Contains('const')) {
                $replacements = @{
                    'anvl-protocol-payloads/1' = 'anvl-protocol-payloads/2'
                    'anvl-transaction-proposal/2' = 'anvl-transaction-proposal/3'
                    'anvl-protocol-response/1' = 'anvl-protocol-response/2'
                    'anvl-initialize-result/1' = 'anvl-initialize-result/2'
                    'anvl-patch-propose-result/1' = 'anvl-patch-propose-result/2'
                    'anvl-patch-validate-result/1' = 'anvl-patch-validate-result/2'
                    'anvl-patch-approval-check-result/1' = 'anvl-patch-approval-check-result/2'
                    'anvl-patch-apply-result/1' = 'anvl-patch-apply-result/2'
                    'anvl-patch-replay-result/1' = 'anvl-patch-replay-result/2'
                }
                if ($Node['const'] -is [string] -and $replacements.ContainsKey($Node['const'])) {
                    $Node['const'] = $replacements[$Node['const']]
                }
            }
        } elseif ($Node -is [System.Collections.IEnumerable] -and $Node -isnot [string]) {
            foreach ($item in $Node) { Update-SessionSchema $item }
        }
    }
    foreach ($successor in @(
        @('protocol-limits.schema.json', 'protocol-limits-v2.schema.json', 'anvl-protocol-limits/2'),
        @('protocol-context.schema.json', 'protocol-context-0.4.2.schema.json', 'anvl-protocol-context/0.4.2'),
        @('transaction-proposal-v2.schema.json', 'transaction-proposal-v3.schema.json', 'anvl-transaction-proposal/3'),
        @('protocol-payloads.schema.json', 'protocol-payloads-v2.schema.json', 'anvl-protocol-payloads/2')
    )) {
        $copy = $schemas[$successor[0]] | ConvertTo-Json -Depth 100 | ConvertFrom-Json -AsHashtable
        Update-SessionSchema $copy
        $copy['$id'] = "https://anvl.dev/schemas/$($successor[2])"
        $schemas[$successor[1]] = $copy
    }

    $currentMethods = $protocolMethodRows | ConvertTo-Json -Depth 100 | ConvertFrom-Json -AsHashtable
    foreach ($method in $currentMethods) {
        $method['method_version'] = if ($method['name'].StartsWith('anvl/document/')) { '1' } else { '2' }
        foreach ($field in @('request_schema', 'result_schema')) {
            $method[$field] = $method[$field].Replace('protocol-payloads.schema.json', 'protocol-payloads-v2.schema.json')
        }
    }
    Add-Json 'protocol-methods-v2.json' ([ordered]@{
        schema = 'anvl-protocol-methods/0.4.2'; protocol_version = '0.4.2'
        transport = 'JSON-RPC 2.0'; baseline = 'transport-neutral kernel with LSP 3.18 stdio facade'
        status = 'implemented_m1e_003_verified_transactions'; payload_schema_gate = 'satisfied_M1E-003'
        methods = $currentMethods
    })
    $currentMethodSchema = $schemas['protocol-methods.schema.json'] | ConvertTo-Json -Depth 100 | ConvertFrom-Json -AsHashtable
    $currentMethodSchema['$id'] = 'https://anvl.dev/schemas/anvl-protocol-methods/0.4.2'
    $currentMethodSchema.properties.schema.const = 'anvl-protocol-methods/0.4.2'
    $currentMethodSchema.properties.protocol_version.const = '0.4.2'
    foreach ($field in @('request_schema', 'result_schema')) {
        $currentMethodSchema.properties.methods.items.properties[$field].pattern = '^protocol-payloads-v2\.schema\.json#/\$defs/[a-z][a-z0-9_]*$'
    }
    $schemas['protocol-methods-v2.schema.json'] = $currentMethodSchema

    foreach ($schemaFile in $schemas.Keys) {
        Add-Json "schemas/$schemaFile" $schemas[$schemaFile]
    }

    $assetEntries = @($written | Sort-Object | ForEach-Object {
        $physicalPath = Join-Path $OutputRoot $_
        [pscustomobject][ordered]@{
            path = "spec/$($_)"
            sha256 = Get-Sha256 $physicalPath
            kind = if ($_ -like "unicode/*") { "data" } elseif ($_ -like "schemas/*") { "schema" } elseif ($_ -like "grammar/*") { "grammar" } else { "registry" }
        }
    })
    $assetEntries += @($decisionFiles | ForEach-Object {
        [pscustomobject][ordered]@{
            path = "spec/decisions/$($_.Name)"
            sha256 = Get-Sha256 $_.FullName
            kind = "decision"
        }
    })
    $assetEntries = @($assetEntries | Sort-Object path)
    $schemaIds = @($schemas.Values | ForEach-Object { $_['$id'] } | Sort-Object)
    $graph = [ordered]@{
        schema = "anvl-spec-graph/$releaseVersion"
        specification_version = $releaseVersion
        core_source_semantics = $coreVersion
        edition = $edition
        release_date = "2026-07-27"
        status = "development_candidate_authority_bootstrap"
        migration = [ordered]@{
            source_guide_version = "0.4"
            unavailable_declared_graph_hash = "sha256:f08de8b97907171748060d89c46181658d6d8f109fcb81325ae1c6b89158163d"
            decision = "spec/decisions/0001-authority-bootstrap.md"
            semantics_changed = $false
        }
        generation = [ordered]@{
            tool = "tools/specgen.ps1"
            tool_hash = Get-Sha256 $generatorPath
            serializer = "anvl-canonical-json/1"
            source_rendering = "anvl_unified_development_guide_v0_4.md"
            source_rendering_hash = Get-Sha256 $guidePath
            decision_hash = Get-Sha256 $decisionPath
        }
        rule_set_hash = Get-Sha256 (Join-Path $OutputRoot "rules.json")
        semantic_configuration_hash = Get-Sha256 (Join-Path $OutputRoot "semantic-config.json")
        rule_count = $rules.Count
        obligation_count = $obligations.Count
        diagnostic_count = $diagnostics.Count
        schema_ids = $schemaIds
        normative_assets = $assetEntries
        known_limits = @(
            "The v0.4 guide is a mechanically checked migration rendering; full graph-to-guide regeneration is not yet implemented.",
            "Specification obligations are implementation-neutral; implementation claims and executable cases are tracked separately under conformance/.",
            "M1E-002 fixes the exact-snapshot local LSP facade; M1E-003 enables bounded slicing, explanation, typed-hole completion, and verified propose, validate, external-approval-check, one-document in-memory apply, and replay stages.",
            "Version-1 transaction records remain readable but non-applicable; M1E-003 live changes use separately versioned node-anchored records, while disk, multi-document, durable, remote, cryptographic-identity, and external-effect application remain deferred.",
            "M1C-002 fixes AllocError constructors and internal executable/runtime observation schemas. These inspection schemas do not publish an M1E wire protocol, ABI, package, cache, or live-host adapter contract."
        )
    }
    Write-Json (Join-Path $OutputRoot "spec-graph.json") $graph

    $checksumFiles = @($written | ForEach-Object { "spec/$($_)" }) + @("spec/spec-graph.json")
    $checksumLines = @($checksumFiles | Sort-Object | ForEach-Object {
        $relativeToSpec = $_.Substring(5)
        $hash = Get-Sha256 (Join-Path $OutputRoot $relativeToSpec)
        "$($hash.Substring(7))  $_"
    })
    Write-Utf8 (Join-Path $OutputRoot "checksums.sha256") ($checksumLines -join "`n")

    [pscustomobject]@{
        Files = @($written) + @("spec-graph.json", "checksums.sha256")
        RuleCount = $rules.Count
        ObligationCount = $obligations.Count
        DiagnosticCount = $diagnostics.Count
        GraphHash = Get-Sha256 (Join-Path $OutputRoot "spec-graph.json")
    }
}

function Compare-Bundle([string]$ExpectedRoot, [string]$ActualRoot, [string[]]$Files) {
    foreach ($file in $Files) {
        $expected = Join-Path $ExpectedRoot $file
        $actual = Join-Path $ActualRoot $file
        if (-not (Test-Path -LiteralPath $actual -PathType Leaf)) {
            throw "Missing generated authority asset: spec/$file"
        }
        if ((Get-Sha256 $expected) -ne (Get-Sha256 $actual)) {
            throw "Authority asset is stale or modified: spec/$file"
        }
    }

    $decisionPaths = @($decisionFiles | ForEach-Object { "decisions/$($_.Name)" })
    $allowedFiles = [string[]]@($Files + $decisionPaths)
    [Array]::Sort($allowedFiles, [StringComparer]::Ordinal)
    $actualFiles = [string[]]@(Get-ChildItem -Recurse -File -LiteralPath $ActualRoot | ForEach-Object {
        [IO.Path]::GetRelativePath($ActualRoot, $_.FullName).Replace("\", "/")
    })
    [Array]::Sort($actualFiles, [StringComparer]::Ordinal)
    $unexpectedFiles = @(Compare-Object $allowedFiles $actualFiles | Where-Object SideIndicator -eq "=>")
    if ($unexpectedFiles.Count -ne 0) {
        throw "Unmanaged file in spec/: $($unexpectedFiles.InputObject -join ', ')"
    }
}

if ($Verify) {
    $temporary = Join-Path ([IO.Path]::GetTempPath()) "anvl-spec-$([Guid]::NewGuid().ToString('N'))"
    $temporarySpec = Join-Path $temporary "spec"
    try {
        $result = Build-Bundle $temporarySpec
        $actualSpec = Join-Path $repoRoot "spec"
        Compare-Bundle $temporarySpec $actualSpec $result.Files
        $schemaChecks = @(
            @("spec-graph.json", "schemas/spec-graph.schema.json"),
            @("rules.json", "schemas/rule-registry.schema.json"),
            @("rule-obligations.json", "schemas/obligation-registry.schema.json"),
            @("rule-coverage.json", "schemas/rule-coverage.schema.json"),
            @("conversation-traceability.json", "schemas/conversation-traceability.schema.json"),
            @("protocol-methods.json", "schemas/protocol-methods.schema.json"),
            @("semantic-transaction-model.json", "schemas/semantic-transaction-model.schema.json")
        )
        foreach ($check in $schemaChecks) {
            if (-not (Test-Json -LiteralPath (Join-Path $actualSpec $check[0]) -SchemaFile (Join-Path $actualSpec $check[1]))) {
                throw "Schema validation failed: spec/$($check[0])"
            }
        }
        foreach ($jsonFile in Get-ChildItem -Recurse -LiteralPath $actualSpec -Filter "*.json") {
            if (-not (Test-Json -LiteralPath $jsonFile.FullName)) {
                throw "Invalid JSON: $($jsonFile.FullName)"
            }
        }
        Write-Host "Authority v$releaseVersion verified: $($result.RuleCount) rules, $($result.ObligationCount) obligations, $($result.DiagnosticCount) diagnostics, graph $($result.GraphHash)."
    }
    finally {
        if (Test-Path -LiteralPath $temporary) {
            [IO.Directory]::Delete($temporary, $true)
        }
    }
    exit 0
}

$result = Build-Bundle (Join-Path $repoRoot "spec")
Write-Host "Generated authority v${releaseVersion}: $($result.RuleCount) rules, $($result.ObligationCount) obligations, $($result.DiagnosticCount) diagnostics, graph $($result.GraphHash)."
