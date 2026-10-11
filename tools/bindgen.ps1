[CmdletBinding()]
param(
    [switch]$Verify
)

$ErrorActionPreference = "Stop"
$repoRoot = Split-Path -Parent $PSScriptRoot
$outputPath = Join-Path $repoRoot "crates/anvl-spec/src/generated.rs"

& (Join-Path $PSScriptRoot "specgen.ps1") -Verify
if ($LASTEXITCODE -ne 0) {
    exit $LASTEXITCODE
}

function Get-Sha256([string]$Path) {
    $bytes = [IO.File]::ReadAllBytes($Path)
    $hash = [Security.Cryptography.SHA256]::HashData($bytes)
    "sha256:$([Convert]::ToHexString($hash).ToLowerInvariant())"
}

function Write-Utf8([string]$Path, [string]$Content) {
    $directory = Split-Path -Parent $Path
    $null = New-Item -ItemType Directory -Force -Path $directory
    $normalized = $Content.Replace("`r`n", "`n").TrimEnd("`r", "`n") + "`n"
    [IO.File]::WriteAllText($Path, $normalized, [Text.UTF8Encoding]::new($false))
}

function ConvertTo-RustString([AllowEmptyString()][string]$Value) {
    $builder = [Text.StringBuilder]::new($Value.Length + 2)
    $null = $builder.Append('"')
    foreach ($character in $Value.ToCharArray()) {
        $escape = switch ([int]$character) {
            0x00 { '\0'; break }
            0x09 { '\t'; break }
            0x0a { '\n'; break }
            0x0d { '\r'; break }
            0x22 { '\"'; break }
            0x5c { '\\'; break }
            default { $null }
        }
        if ($null -ne $escape) {
            $null = $builder.Append($escape)
        }
        elseif ([char]::IsControl($character)) {
            $null = $builder.Append("\u{$(([int]$character).ToString('x', [Globalization.CultureInfo]::InvariantCulture))}")
        }
        else {
            $null = $builder.Append($character)
        }
    }
    $builder.Append('"').ToString()
}

function ConvertTo-RustVariant([string]$Value) {
    $parts = @($Value -split '[^A-Za-z0-9]+' | Where-Object Length -gt 0)
    $name = ($parts | ForEach-Object {
        if ($_.Length -eq 1) { $_.ToUpperInvariant() }
        else { $_.Substring(0, 1).ToUpperInvariant() + $_.Substring(1) }
    }) -join ""
    if ($name -match '^[0-9]') { "_$name" } else { $name }
}

function Format-StringSlice([AllowEmptyCollection()][object[]]$Values) {
    $items = @($Values | Where-Object { $null -ne $_ } | ForEach-Object { ConvertTo-RustString ([string]$_) })
    if ($items.Count -eq 0) { "&[]" } else { "&[$($items -join ', ')]" }
}

function Format-FamilySlice([AllowEmptyCollection()][object[]]$Values) {
    $items = @($Values | Where-Object { $null -ne $_ } | ForEach-Object { "TypeFamily::$(ConvertTo-RustVariant ([string]$_))" })
    if ($items.Count -eq 0) { "&[]" } else { "&[$($items -join ', ')]" }
}

function Format-Operand([object]$Operand) {
    if ($null -ne $Operand.exact) {
        return "OperandConstraint::Exact($(ConvertTo-RustString $Operand.exact))"
    }
    if ($null -ne $Operand.family) {
        return "OperandConstraint::Family(TypeFamily::$(ConvertTo-RustVariant $Operand.family))"
    }
    if ($null -ne $Operand.same_type_as) {
        return "OperandConstraint::SameTypeAs($($Operand.same_type_as))"
    }
    throw "Unknown operator operand constraint."
}

function Format-Result([object]$Result) {
    if ($null -ne $Result.exact) {
        return "ResultConstraint::Exact($(ConvertTo-RustString $Result.exact))"
    }
    if ($null -ne $Result.same_type_as) {
        return "ResultConstraint::SameTypeAs($($Result.same_type_as))"
    }
    throw "Unknown operator result constraint."
}

function Format-OptionalString([object]$Value, [string]$Name) {
    $property = $Value.PSObject.Properties[$Name]
    if ($null -eq $property) { "None" } else { "Some($(ConvertTo-RustString ([string]$property.Value)))" }
}

function Format-OptionalNumber([object]$Value, [string]$Name) {
    $property = $Value.PSObject.Properties[$Name]
    if ($null -eq $property) { "None" } else { "Some($($property.Value))" }
}

function Format-OptionalFamily([object]$Value, [string]$Name) {
    $property = $Value.PSObject.Properties[$Name]
    if ($null -eq $property) { "None" } else { "Some(TypeFamily::$(ConvertTo-RustVariant ([string]$property.Value)))" }
}

function Read-Authority([string]$RelativePath) {
    Get-Content -Raw -LiteralPath (Join-Path $repoRoot $RelativePath) | ConvertFrom-Json
}

