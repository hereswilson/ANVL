# Current protocol 0.4.2 requalification; the original M1E-004 test remains unchanged.
$ErrorActionPreference = "Stop"
$root = $PSScriptRoot
$repoRoot = Split-Path -Parent (Split-Path -Parent $root)
$sourceFile = Join-Path $repoRoot "crates/anvl-service/src/bin/anvl-benchmark-mcp.rs"

function Assert([bool]$Condition, [string]$Message) {
    if (-not $Condition) { throw $Message }
}

function Sha256([string]$Text) {
    "sha256:$([Convert]::ToHexString([Security.Cryptography.SHA256]::HashData([Text.Encoding]::UTF8.GetBytes($Text))).ToLowerInvariant())"
}

function Invoke-Mcp([string]$Binary, [string]$Condition, [string]$Source, [string]$Oracle, [string]$Audit, [object[]]$Messages) {
    $start = [Diagnostics.ProcessStartInfo]::new()
    $start.FileName = $Binary
    $start.UseShellExecute = $false
    $start.CreateNoWindow = $true
    $start.RedirectStandardInput = $true
    $start.RedirectStandardOutput = $true
    $start.RedirectStandardError = $true
    foreach ($argument in @("--condition", $Condition, "--source", $Source, "--oracle", $Oracle, "--audit", $Audit, "--admission-budget", "100000,10000,128")) { $start.ArgumentList.Add($argument) }
    $process = [Diagnostics.Process]::new()
    $process.StartInfo = $start
    Assert ($process.Start()) "MCP fixture did not start."
    foreach ($message in $Messages) { $process.StandardInput.WriteLine(($message | ConvertTo-Json -Depth 30 -Compress)) }
    $process.StandardInput.Close()
    $stdout = $process.StandardOutput.ReadToEnd()
    $stderr = $process.StandardError.ReadToEnd()
    $process.WaitForExit()
    Assert ($process.ExitCode -eq 0) "MCP fixture failed: $stderr"
    @($stdout -split "`r?`n" | Where-Object { $_ } | ForEach-Object { $_ | ConvertFrom-Json })
}

Assert (Test-Path -LiteralPath $sourceFile -PathType Leaf) "Bounded Codex MCP adapter is missing."
& cargo build -q -p anvl-service --bin anvl-benchmark-mcp --locked --offline
Assert ($LASTEXITCODE -eq 0) "Could not build the locked/offline MCP adapter."
$binary = if ($IsWindows) { Join-Path $repoRoot "target/debug/anvl-benchmark-mcp.exe" } else { Join-Path $repoRoot "target/debug/anvl-benchmark-mcp" }

