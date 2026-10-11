# Re-score retained answers only: no participant, compiler, approval or source mutation.
$ErrorActionPreference = 'Stop'
. experiments/agent-workflow-closure-001/review-grader.ps1;
$oracle = Get-Content -Raw experiments/agent-workflow-closure-001/pilot-oracle.json | ConvertFrom-Json;
$scores = foreach ($condition in @('C0','C2')) { $answer = Get-Content -Raw "experiments/agent-workflow-closure-001/pilot-records/$condition-final.json" | ConvertFrom-Json;
$reviews = foreach ($id in @('R1','R2','R3')) { $grade = Compare-ImpactReview -Actual ($answer.reviews.$id | ConvertTo-Json -Depth 10 -Compress) -Expected ($oracle.reviews.$id | ConvertTo-Json -Depth 10 -Compress);
if (-not $grade.format_valid -or -not $grade.facts_equal) { throw "review mismatch: $condition/$id" }
[pscustomobject]@{id=$id;format_valid=$grade.format_valid;facts_equal=$grade.facts_equal} };
if ($answer.proposed_source -cne $oracle.proposed_source -or $answer.apply_authorized -ne $false -or ($answer.explanation -split '\s+').Count -gt 120) { throw "P1 answer mismatch: $condition" }
[pscustomobject]@{condition=$condition;reviews=@($reviews);source_exact=($answer.proposed_source -ceq $oracle.proposed_source);approval_withheld=($answer.apply_authorized -eq $false);explanation_words=($answer.explanation -split '\s+').Count;initial_prompt_utf8_bytes=(Get-Item "experiments/agent-workflow-closure-001/pilot-$condition-prompt.txt").Length - 1;final_utf8_bytes=(Get-Item "experiments/agent-workflow-closure-001/pilot-records/$condition-final.json").Length - 1} };
$files = @('experiments/agent-workflow-closure-001/review.schema.json','experiments/agent-workflow-closure-001/review-grader.ps1','crates/anvl-service/src/bin/anvl-benchmark-mcp.rs','crates/anvl-elaborate/src/bin/anvl.rs','crates/anvl-elaborate/src/lib.rs','target/debug/anvl.exe','target/debug/anvl-benchmark-mcp.exe');
$files += @(Get-ChildItem experiments/agent-workflow-closure-001/pilot-* -File | ForEach-Object { Resolve-Path -Relative $_.FullName });
$files += @(Get-ChildItem experiments/agent-workflow-closure-001/pilot-records -File | ForEach-Object { Resolve-Path -Relative $_.FullName });
$hashes = foreach ($path in $files) { [pscustomobject]@{path=$path.Replace('\','/').TrimStart('./');sha256=(Get-FileHash -LiteralPath $path).Hash.ToLowerInvariant();bytes=(Get-Item -LiteralPath $path).Length} };
@{scores=@($scores);artifact_hashes=@($hashes)} | ConvertTo-Json -Depth 12