function Build-Bindings([string]$Path) {
    $graphPath = Join-Path $repoRoot "spec/spec-graph.json"
    $graph = Read-Authority "spec/spec-graph.json"
    $lexical = Read-Authority "spec/lexical.json"
    $operators = Read-Authority "spec/operators.json"
    $constantEvaluation = Read-Authority "spec/const-eval.json"
    $patternAnalysis = Read-Authority "spec/pattern-analysis.json"
    $diagnostics = Read-Authority "spec/diagnostics.json"
    $prelude = Read-Authority "spec/prelude.json"
    $syntaxKinds = Read-Authority "spec/syntax-kinds.json"
    $rules = Read-Authority "spec/rules.json"
    $obligations = Read-Authority "spec/rule-obligations.json"
    $schemaAssets = @($graph.normative_assets | Where-Object kind -eq "schema")
    $diagnosticByCategory = @{}
    foreach ($diagnostic in $diagnostics.diagnostics) {
        $diagnosticByCategory[$diagnostic.category] = $diagnostic.code
    }

    if ($rules.rules.Count -ne $graph.rule_count -or
        $obligations.obligations.Count -ne $graph.obligation_count -or
        $diagnostics.diagnostics.Count -ne $graph.diagnostic_count -or
        $schemaAssets.Count -ne $graph.schema_ids.Count) {
        throw "Authority counts do not match the specification graph."
    }

    $lines = [Collections.Generic.List[string]]::new()
    $lines.Add("// @generated by tools/bindgen.ps1; do not edit.")
    $lines.Add("")
    $lines.Add("pub const SPECIFICATION_VERSION: &str = $(ConvertTo-RustString $graph.specification_version);")
    $lines.Add("pub const SPECIFICATION_GRAPH_HASH: &str = $(ConvertTo-RustString (Get-Sha256 $graphPath));")
    $lines.Add("pub const RULE_SET_HASH: &str = $(ConvertTo-RustString $graph.rule_set_hash);")
    $lines.Add("pub const SEMANTIC_CONFIGURATION_HASH: &str = $(ConvertTo-RustString $graph.semantic_configuration_hash);")
    $lines.Add("pub const CORE_SOURCE_SEMANTICS: &str = $(ConvertTo-RustString $graph.core_source_semantics);")
    $lines.Add("pub const EDITION: &str = $(ConvertTo-RustString $graph.edition);")
    $lines.Add("pub const RULE_COUNT: usize = $($graph.rule_count);")
    $lines.Add("pub const OBLIGATION_COUNT: usize = $($graph.obligation_count);")
    $lines.Add("pub const DIAGNOSTIC_COUNT: usize = $($graph.diagnostic_count);")
    $lines.Add("")
    $lines.Add("pub const KEYWORDS: &[&str] = $(Format-StringSlice @($lexical.keywords));")
    $lines.Add("pub const UNICODE_VERSION: &str = $(ConvertTo-RustString $lexical.unicode.version);")
    $lines.Add("pub const UNICODE_XID_SOURCE_SHA256: &str = $(ConvertTo-RustString $lexical.unicode.xid_source.sha256);")
    $lines.Add("pub const UNICODE_NFC_TEST_SOURCE_SHA256: &str = $(ConvertTo-RustString $lexical.unicode.nfc_test_source.sha256);")
    $lines.Add("pub const SOURCE_ENCODING: &str = $(ConvertTo-RustString $lexical.encoding.name);")
    $lines.Add("pub const SOURCE_BOM_POLICY: &str = $(ConvertTo-RustString $lexical.encoding.byte_order_mark.policy);")
    $lines.Add("pub const SOURCE_BOM_DIAGNOSTIC: &str = $(ConvertTo-RustString $lexical.encoding.byte_order_mark.diagnostic);")
    $lines.Add("pub const SOURCE_INVALID_SEQUENCE_POLICY: &str = $(ConvertTo-RustString $lexical.encoding.invalid_sequence.policy);")
    $lines.Add("pub const SOURCE_INVALID_SEQUENCE_DIAGNOSTIC: &str = $(ConvertTo-RustString $lexical.encoding.invalid_sequence.diagnostic);")
    $lines.Add("pub const SOURCE_INVALID_SEQUENCE_SPAN_POLICY: &str = $(ConvertTo-RustString $lexical.encoding.invalid_sequence.span_policy);")
    $lines.Add("pub const SOURCE_BARE_CR_POLICY: &str = $(ConvertTo-RustString $lexical.line_endings.bare_cr.policy);")
    $lines.Add("pub const SOURCE_BARE_CR_DIAGNOSTIC: &str = $(ConvertTo-RustString $lexical.line_endings.bare_cr.diagnostic);")
    $lines.Add("pub const SOURCE_BIDI_CONTROL_POLICY: &str = $(ConvertTo-RustString $lexical.identifiers.bidi_controls.policy);")
    $lines.Add("pub const SOURCE_BIDI_CONTROL_DIAGNOSTIC: &str = $(ConvertTo-RustString $lexical.identifiers.bidi_controls.diagnostic);")
    $lines.Add("pub const SOURCE_BYTE_SPAN_CONVENTION: &str = $(ConvertTo-RustString $lexical.source_coordinates.byte_spans);")
    $lines.Add("pub const SOURCE_LINE_INDEXING: &str = $(ConvertTo-RustString $lexical.source_coordinates.line_index);")
    $lines.Add("pub const SOURCE_COLUMN_INDEXING: &str = $(ConvertTo-RustString $lexical.source_coordinates.column_index);")
    $lines.Add("pub const SOURCE_HUMAN_INDEXING: &str = $(ConvertTo-RustString $lexical.source_coordinates.human_index);")
    $lines.Add("pub const LEX_INVALID_CHARACTER_DIAGNOSTIC: &str = $(ConvertTo-RustString $lexical.recovery.invalid_character_diagnostic);")
    $lines.Add("pub const LEX_UNTERMINATED_BLOCK_COMMENT_DIAGNOSTIC: &str = $(ConvertTo-RustString $lexical.comments.unterminated_diagnostic);")
    $lines.Add("pub const LEX_MALFORMED_NUMBER_DIAGNOSTIC: &str = $(ConvertTo-RustString $lexical.literals.integer.malformed_diagnostic);")
    $lines.Add("pub const LEX_UNTERMINATED_TEXT_DIAGNOSTIC: &str = $(ConvertTo-RustString $lexical.literals.text.unterminated_diagnostic);")
    $lines.Add("pub const LEX_UNTERMINATED_CHARACTER_DIAGNOSTIC: &str = $(ConvertTo-RustString $lexical.literals.character.unterminated_diagnostic);")
    $lines.Add("pub const LEX_INVALID_ESCAPE_DIAGNOSTIC: &str = $(ConvertTo-RustString $lexical.literals.escapes.invalid_diagnostic);")
    $lines.Add("pub const LEX_INVALID_CHARACTER_LITERAL_DIAGNOSTIC: &str = $(ConvertTo-RustString $lexical.literals.character.cardinality_diagnostic);")
    $lines.Add("pub const LEX_NUMBER_OUT_OF_RANGE_DIAGNOSTIC: &str = $(ConvertTo-RustString $lexical.literals.integer.range_diagnostic);")
    $lines.Add("pub const LEX_RESOURCE_LIMIT_DIAGNOSTIC: &str = $(ConvertTo-RustString $lexical.resource_limits.exceeded_diagnostic);")
    $lines.Add("pub const PARSER_EXPECTED_TOKEN_DIAGNOSTIC: &str = $(ConvertTo-RustString $diagnosticByCategory.expected_token);")
    $lines.Add("pub const PARSER_UNEXPECTED_TOKEN_DIAGNOSTIC: &str = $(ConvertTo-RustString $diagnosticByCategory.unexpected_token);")
    $lines.Add("pub const PARSER_RESOURCE_LIMIT_DIAGNOSTIC: &str = $(ConvertTo-RustString $diagnosticByCategory.recovery_budget_exhausted);")
    $lines.Add("")

    $lines.Add("#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]")
    $lines.Add("pub enum TokenKind {")
    foreach ($token in $lexical.tokens) {
        $lines.Add("    $(ConvertTo-RustVariant $token.kind),")
    }
    $lines.Add("}")
    $lines.Add("")
    $lines.Add("impl TokenKind {")
    $lines.Add("    pub const fn as_str(self) -> &'static str {")
    $lines.Add("        match self {")
    foreach ($token in $lexical.tokens) {
        $lines.Add("            Self::$(ConvertTo-RustVariant $token.kind) => $(ConvertTo-RustString $token.kind),")
    }
    $lines.Add("        }")
    $lines.Add("    }")
    $lines.Add("")
    $lines.Add("    pub const fn spelling(self) -> Option<&'static str> {")
    $lines.Add("        match self {")
    foreach ($token in $lexical.tokens) {
        $lines.Add("            Self::$(ConvertTo-RustVariant $token.kind) => $(Format-OptionalString $token 'spelling'),")
    }
    $lines.Add("        }")
    $lines.Add("    }")
    $lines.Add("}")
    $lines.Add("")
    $tokenVariants = @($lexical.tokens | ForEach-Object { "TokenKind::$(ConvertTo-RustVariant $_.kind)" })
    $lines.Add("pub const TOKEN_KINDS: &[TokenKind] = &[$($tokenVariants -join ', ')];")
    $lines.Add("")
    $lines.Add("pub fn token_kind_from_spelling(value: &str) -> Option<TokenKind> {")
    $lines.Add("    match value {")
    foreach ($token in @($lexical.tokens | Where-Object { $null -ne $_.spelling })) {
        $lines.Add("        $(ConvertTo-RustString $token.spelling) => Some(TokenKind::$(ConvertTo-RustVariant $token.kind)),")
    }
    $lines.Add("        _ => None,")
    $lines.Add("    }")
    $lines.Add("}")
    $lines.Add("")

    $lines.Add("#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]")
    $lines.Add("pub enum TriviaKind {")
    foreach ($trivia in $lexical.trivia) {
        $lines.Add("    $(ConvertTo-RustVariant $trivia.kind),")
    }
    $lines.Add("}")
    $lines.Add("")
    $lines.Add("impl TriviaKind {")
    $lines.Add("    pub const fn as_str(self) -> &'static str {")
    $lines.Add("        match self {")
    foreach ($trivia in $lexical.trivia) {
        $lines.Add("            Self::$(ConvertTo-RustVariant $trivia.kind) => $(ConvertTo-RustString $trivia.kind),")
    }
    $lines.Add("        }")
    $lines.Add("    }")
    $lines.Add("}")
    $lines.Add("")
    $triviaVariants = @($lexical.trivia | ForEach-Object { "TriviaKind::$(ConvertTo-RustVariant $_.kind)" })
    $lines.Add("pub const TRIVIA_KINDS: &[TriviaKind] = &[$($triviaVariants -join ', ')];")
    $lines.Add("")

    $lines.Add("#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]")
    $lines.Add("pub enum SyntaxKind {")
    foreach ($kind in $syntaxKinds.kinds) {
        $lines.Add("    $(ConvertTo-RustVariant $kind),")
    }
    $lines.Add("}")
    $lines.Add("")
    $lines.Add("impl SyntaxKind {")
    $lines.Add("    pub const fn as_str(self) -> &'static str {")
    $lines.Add("        match self {")
    foreach ($kind in $syntaxKinds.kinds) {
        $lines.Add("            Self::$(ConvertTo-RustVariant $kind) => $(ConvertTo-RustString $kind),")
    }
    $lines.Add("        }")
    $lines.Add("    }")
    $lines.Add("}")
    $lines.Add("")
    $syntaxVariants = @($syntaxKinds.kinds | ForEach-Object { "SyntaxKind::$(ConvertTo-RustVariant $_)" })
    $lines.Add("pub const SYNTAX_KINDS: &[SyntaxKind] = &[$($syntaxVariants -join ', ')];")
    $lines.Add("")
    $lines.Add("#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]")
    $lines.Add("pub struct SemanticKind<'a>(&'a str);")
    $lines.Add("")
    $lines.Add("impl<'a> SemanticKind<'a> {")
    $lines.Add("    pub const fn new(authority_name: &'a str) -> Self { Self(authority_name) }")
    $lines.Add("    pub const fn as_str(self) -> &'a str { self.0 }")
    $lines.Add("}")
    $lines.Add("")
    $lines.Add("pub const SEMANTIC_KIND_REGISTRY_CLOSED: bool = false;")
    $lines.Add("")

    $familyNames = [string[]]@($operators.type_families.PSObject.Properties.Name)
    [Array]::Sort($familyNames, [StringComparer]::Ordinal)
    $lines.Add("#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]")
    $lines.Add("pub enum TypeFamily {")
    foreach ($family in $familyNames) { $lines.Add("    $(ConvertTo-RustVariant $family),") }
    $lines.Add("}")
    $lines.Add("")
    $lines.Add("impl TypeFamily {")
    $lines.Add("    pub const fn as_str(self) -> &'static str {")
    $lines.Add("        match self {")
    foreach ($family in $familyNames) { $lines.Add("            Self::$(ConvertTo-RustVariant $family) => $(ConvertTo-RustString $family),") }
    $lines.Add("        }")
    $lines.Add("    }")
    $lines.Add("}")
    $lines.Add("")
    $lines.Add("#[derive(Clone, Copy, Debug, Eq, PartialEq)]")
    $lines.Add("pub struct DerivedFamilyBinding {")
    $lines.Add("    pub constructors: &'static [&'static str],")
    $lines.Add("    pub component_selector: &'static str,")
    $lines.Add("    pub quantifier: &'static str,")
    $lines.Add("    pub required_family: TypeFamily,")
    $lines.Add("}")
    $lines.Add("")
    $lines.Add("#[derive(Clone, Copy, Debug, Eq, PartialEq)]")
    $lines.Add("pub struct TypeFamilyBinding {")
    $lines.Add("    pub family: TypeFamily,")
    $lines.Add("    pub primitive_members: &'static [&'static str],")
    $lines.Add("    pub union_of: &'static [TypeFamily],")
    $lines.Add("    pub derived: Option<DerivedFamilyBinding>,")
    $lines.Add("    pub excluded: &'static [&'static str],")
    $lines.Add("}")
    $lines.Add("")
    $lines.Add("pub const TYPE_FAMILIES: &[TypeFamilyBinding] = &[")
    foreach ($family in $familyNames) {
        $definition = $operators.type_families.PSObject.Properties[$family].Value
        $derived = if ($null -eq $definition.derived) { "None" } else {
            "Some(DerivedFamilyBinding { constructors: $(Format-StringSlice @($definition.derived.constructors)), component_selector: $(ConvertTo-RustString $definition.derived.component_selector), quantifier: $(ConvertTo-RustString $definition.derived.quantifier), required_family: TypeFamily::$(ConvertTo-RustVariant $definition.derived.required_family) })"
        }
        $lines.Add("    TypeFamilyBinding { family: TypeFamily::$(ConvertTo-RustVariant $family), primitive_members: $(Format-StringSlice @($definition.primitive_members)), union_of: $(Format-FamilySlice @($definition.union_of)), derived: $derived, excluded: $(Format-StringSlice @($definition.excluded)) },")
    }
    $lines.Add("];")
    $lines.Add("")

    $lines.Add("#[derive(Clone, Copy, Debug, Eq, PartialEq)]")
    $lines.Add("pub enum OperandConstraint { Exact(&'static str), Family(TypeFamily), SameTypeAs(u8) }")
    $lines.Add("#[derive(Clone, Copy, Debug, Eq, PartialEq)]")
    $lines.Add("pub enum ResultConstraint { Exact(&'static str), SameTypeAs(u8) }")
    $lines.Add("")
    $lines.Add("#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]")
    $lines.Add("pub enum EvaluationMode {")
    foreach ($mode in $operators.evaluation_modes) { $lines.Add("    $(ConvertTo-RustVariant $mode),") }
    $lines.Add("}")
    $lines.Add("")
    $lines.Add("impl EvaluationMode {")
    $lines.Add("    pub const fn as_str(self) -> &'static str {")
    $lines.Add("        match self {")
    foreach ($mode in $operators.evaluation_modes) { $lines.Add("            Self::$(ConvertTo-RustVariant $mode) => $(ConvertTo-RustString $mode),") }
    $lines.Add("        }")
    $lines.Add("    }")
    $lines.Add("}")
    $lines.Add("")
    $failureNames = [string[]]@($operators.failure_modes.PSObject.Properties.Name)
    [Array]::Sort($failureNames, [StringComparer]::Ordinal)
    $lines.Add("#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]")
    $lines.Add("pub enum FailureMode {")
    foreach ($failure in $failureNames) { $lines.Add("    $(ConvertTo-RustVariant $failure),") }
    $lines.Add("}")
    $lines.Add("")
    $lines.Add("impl FailureMode {")
    $lines.Add("    pub const fn as_str(self) -> &'static str {")
    $lines.Add("        match self {")
    foreach ($failure in $failureNames) { $lines.Add("            Self::$(ConvertTo-RustVariant $failure) => $(ConvertTo-RustString $failure),") }
    $lines.Add("        }")
    $lines.Add("    }")
    $lines.Add("}")
    $lines.Add("")
    $lines.Add("#[derive(Clone, Copy, Debug, Eq, PartialEq)]")
    $lines.Add("pub struct FailureModeBinding {")
    $lines.Add("    pub mode: FailureMode,")
    $lines.Add("    pub family: Option<TypeFamily>,")
    $lines.Add("    pub left_family: Option<TypeFamily>,")
    $lines.Add("    pub operand: Option<u8>,")
    $lines.Add("    pub count_operand: Option<u8>,")
    $lines.Add("    pub condition: Option<&'static str>,")
    $lines.Add("    pub operands: &'static [&'static str],")
    $lines.Add("    pub panic: &'static str,")
    $lines.Add("}")
    $lines.Add("")
    $lines.Add("pub const FAILURE_MODES: &[FailureModeBinding] = &[")
    foreach ($failure in $failureNames) {
        $definition = $operators.failure_modes.PSObject.Properties[$failure].Value
        $lines.Add("    FailureModeBinding { mode: FailureMode::$(ConvertTo-RustVariant $failure), family: $(Format-OptionalFamily $definition 'family'), left_family: $(Format-OptionalFamily $definition 'left_family'), operand: $(Format-OptionalNumber $definition 'operand'), count_operand: $(Format-OptionalNumber $definition 'count_operand'), condition: $(Format-OptionalString $definition 'condition'), operands: $(Format-StringSlice @($definition.operands)), panic: $(ConvertTo-RustString $definition.panic) },")
    }
    $lines.Add("];")
    $lines.Add("")
    $lines.Add("#[derive(Clone, Copy, Debug, Eq, PartialEq)]")
    $lines.Add("pub struct OperatorBinding {")
    $lines.Add("    pub symbols: &'static [&'static str],")
    $lines.Add("    pub operands: &'static [OperandConstraint],")
    $lines.Add("    pub result: ResultConstraint,")
    $lines.Add("    pub evaluation: EvaluationMode,")
    $lines.Add("    pub failures: &'static [FailureMode],")
    $lines.Add("    pub const_eligible: bool,")
    $lines.Add("}")
    $lines.Add("")
    $lines.Add("pub const OPERATORS: &[OperatorBinding] = &[")
    foreach ($operator in $operators.operators) {
        $operandValues = @($operator.operands | ForEach-Object { Format-Operand $_ })
        $failureValues = @($operator.failures | ForEach-Object { "FailureMode::$(ConvertTo-RustVariant $_)" })
        $operandSlice = if ($operandValues.Count -eq 0) { "&[]" } else { "&[$($operandValues -join ', ')]" }
        $failureSlice = if ($failureValues.Count -eq 0) { "&[]" } else { "&[$($failureValues -join ', ')]" }
        $constEligible = @("false", "true")[[int]$operator.const_eligible]
        $lines.Add("    OperatorBinding { symbols: $(Format-StringSlice @($operator.symbols)), operands: $operandSlice, result: $(Format-Result $operator.result), evaluation: EvaluationMode::$(ConvertTo-RustVariant $operator.evaluation), failures: $failureSlice, const_eligible: $constEligible },")
    }
    $lines.Add("];")
    $lines.Add("")

    $lines.Add("pub const IMPLICIT_OPERATOR_CONVERSIONS: bool = $(@('false', 'true')[[int]$operators.implicit_conversions]);")
    $lines.Add("pub const USER_DEFINED_OPERATORS: bool = $(@('false', 'true')[[int]$operators.user_defined_operators]);")
    $lines.Add("pub const CONST_REQUIRES_EXPLICIT_TYPE: bool = $(@('false', 'true')[[int]$constantEvaluation.required_explicit_type]);")
    $lines.Add("pub const CONST_STORAGE_MUST_BE_COPY: bool = $(@('false', 'true')[[int]$constantEvaluation.storage.must_be_copy]);")
    $lines.Add("pub const CONST_FORWARD_REFERENCES: bool = $(@('false', 'true')[[int]$constantEvaluation.dependencies.forward_references]);")
    $lines.Add("pub const CONST_IMPORTED_REFERENCES: bool = $(@('false', 'true')[[int]$constantEvaluation.dependencies.imported_references]);")
    $lines.Add("pub const CONST_DEPENDENCY_CYCLES: &str = $(ConvertTo-RustString $constantEvaluation.dependencies.cycles);")
    $lines.Add("pub const CONST_DETERMINISTIC: bool = $(@('false', 'true')[[int]$constantEvaluation.deterministic]);")
    $lines.Add("pub const CONST_HOST_EFFECTS: bool = $(@('false', 'true')[[int]$constantEvaluation.host_effects]);")
    $lines.Add("pub const CONST_RUNTIME_NUMERIC_SEMANTICS: bool = $(@('false', 'true')[[int]$constantEvaluation.runtime_numeric_semantics]);")
    $lines.Add("pub const CONST_ALLOWED_CONSTRUCTS: &[&str] = $(Format-StringSlice @($constantEvaluation.allowed));")
    $lines.Add("pub const CONST_FORBIDDEN_CONSTRUCTS: &[&str] = $(Format-StringSlice @($constantEvaluation.forbidden));")
    $lines.Add("pub const CONST_STORAGE_FORBIDDEN: &[&str] = $(Format-StringSlice @($constantEvaluation.storage.forbidden));")
    $lines.Add("pub const CONST_CYCLE_DIAGNOSTIC: &str = $(ConvertTo-RustString $constantEvaluation.dependencies.cycle_diagnostic);")
    $lines.Add("pub const CONST_INVALID_DIAGNOSTIC: &str = $(ConvertTo-RustString $constantEvaluation.failure_diagnostics.invalid_construct);")
    $lines.Add("pub const CONST_EVALUATION_FAILURE_DIAGNOSTIC: &str = $(ConvertTo-RustString $constantEvaluation.failure_diagnostics.checked_evaluation_failure);")
    $lines.Add("pub const CONST_RESOURCE_LIMIT_DIAGNOSTIC: &str = $(ConvertTo-RustString $constantEvaluation.failure_diagnostics.resource_limit);")
    $lines.Add("pub const CONST_TARGET_POINTER_WIDTHS: &[u16] = &[$(@($constantEvaluation.target_pointer_widths) -join ', ')];")
    $lines.Add("pub const CONST_MAX_OPERATION_STEPS: usize = $($constantEvaluation.resource_limits.operation_steps);")
    $lines.Add("pub const CONST_MAX_DEPENDENCY_EDGES: usize = $($constantEvaluation.resource_limits.dependency_edges);")
    $lines.Add("pub const CONST_MAX_EXPRESSION_DEPTH: usize = $($constantEvaluation.resource_limits.expression_depth);")
    $lines.Add("pub const CONST_MAX_MATERIALIZED_VALUE_NODES: usize = $($constantEvaluation.resource_limits.materialized_value_nodes);")
    $lines.Add("pub const CONST_MAX_CAUSAL_PATH_ENTRIES: usize = $($constantEvaluation.resource_limits.causal_path_entries);")
    $lines.Add("pub const CONST_UNLIMITED_EVALUATION: bool = $(@('false', 'true')[[int]$constantEvaluation.resource_limits.unlimited]);")
    $lines.Add("")
    $lines.Add("pub const PATTERN_MAX_DEPTH: usize = $($patternAnalysis.resource_limits.pattern_depth);")
    $lines.Add("pub const PATTERN_MAX_SPECIALIZATION_STEPS: usize = $($patternAnalysis.resource_limits.specialization_steps);")
    $lines.Add("pub const PATTERN_MAX_LIVE_MATRIX_CELLS: usize = $($patternAnalysis.resource_limits.live_matrix_cells);")
    $lines.Add("pub const PATTERN_MAX_WITNESS_NODES: usize = $($patternAnalysis.resource_limits.witness_nodes);")
    $lines.Add("pub const PATTERN_MAX_WITNESSES_PER_MATCH: usize = $($patternAnalysis.resource_limits.witnesses_per_match);")
    $lines.Add("pub const PATTERN_NON_EXHAUSTIVE_DIAGNOSTIC: &str = $(ConvertTo-RustString $patternAnalysis.diagnostics.non_exhaustive);")
    $lines.Add("pub const PATTERN_UNREACHABLE_ARM_DIAGNOSTIC: &str = $(ConvertTo-RustString $patternAnalysis.diagnostics.unreachable_arm);")
    $lines.Add("pub const PATTERN_RESOURCE_LIMIT_DIAGNOSTIC: &str = $(ConvertTo-RustString $patternAnalysis.diagnostics.resource_limit);")
    $lines.Add("")
    $lines.Add("#[derive(Clone, Copy, Debug, Eq, PartialEq)]")
    $lines.Add("pub struct PreludeIntegerConstant { pub path: &'static str, pub ty: &'static str, pub value_32: &'static str, pub value_64: &'static str }")
    $lines.Add("pub const PRELUDE_INTEGER_CONSTANTS: &[PreludeIntegerConstant] = &[")
    foreach ($constant in $prelude.integer_constants) {
        $lines.Add("    PreludeIntegerConstant { path: $(ConvertTo-RustString $constant.path), ty: $(ConvertTo-RustString $constant.type), value_32: $(ConvertTo-RustString $constant.values_by_pointer_width.'32'), value_64: $(ConvertTo-RustString $constant.values_by_pointer_width.'64') },")
    }
    $lines.Add("];")
    $lines.Add("")
    $lines.Add("#[derive(Clone, Copy, Debug, Eq, PartialEq)]")
    $lines.Add("pub enum PreludeNominalKind { Enum, Opaque }")
    $lines.Add("#[derive(Clone, Copy, Debug, Eq, PartialEq)]")
    $lines.Add("pub enum PreludeVariantShape { Unit, Tuple }")
    $lines.Add("#[derive(Clone, Copy, Debug, Eq, PartialEq)]")
    $lines.Add("pub struct PreludeVariantBinding { pub name: &'static str, pub ordinal: usize, pub shape: PreludeVariantShape, pub parameter_ordinals: &'static [u32] }")
    $lines.Add("#[derive(Clone, Copy, Debug, Eq, PartialEq)]")
    $lines.Add("pub struct PreludeNominalBinding { pub name: &'static str, pub symbol: &'static str, pub kind: PreludeNominalKind, pub generic_arity: usize, pub variants: &'static [PreludeVariantBinding] }")
    $lines.Add("pub const PRELUDE_NOMINAL_TYPES: &[PreludeNominalBinding] = &[")
    foreach ($nominal in $prelude.nominal_types) {
        $kind = "PreludeNominalKind::$(ConvertTo-RustVariant ([string]$nominal.kind))"
        $variants = @($nominal.variants | ForEach-Object {
            $shape = "PreludeVariantShape::$(ConvertTo-RustVariant ([string]$_.shape))"
            $ordinals = if (@($_.parameter_ordinals).Count -eq 0) { "&[]" } else { "&[$(@($_.parameter_ordinals) -join ', ')]" }
            "PreludeVariantBinding { name: $(ConvertTo-RustString $_.name), ordinal: $($_.ordinal), shape: $shape, parameter_ordinals: $ordinals }"
        })
        $variantSlice = if ($variants.Count -eq 0) { "&[]" } else { "&[$($variants -join ', ')]" }
        $lines.Add("    PreludeNominalBinding { name: $(ConvertTo-RustString $nominal.name), symbol: $(ConvertTo-RustString $nominal.symbol), kind: $kind, generic_arity: $(@($nominal.parameters).Count), variants: $variantSlice },")
    }
    $lines.Add("];")
    $lines.Add("")

    $lines.Add("#[derive(Clone, Copy, Debug, Eq, PartialEq)]")
    $lines.Add("pub struct PreludeFunctionBinding { pub name: &'static str, pub signature: &'static str, pub resource_abort: bool, pub panic: Option<&'static str> }")
    $lines.Add("pub const PRELUDE_FUNCTIONS: &[PreludeFunctionBinding] = &[")
    foreach ($function in $prelude.functions) {
        if ($function.status -ne "exact") {
            continue
        }
        $resourceAbort = @('false', 'true')[[int]($function.resource_abort -eq $true)]
        $panic = if ($null -eq $function.panic) { "None" } else { "Some($(ConvertTo-RustString $function.panic))" }
        $lines.Add("    PreludeFunctionBinding { name: $(ConvertTo-RustString $function.name), signature: $(ConvertTo-RustString $function.signature), resource_abort: $resourceAbort, panic: $panic },")
    }
    $lines.Add("];")
    $lines.Add("")

    $lines.Add("#[derive(Clone, Copy, Debug, Eq, PartialEq)]")
    $lines.Add("pub struct DiagnosticBinding { pub code: &'static str, pub category: &'static str, pub summary: &'static str }")
    $lines.Add("pub const DIAGNOSTICS: &[DiagnosticBinding] = &[")
    foreach ($diagnostic in $diagnostics.diagnostics) {
        $lines.Add("    DiagnosticBinding { code: $(ConvertTo-RustString $diagnostic.code), category: $(ConvertTo-RustString $diagnostic.category), summary: $(ConvertTo-RustString $diagnostic.summary) },")
    }
    $lines.Add("];")
    $lines.Add("")

    $lines.Add("#[derive(Clone, Copy, Debug, Eq, PartialEq)]")
    $lines.Add("pub struct RuleBinding { pub id: &'static str, pub domain: &'static str, pub section: &'static str, pub requirement_markdown: &'static str, pub source_path: &'static str, pub source_line: usize }")
    $lines.Add("pub const RULES: &[RuleBinding] = &[")
    foreach ($rule in $rules.rules) {
        $lines.Add("    RuleBinding { id: $(ConvertTo-RustString $rule.id), domain: $(ConvertTo-RustString $rule.domain), section: $(ConvertTo-RustString $rule.section), requirement_markdown: $(ConvertTo-RustString $rule.requirement_markdown), source_path: $(ConvertTo-RustString $rule.source.path), source_line: $($rule.source.line) },")
    }
    $lines.Add("];")
    $lines.Add("")

    $lines.Add("#[derive(Clone, Copy, Debug, Eq, PartialEq)]")
    $lines.Add("pub struct ObligationBinding { pub id: &'static str, pub rule_id: &'static str, pub kind: &'static str, pub milestone: &'static str, pub expectation: &'static str }")
    $lines.Add("pub const OBLIGATIONS: &[ObligationBinding] = &[")
    foreach ($obligation in $obligations.obligations) {
        $lines.Add("    ObligationBinding { id: $(ConvertTo-RustString $obligation.id), rule_id: $(ConvertTo-RustString $obligation.rule_id), kind: $(ConvertTo-RustString $obligation.kind), milestone: $(ConvertTo-RustString $obligation.milestone), expectation: $(ConvertTo-RustString $obligation.expectation) },")
    }
    $lines.Add("];")
    $lines.Add("")

    $lines.Add("#[derive(Clone, Copy, Debug, Eq, PartialEq)]")
    $lines.Add("pub struct SchemaBinding { pub id: &'static str, pub path: &'static str, pub sha256: &'static str, pub json: &'static str }")
    $lines.Add("pub const SCHEMAS: &[SchemaBinding] = &[")
    foreach ($asset in $schemaAssets) {
        $schema = Read-Authority $asset.path
        if ($graph.schema_ids -notcontains $schema.'$id') {
            throw "Schema ID is absent from graph: $($schema.'$id')"
        }
        $relativeInclude = "../../../$($asset.path)"
        $lines.Add("    SchemaBinding { id: $(ConvertTo-RustString $schema.'$id'), path: $(ConvertTo-RustString $asset.path), sha256: $(ConvertTo-RustString $asset.sha256), json: include_str!($(ConvertTo-RustString $relativeInclude)) },")
    }
    $lines.Add("];")

    Write-Utf8 $Path ($lines -join "`n")
    & rustfmt --edition 2024 $Path
    if ($LASTEXITCODE -ne 0) { throw "rustfmt failed for generated bindings." }
}

