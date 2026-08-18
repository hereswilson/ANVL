$ErrorActionPreference = "Stop"

function Text-Hash([string]$Text) {
    "sha256:$([Convert]::ToHexString([Security.Cryptography.SHA256]::HashData([Text.Encoding]::UTF8.GetBytes($Text))).ToLowerInvariant())"
}

# Independently encode the accepted source-machine boundary as terminal rules.
# Normal return, panic unwind, and ensures panic close the call and publish the
# callee's inout value. ResourceAbort promises no unwind and leaves the entry
# value as it was before the active call.
$terminalRules = [ordered]@{
    success = [ordered]@{ exit="normal"; before=0; active=1; close_call=$true }
    panic = [ordered]@{ exit="panic"; before=0; active=1; close_call=$true }
    resource_abort = [ordered]@{ exit="resource_abort"; before=0; active=1; close_call=$false }
    ensures_panic = [ordered]@{ exit="ensures_panic"; before=0; active=1; close_call=$true }
}

$rows = foreach ($property in $terminalRules.GetEnumerator()) {
    $rule = $property.Value
    $observed = if ($rule.close_call) { $rule.active } else { $rule.before }
    [ordered]@{ id=$property.Key; exit=$rule.exit; observed_entry_inout=$observed }
}
$signature = @($rows | ForEach-Object { "$($_.id)|$($_.exit)|$($_.observed_entry_inout)" }) -join "`n"

[ordered]@{
    schema = "anvl-ssa-execution-independent-model-result/1"
    algorithm = "terminal_rule_table_independent_of_model_stack_updates"
    scenarios = @($rows)
    signature_hash = Text-Hash $signature
    independence = "Does not import model.ps1, either production interpreter, or Core SSA types; only the accepted source-machine terminal rules and canonical scenario order are shared."
} | ConvertTo-Json -Depth 10 -Compress
