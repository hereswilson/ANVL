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
$coreVersion = "0.3.1"
$edition = "core0-2026"

function Write-Utf8([string]$Path, [string]$Content) {
    $directory = Split-Path -Parent $Path
    $null = New-Item -ItemType Directory -Force -Path $directory
    $normalized = $Content.Replace("`r`n", "`n").TrimEnd("`r", "`n") + "`n"
    [IO.File]::WriteAllText($Path, $normalized, [Text.UTF8Encoding]::new($false))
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
        '^(DIA|PRO|AGT|PAT)$' { "agent_protocol"; break }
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

function Get-Milestone([string]$Domain) {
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
            milestone = Get-Milestone $_.domain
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

    $keywords = @("module", "use", "as", "pub", "struct", "enum", "type", "const", "fn", "let", "var", "read", "inout", "take", "if", "else", "match", "loop", "while", "break", "continue", "return", "requires", "ensures", "assert", "panic", "true", "false")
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
        shift_count_out_of_range = [ordered]@{ left_family = "integer"; count_operand = 1; condition = "count_not_less_than_left_bit_width"; panic = "InvalidShift" }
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
        [ordered]@{ symbols = @("<<", ">>"); operands = @([ordered]@{ family = "integer" }, [ordered]@{ exact = "usize" }); result = [ordered]@{ same_type_as = 0 }; evaluation = "left_to_right"; failures = @("shift_count_out_of_range"); const_eligible = $true },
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
        }
        runtime_numeric_semantics = $true
        deterministic = $true
        host_effects = $false
    })

    Add-Json "resource-model.json" ([ordered]@{
        schema = "anvl-resource-model/$releaseVersion"
        effects = @("io", "alloc", "panic")
        infallible_allocation = [ordered]@{
            operations = @("box", "text::clone", "text::concat")
            effects = @("alloc")
            exhaustion = "ResourceAbort::OutOfMemory"
            ordinary_observable_behavior = $false
            unwinding_guaranteed = $false
        }
        fallible_allocation = [ordered]@{
            operations = @("try_box", "text::try_clone", "text::try_concat")
            effects = @("alloc")
            result_error = "AllocError"
            ordinary_observable_behavior = $true
        }
        assurance_policy = "bounded or recoverable profiles prohibit infallible allocation or require an explicit allocator/budget capability"
    })

    Add-Json "prelude.json" ([ordered]@{
        schema = "anvl-prelude/$releaseVersion"
        primitive_types = @("unit", "bool", "i8", "i16", "i32", "i64", "i128", "u8", "u16", "u32", "u64", "u128", "usize", "f32", "f64", "char", "text", "never")
        nominal_types = @(
            [ordered]@{ name = "Option"; parameters = @("T"); definition = "enum Option<T> { Some(T), None }"; copy = "iff T is Copy" },
            [ordered]@{ name = "Result"; parameters = @("T", "E"); definition = "enum Result<T,E> { Ok(T), Err(E) }"; copy = "iff T and E are Copy" },
            [ordered]@{ name = "Box"; parameters = @("T"); definition = "unique affine indirection"; copy = "never" }
        )
        unresolved_machine_contracts = @(
            [ordered]@{ name = "AllocError"; fixed_behavior = "fallible allocation returns this error type"; missing = "exact source declaration and constructors" },
            [ordered]@{ name = "PanicInfo"; fixed_behavior = "panic exposes a structured record at the host boundary"; missing = "exact record schema and field set" }
        )
        functions = @(
            [ordered]@{ name = "box"; status = "exact"; signature = "fn(take T) -> Box<T> !{alloc}"; resource_abort = $true },
            [ordered]@{ name = "try_box"; status = "exact"; signature = "fn(take T) -> Result<Box<T>,AllocError> !{alloc}"; resource_abort = $false },
            [ordered]@{ name = "unbox"; status = "exact"; signature = "fn(take Box<T>) -> T !{}"; resource_abort = $false },
            [ordered]@{ name = "assert"; status = "exact"; signature = "fn(bool) -> unit !{panic}"; panic = "AssertionFailed" },
            [ordered]@{ name = "panic"; status = "exact"; signature = "fn(text) -> never !{panic}" },
            [ordered]@{ name = "text::clone"; status = "requires_spec_patch"; contract = "carries alloc and may ResourceAbort; exact parameter modes are not fixed by the guide" },
            [ordered]@{ name = "text::try_clone"; status = "requires_spec_patch"; contract = "returns Result<text,AllocError>; exact parameter modes are not fixed by the guide" },
            [ordered]@{ name = "text::concat"; status = "requires_spec_patch"; contract = "carries alloc and may ResourceAbort; exact parameter modes are not fixed by the guide" },
            [ordered]@{ name = "text::try_concat"; status = "requires_spec_patch"; contract = "returns Result<text,AllocError>; exact parameter modes are not fixed by the guide" },
            [ordered]@{ name = "text::byte_len"; status = "requires_spec_patch"; contract = "pure length query; exact parameter modes are not fixed by the guide" },
            [ordered]@{ name = "text::scalar_count"; status = "requires_spec_patch"; contract = "pure scalar-count query; exact parameter modes are not fixed by the guide" },
            [ordered]@{ name = "text::scalar_at"; status = "exact"; signature = "fn(read text, usize) -> Option<char> !{}" }
        )
    })

    Add-Json "semantic-config.json" ([ordered]@{
        schema = "anvl-semantic-config/$releaseVersion"
        edition = $edition
        core_source_semantics = $coreVersion
        evaluation_order = "strict-left-to-right-once"
        integer_arithmetic = "checked"
        floating_point = "IEEE-754-strict"
        truthiness = $false
        implicit_conversions = $false
        general_subtyping = $false
        effects = @("io", "alloc", "panic")
        panic = "unwinds Core-0 affine values to host boundary"
        infallible_resource_exhaustion = "host ResourceAbort outside ordinary semantic equivalence"
        concurrency = "absent"
        unsafe = "absent"
    })

    Add-Json "protocol-methods.json" ([ordered]@{
        schema = "anvl-protocol-methods/$releaseVersion"
        transport = "JSON-RPC 2.0"
        baseline = "LSP 3.18 compatible transport style"
        methods = @("anvl/initialize", "anvl/document/open", "anvl/document/change", "anvl/parse", "anvl/analyze", "anvl/slice", "anvl/explain", "anvl/hole/complete", "anvl/patch/validate", "anvl/patch/apply", "anvl/cost")
    })

    $string = [ordered]@{ type = "string" }
    $hashString = [ordered]@{ type = "string"; pattern = '^sha256:[0-9a-f]{64}$' }
    $stringArray = [ordered]@{ type = "array"; items = [ordered]@{ type = "string" } }
    $schemas = [ordered]@{}

    $schemas["spec-graph.schema.json"] = New-StrictSchema "anvl-spec-graph" @("schema", "specification_version", "core_source_semantics", "edition", "release_date", "status", "migration", "generation", "rule_set_hash", "semantic_configuration_hash", "rule_count", "obligation_count", "diagnostic_count", "schema_ids", "normative_assets", "known_limits") ([ordered]@{
        schema = [ordered]@{ const = "anvl-spec-graph/$releaseVersion" }; specification_version = [ordered]@{ const = $releaseVersion }; core_source_semantics = [ordered]@{ const = $coreVersion }; edition = [ordered]@{ const = $edition }; release_date = [ordered]@{ type = "string"; format = "date" }; status = $string
        migration = [ordered]@{ type = "object"; additionalProperties = $false; required = @("source_guide_version", "unavailable_declared_graph_hash", "decision", "semantics_changed"); properties = [ordered]@{ source_guide_version = $string; unavailable_declared_graph_hash = $hashString; decision = $string; semantics_changed = [ordered]@{ type = "boolean" } } }
        generation = [ordered]@{ type = "object"; additionalProperties = $false; required = @("tool", "tool_hash", "serializer", "source_rendering", "source_rendering_hash", "decision_hash"); properties = [ordered]@{ tool = $string; tool_hash = $hashString; serializer = [ordered]@{ const = "anvl-canonical-json/1" }; source_rendering = $string; source_rendering_hash = $hashString; decision_hash = $hashString } }
        rule_set_hash = $hashString; semantic_configuration_hash = $hashString; rule_count = [ordered]@{ type = "integer"; minimum = 1 }; obligation_count = [ordered]@{ type = "integer"; minimum = 1 }; diagnostic_count = [ordered]@{ type = "integer"; minimum = 1 }; schema_ids = $stringArray
        normative_assets = [ordered]@{ type = "array"; minItems = 1; items = [ordered]@{ type = "object"; additionalProperties = $false; required = @("path", "sha256", "kind"); properties = [ordered]@{ path = $string; sha256 = $hashString; kind = [ordered]@{ enum = @("decision", "grammar", "registry", "schema") } } } }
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
    $schemas["task.schema.json"] = New-StrictSchema "anvl-task" @("schema", "id", "status", "objective", "non_goals", "rules", "depends_on", "allowed_paths", "acceptance", "required_outputs", "constraints") ([ordered]@{
        schema = [ordered]@{ const = "anvl-task/$releaseVersion" }
        id = $string; status = $string; objective = $string
        non_goals = $stringArray; rules = $stringArray; depends_on = $stringArray; allowed_paths = $stringArray; acceptance = $stringArray; required_outputs = $stringArray
        development = [ordered]@{ type = "object"; additionalProperties = $false; required = @("behavior_change", "strategy", "rationale"); properties = [ordered]@{ behavior_change = [ordered]@{ type = "boolean" }; strategy = [ordered]@{ enum = @("tdd", "validation_first") }; rationale = [ordered]@{ type = "string"; minLength = 1 } } }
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
    $schemas["profile.schema.json"] = New-StrictSchema "anvl-profile" @("schema", "name", "edition", "capabilities", "assurance", "runtime_tiers") ([ordered]@{
        schema = [ordered]@{ const = "anvl-profile/$releaseVersion" }; name = $string; edition = $string; capabilities = $stringArray; assurance = $stringArray; runtime_tiers = $stringArray
    })
    $schemas["experiment.schema.json"] = New-StrictSchema "anvl-experiment" @("schema", "experiment_id", "question", "baseline", "hard_constraints", "candidates", "common_subset", "metrics", "holdouts", "targets", "models_or_agents", "search_method", "selection", "human_gate") ([ordered]@{
        schema = [ordered]@{ const = "anvl-experiment/$releaseVersion" }; experiment_id = $string; question = $string; baseline = $string; hard_constraints = $stringArray; candidates = $stringArray; common_subset = $string; metrics = $stringArray; holdouts = $string; targets = $stringArray; models_or_agents = $stringArray; search_method = $string; selection = $string; human_gate = [ordered]@{ const = "required" }
    })
    $schemas["capability.schema.json"] = New-StrictSchema "anvl-capability" @("schema", "name", "version", "effects", "authority") ([ordered]@{
        schema = [ordered]@{ const = "anvl-capability/$releaseVersion" }; name = $string; version = $string; effects = $stringArray; authority = $stringArray
    })
    $schemas["diagnostic.schema.json"] = New-StrictSchema "anvl-diagnostic" @("schema", "id", "code", "severity", "phase", "category", "message", "primary", "facts", "repairs") ([ordered]@{
        schema = [ordered]@{ const = "anvl-diagnostic/$releaseVersion" }; id = $string; code = [ordered]@{ type = "string"; pattern = '^[A-Z][0-9]{4}$' }; severity = $string; phase = $string; category = $string; message = $string
        primary = [ordered]@{ type = "object"; additionalProperties = $false; required = @("node_id", "span"); properties = [ordered]@{ node_id = $string; span = [ordered]@{ type = "object"; additionalProperties = $false; required = @("document", "byte_start", "byte_end"); properties = [ordered]@{ document = $string; byte_start = [ordered]@{ type = "integer"; minimum = 0 }; byte_end = [ordered]@{ type = "integer"; minimum = 0 } } } } }
        facts = [ordered]@{ type = "array"; items = [ordered]@{ type = "object"; additionalProperties = $false; required = @("kind", "value"); properties = [ordered]@{ kind = $string; value = @{} } } }
        repairs = [ordered]@{ type = "array"; items = [ordered]@{ type = "object"; additionalProperties = $false; required = @("id", "title", "applicability", "semantic_impact"); properties = [ordered]@{ id = $string; title = $string; applicability = [ordered]@{ enum = @("machine_safe", "requires_choice", "unsafe", "none") }; semantic_impact = [ordered]@{ enum = @("preserving", "interface_change", "behavior_change", "authority_change") } } } }
    })
    $schemas["semantic-node-envelope.schema.json"] = New-StrictSchema "anvl-semantic-node-envelope" @("schema", "edition", "semantic_schema", "rule_set_hash", "semantic_config_hash", "node_id", "kind", "content_hash", "type", "effects", "access", "properties", "children") ([ordered]@{
        schema = [ordered]@{ const = "anvl-semantic-node/$releaseVersion" }; edition = $string; semantic_schema = $string; rule_set_hash = $hashString; semantic_config_hash = $hashString; node_id = $string; kind = $string; content_hash = $hashString
        type = [ordered]@{ type = "object" }; effects = $stringArray; access = $string; properties = [ordered]@{ type = "object" }; children = [ordered]@{ type = "array"; items = [ordered]@{ type = "object" } }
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

    foreach ($schemaFile in $schemas.Keys) {
        Add-Json "schemas/$schemaFile" $schemas[$schemaFile]
    }

    $assetEntries = @($written | Sort-Object | ForEach-Object {
        $physicalPath = Join-Path $OutputRoot $_
        [pscustomobject][ordered]@{
            path = "spec/$($_)"
            sha256 = Get-Sha256 $physicalPath
            kind = if ($_ -like "schemas/*") { "schema" } elseif ($_ -like "grammar/*") { "grammar" } else { "registry" }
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
            "Semantic-node and patch schemas validate their envelopes; kind-specific payload schemas are deferred to M1C and M1E.",
            "AllocError, PanicInfo, and incomplete text-prelude signatures require governed specification patches before their implementing milestones."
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
            @("rule-coverage.json", "schemas/rule-coverage.schema.json")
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