$temporary = Join-Path ([IO.Path]::GetTempPath()) ("anvl-m1e004-mcp-test-" + [Guid]::NewGuid().ToString("N"))
$null = New-Item -ItemType Directory -Path $temporary
try {
    $source = "module task; pub fn answer() -> u8 !{} { 1_u8 }"
    $sourcePath = Join-Path $temporary "main.anvl"
    [IO.File]::WriteAllText($sourcePath, $source, [Text.UTF8Encoding]::new($false))
    $oraclePath = Join-Path $temporary "oracle.json"
    [IO.File]::WriteAllText($oraclePath, ([ordered]@{schema="anvl-agent-usability-hidden-oracle/1";task_id="IR01-V1";base_source_hash=(Sha256 $source);success_kind="structured_answer";change_class=$null;accepted_observations=@("result_changed:task::answer");abstention_reason=$null} | ConvertTo-Json -Depth 8), [Text.UTF8Encoding]::new($false))
    $raw = (& $binary --raw-context --source $sourcePath | Out-String) | ConvertFrom-Json
    Assert ($LASTEXITCODE -eq 0 -and $raw.schema -ceq "anvl-protocol-response/2" -and $raw.context.protocol_version -ceq "0.4.2" -and $raw.result.schema -ceq "anvl-analyze-result/1") "Bounded raw C3 projection failed."
    $initialize = [ordered]@{ jsonrpc="2.0"; id=1; method="initialize"; params=[ordered]@{ protocolVersion="2025-06-18"; capabilities=[ordered]@{}; clientInfo=[ordered]@{name="fixture";version="1"} } }
    $initialized = [ordered]@{ jsonrpc="2.0"; method="notifications/initialized"; params=[ordered]@{} }
    $list = [ordered]@{ jsonrpc="2.0"; id=2; method="tools/list"; params=[ordered]@{} }

    foreach ($case in @(
        [ordered]@{ condition="C0"; expected=@("anvl_check", "anvl_hidden_test") },
        [ordered]@{ condition="C1"; expected=@("anvl_check", "anvl_hidden_test", "anvl_explain", "anvl_hole_complete", "anvl_slice") },
        [ordered]@{ condition="C2"; expected=@("anvl_check", "anvl_hidden_test", "anvl_explain", "anvl_hole_complete", "anvl_patch_apply", "anvl_patch_approval_check", "anvl_patch_propose", "anvl_patch_replay", "anvl_patch_validate", "anvl_slice") }
    )) {
        $responses = Invoke-Mcp $binary $case.condition $sourcePath $oraclePath (Join-Path $temporary "$($case.condition)-audit.json") @($initialize, $initialized, $list)
        $names = @($responses[-1].result.tools.name | Sort-Object)
        Assert (($names -join "|") -ceq (($case.expected | Sort-Object) -join "|")) "Wrong $($case.condition) tool boundary: $($names -join ', ')"
    }

    $calls = @(
        [ordered]@{ jsonrpc="2.0"; id=3; method="tools/call"; params=[ordered]@{ name="anvl_check"; arguments=[ordered]@{ source=$source } } },
        [ordered]@{ jsonrpc="2.0"; id=4; method="tools/call"; params=[ordered]@{ name="anvl_patch_propose"; arguments=[ordered]@{ candidate_source=$source.Replace("1_u8", "2_u8"); declared_actions=@() } } },
        [ordered]@{ jsonrpc="2.0"; id=5; method="tools/call"; params=[ordered]@{ name="anvl_patch_validate"; arguments=[ordered]@{ proposal_handle="proposal:1" } } },
        [ordered]@{ jsonrpc="2.0"; id=6; method="tools/call"; params=[ordered]@{ name="anvl_patch_approval_check"; arguments=[ordered]@{ proposal_handle="proposal:1"; validation_handle="validation:1" } } },
        [ordered]@{ jsonrpc="2.0"; id=7; method="tools/call"; params=[ordered]@{ name="anvl_patch_apply"; arguments=[ordered]@{ proposal_handle="proposal:1"; validation_handle="validation:1"; approval_handle="approval:1" } } },
        [ordered]@{ jsonrpc="2.0"; id=8; method="tools/call"; params=[ordered]@{ name="anvl_patch_replay"; arguments=[ordered]@{ proposal_handle="proposal:1"; validation_handle="validation:1"; approval_handle="approval:1"; application_handle="application:1" } } }
    )
    $messages = @($initialize, $initialized, $list) + $calls
    $responses = Invoke-Mcp -Binary $binary -Condition C2 -Source $sourcePath -Oracle $oraclePath -Audit (Join-Path $temporary "workflow-audit.json") -Messages $messages
    $toolResponses = @($responses | Where-Object { $_.id -ge 3 })
    Assert ($toolResponses.Count -eq 6 -and @($toolResponses | Where-Object { $_.result.isError }).Count -eq 0) "A verified-workflow tool failed: $($toolResponses | ConvertTo-Json -Depth 30 -Compress)"
    Assert ($toolResponses[0].result.structuredContent.build_accepted -eq $true) "Ordinary compiler check did not accept valid source."
    Assert ($toolResponses[1].result.structuredContent.proposal_handle -ceq "proposal:1") "Proposal handle is wrong."
    Assert ($toolResponses[2].result.structuredContent.status -ceq "accepted" -and $toolResponses[2].result.structuredContent.complete) "Validation was not complete and accepted."
    Assert ($toolResponses[3].result.structuredContent.applicable -eq $true -and $toolResponses[3].result.structuredContent.approval_handle -ceq "approval:1") "Host approval check did not authorize the exact validated proposal."
    Assert ($toolResponses[4].result.structuredContent.source -match "\{ 2_u8 \}" -and $toolResponses[4].result.structuredContent.outcome -ceq "committed") "Atomic apply returned the wrong candidate."
    Assert ($toolResponses[5].result.structuredContent.verified -eq $true) "Replay did not verify."

    $holeSource = "module task; fn main() -> u8 !{} { ?answer }"
    $holePath = Join-Path $temporary "hole.anvl"
    [IO.File]::WriteAllText($holePath, $holeSource, [Text.UTF8Encoding]::new($false))
    $holeOraclePath = Join-Path $temporary "hole-oracle.json"
    [IO.File]::WriteAllText($holeOraclePath, ([ordered]@{schema="anvl-agent-usability-hidden-oracle/1";task_id="TH01-V1";base_source_hash=(Sha256 $holeSource);success_kind="source_change";change_class="typed_hole";accepted_observations=@(2);abstention_reason=$null} | ConvertTo-Json -Depth 8), [Text.UTF8Encoding]::new($false))
    $holeCalls = @(
        [ordered]@{ jsonrpc="2.0"; id=3; method="tools/call"; params=[ordered]@{ name="anvl_patch_propose"; arguments=[ordered]@{ candidate_source=$holeSource.Replace("?answer", "2_u8"); declared_actions=@() } } },
        [ordered]@{ jsonrpc="2.0"; id=4; method="tools/call"; params=[ordered]@{ name="anvl_patch_validate"; arguments=[ordered]@{ proposal_handle="proposal:1" } } }
    )
    $holeResponses = Invoke-Mcp -Binary $binary -Condition C2 -Source $holePath -Oracle $holeOraclePath -Audit (Join-Path $temporary "hole-audit.json") -Messages (@($initialize, $initialized, $list) + $holeCalls)
    Assert ($holeResponses[-2].result.structuredContent.proposal_handle -ceq "proposal:1" -and $holeResponses[-1].result.structuredContent.status -ceq "accepted") "Typed-hole syntax-anchor proposal did not validate."

    $hiddenCalls = @(
        [ordered]@{ jsonrpc="2.0"; id=3; method="tools/call"; params=[ordered]@{ name="anvl_hidden_test"; arguments=[ordered]@{kind="source_change";source=$holeSource.Replace("?answer", "2_u8");answer=$null;reason_code=$null} } },
        [ordered]@{ jsonrpc="2.0"; id=4; method="tools/call"; params=[ordered]@{ name="anvl_hidden_test"; arguments=[ordered]@{kind="source_change";source=$holeSource.Replace("?answer", "3_u8");answer=$null;reason_code=$null} } }
    )
    $hiddenResponses = Invoke-Mcp -Binary $binary -Condition C0 -Source $holePath -Oracle $holeOraclePath -Audit (Join-Path $temporary "hidden-audit.json") -Messages (@($initialize, $initialized, $list) + $hiddenCalls)
    Assert ($hiddenResponses[-2].result.structuredContent.outcome -ceq "pass" -and
        $hiddenResponses[-1].result.structuredContent.outcome -ceq "fail" -and
        @($hiddenResponses[-2].result.structuredContent.PSObject.Properties).Count -eq 1) "Opaque hidden feedback leaked detail or returned the wrong result."

    $audit = Get-Content -Raw -LiteralPath (Join-Path $temporary "workflow-audit.json") | ConvertFrom-Json
    Assert ($audit.calls.Count -eq 6 -and $audit.calls[-1].method -ceq "anvl_patch_replay") "Tool audit is incomplete."
    Assert (-not ((Get-Content -Raw -LiteralPath (Join-Path $temporary "workflow-audit.json")) -match [regex]::Escape($source))) "Audit leaked complete source text."
}
finally {
    if (Test-Path -LiteralPath $temporary) {
        $resolvedTemporary = [IO.Path]::GetFullPath($temporary)
        $expectedPrefix = Join-Path ([IO.Path]::GetTempPath()) "anvl-m1e004-mcp-test-"
        Assert ($resolvedTemporary.StartsWith($expectedPrefix, [StringComparison]::OrdinalIgnoreCase)) "Unexpected temporary cleanup path."
        Remove-Item -Recurse -Force -LiteralPath $resolvedTemporary
    }
}

Write-Host "Current protocol 0.4.2 MCP tests passed: common opaque hidden feedback, condition tool separation, checked analysis, compact verified handles, host-only approval, atomic apply/replay, and minimized audit."