if ($Verify) {
    $escapeFixture = [string]::Concat([char]0, [char]9, [char]10, [char]13,
        [char]11, [char]31, [char]133, '"', '\', 'é', '😀')
    if ((ConvertTo-RustString $escapeFixture) -cne '"\0\t\n\r\u{b}\u{1f}\u{85}\"\\é😀"' -or
        (ConvertTo-RustString '') -cne '""') {
        throw "Rust string escaping regression."
    }
    $temporary = Join-Path ([IO.Path]::GetTempPath()) "anvl-bindings-$([Guid]::NewGuid().ToString('N')).rs"
    try {
        Build-Bindings $temporary
        if (-not (Test-Path -LiteralPath $outputPath -PathType Leaf)) {
            throw "Missing generated Rust bindings: crates/anvl-spec/src/generated.rs"
        }
        if ((Get-Sha256 $temporary) -ne (Get-Sha256 $outputPath)) {
            throw "Generated Rust bindings are stale or modified."
        }
        Write-Host "Rust authority bindings verified: $((Get-Sha256 $outputPath))."
    }
    finally {
        if (Test-Path -LiteralPath $temporary) { [IO.File]::Delete($temporary) }
    }
    exit 0
}

Build-Bindings $outputPath
Write-Host "Generated Rust authority bindings: $((Get-Sha256 $outputPath))."
