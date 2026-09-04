$ErrorActionPreference = 'Stop'

function Assert-Anvl([bool]$Condition, [string]$Message) {
    if (-not $Condition) { throw $Message }
}

function Get-AnvlSha256([string]$Path) {
    'sha256:' + (Get-FileHash -LiteralPath $Path -Algorithm SHA256).Hash.ToLowerInvariant()
}

function Assert-AnvlNativeArchitecture {
    param($Manifest, [ValidateSet('x86_64','aarch64')][string]$ExpectedHost, [string]$Commit)
    $expected = if ($ExpectedHost -ceq 'aarch64') {
        @{ runner = 'ARM64'; uname = 'aarch64'; rustc = 'aarch64-unknown-linux-gnu'; worker = 'ARM aarch64' }
    } else {
        @{ runner = 'X64'; uname = 'x86_64'; rustc = 'x86_64-unknown-linux-gnu'; worker = 'x86-64' }
    }
    Assert-Anvl ($Manifest.schema -ceq 'anvl-native-architecture/1') 'Wrong architecture-manifest schema.'
    Assert-Anvl ($Manifest.host_id -ceq $ExpectedHost) 'Wrong architecture host id.'
    Assert-Anvl ($Manifest.repository -ceq 'hereswilson/ANVL' -and $Manifest.repository_private -eq $true) 'Evidence is not bound to the approved private repository.'
    Assert-Anvl ($Commit -cmatch '^[0-9a-f]{40}$' -and $Manifest.commit -ceq $Commit) 'Architecture evidence is not bound to the exact commit.'
    Assert-Anvl ($Manifest.runner_arch -ceq $expected.runner) 'Runner architecture disagrees with the expected host.'
    Assert-Anvl ($Manifest.uname_machine -ceq $expected.uname) 'Kernel architecture disagrees with the expected host.'
    Assert-Anvl ($Manifest.rustc_host -ceq $expected.rustc) 'Rust host triple disagrees with the expected host.'
    Assert-Anvl ([string]$Manifest.worker_file -cmatch [regex]::Escape($expected.worker)) 'Native worker architecture disagrees with the expected host.'
    Assert-Anvl ($Manifest.qemu_aarch64_binfmt -eq $false) 'QEMU aarch64 binfmt cannot participate in counted native evidence.'
    foreach ($field in @('runner_image','runner_image_version','kernel','cpu_model','virtualization')) {
        Assert-Anvl (-not [string]::IsNullOrWhiteSpace([string]$Manifest.$field)) "Architecture evidence omits $field."
    }
}

function Get-AnvlArtifactRecord {
    param([string]$Path, [ValidateSet('restricted-core','component')][string]$Projection)
    $manifestPath = Join-Path $Path 'manifest.json'
    Assert-Anvl (Test-Path -LiteralPath $manifestPath -PathType Leaf) "Missing artifact manifest: $Path"
    $manifest = Get-Content -Raw -LiteralPath $manifestPath | ConvertFrom-Json
    $schema = if ($Projection -ceq 'component') { 'anvl-m2-component-artifact/0.1' } else { 'anvl-m2-artifact/0.1' }
    Assert-Anvl ($manifest.schema -ceq $schema -and $manifest.projection -ceq $Projection) "Wrong $Projection artifact contract."
    $bindings = [ordered]@{}
    foreach ($binding in $manifest.bindings.PSObject.Properties) {
        $file = Join-Path $Path $binding.Name
        Assert-Anvl (Test-Path -LiteralPath $file -PathType Leaf) "Missing bound artifact role: $($binding.Name)"
        Assert-Anvl ($binding.Value.sha256 -ceq (Get-AnvlSha256 $file)) "Changed artifact role: $($binding.Name)"
        Assert-Anvl ($binding.Value.bytes -eq ([IO.FileInfo]$file).Length) "Wrong artifact length: $($binding.Name)"
        $bindings[$binding.Name] = $binding.Value.sha256
    }
    $semanticRoles = if ($Projection -ceq 'component') {
        @('source','semantic_graph','core_ssa','target','profile','interface','dependency_lock','compiler_configuration','environment','debug','semantic_core','wit','adapter','adapter_configuration','payload')
    } else {
        @('source','semantic_graph','core_ssa','target','profile','interface','dependency_lock','compiler_configuration','environment','debug','payload')
    }
    foreach ($role in $semanticRoles) { Assert-Anvl ($bindings.Contains($role)) "Missing semantic role: $role" }
    $semanticBindings = [ordered]@{}
    foreach ($role in $semanticRoles) { $semanticBindings[$role] = $bindings[$role] }
    [pscustomobject]@{
        projection = $Projection
        manifest_sha256 = Get-AnvlSha256 $manifestPath
        payload_sha256 = $bindings.payload
        specification_graph_hash = $manifest.specification_graph_hash
        semantic_configuration_hash = $manifest.semantic_configuration_hash
        semantic_roles = [pscustomobject]$semanticBindings
    }
}

function New-AnvlBuildRecord {
    param(
        [ValidateSet('x86_64','aarch64')][string]$BuilderHost,
        [string]$Commit,
        $Architecture,
        [string]$CoreDirectory,
        [string]$ComponentDirectory
    )
    Assert-AnvlNativeArchitecture -Manifest $Architecture -ExpectedHost $BuilderHost -Commit $Commit
    [pscustomobject]@{
        schema = 'anvl-portable-build-record/1'
        commit = $Commit
        builder_host = $BuilderHost
        architecture = $Architecture
        core = Get-AnvlArtifactRecord -Path $CoreDirectory -Projection restricted-core
        component = Get-AnvlArtifactRecord -Path $ComponentDirectory -Projection component
    }
}

function Test-AnvlBuildPair {
    param([object[]]$Records)
    Assert-Anvl ($Records.Count -eq 2) 'Exactly two builder records are required.'
    $byHost = @{}
    foreach ($record in $Records) {
        Assert-Anvl ($record.schema -ceq 'anvl-portable-build-record/1') 'Wrong build-record schema.'
        Assert-Anvl (-not $byHost.ContainsKey($record.builder_host)) 'Duplicate builder record.'
        $byHost[$record.builder_host] = $record
    }
    Assert-Anvl ($byHost.ContainsKey('x86_64') -and $byHost.ContainsKey('aarch64')) 'Both native builders are required.'
    $left, $right = $byHost.x86_64, $byHost.aarch64
    Assert-Anvl ($left.commit -ceq $right.commit) 'Builder commits differ.'
    foreach ($projection in @('core','component')) {
        $leftRoles = $left.$projection.semantic_roles.PSObject.Properties
        $rightRoles = $right.$projection.semantic_roles.PSObject.Properties
        Assert-Anvl ((@($leftRoles.Name) -join ',') -ceq (@($rightRoles.Name) -join ',')) "Builder $projection semantic-role sets differ."
        foreach ($role in $leftRoles) {
            Assert-Anvl ($role.Value -ceq $right.$projection.semantic_roles.($role.Name)) "Builder $projection semantic role differs: $($role.Name)"
        }
    }
    [pscustomobject]@{
        schema = 'anvl-portable-build-pair/1'; status = 'semantic-builds-identical'; commit = $left.commit
        builders = @('x86_64','aarch64'); core_payload_sha256 = $left.core.payload_sha256
        component_payload_sha256 = $left.component.payload_sha256
        specification_graph_hash = $left.core.specification_graph_hash
        semantic_configuration_hash = $left.core.semantic_configuration_hash
    }
}

function Test-AnvlCrossingMatrix {
    param([string]$Commit, $BuildPair, [object[]]$Results)
    Assert-Anvl ($BuildPair.status -ceq 'semantic-builds-identical' -and $BuildPair.commit -ceq $Commit) 'Invalid build pair.'
    Assert-Anvl ($Results.Count -eq 4) 'Exactly four crossing results are required.'
    $expectedCells = @('x86_64/x86_64','x86_64/aarch64','aarch64/x86_64','aarch64/aarch64')
    $seen = @{}
    foreach ($result in $Results) {
        Assert-Anvl ($result.schema -ceq 'anvl-portable-cross-result/1' -and $result.status -ceq 'passed') 'A crossing cell did not pass.'
        Assert-Anvl ($result.commit -ceq $Commit) 'Crossing cell commit differs.'
        $cell = "$($result.builder_host)/$($result.runtime_host)"
        Assert-Anvl ($cell -cin $expectedCells -and -not $seen.ContainsKey($cell)) 'Unexpected or duplicate crossing cell.'
        $seen[$cell] = $true
        Assert-Anvl ($result.core_payload_sha256 -ceq $BuildPair.core_payload_sha256) 'Crossing cell used the wrong Core subject.'
        Assert-Anvl ($result.component_payload_sha256 -ceq $BuildPair.component_payload_sha256) 'Crossing cell used the wrong Component subject.'
        $names = if ($result.oracles -is [Collections.IDictionary]) {
            @($result.oracles.Keys | Sort-Object)
        } else {
            @($result.oracles.PSObject.Properties | ForEach-Object Name | Sort-Object)
        }
        Assert-Anvl (($names -join ',') -ceq 'independent,source,ssa,wasmi,wasmtime') 'Crossing cell has incomplete oracle coverage.'
        $observations = if ($result.oracles -is [Collections.IDictionary]) {
            @($result.oracles.Values)
        } else {
            @($result.oracles.PSObject.Properties | ForEach-Object Value)
        }
        Assert-Anvl ($observations.Count -eq 5 -and @($observations | Sort-Object -Unique).Count -eq 1) 'Crossing oracles disagree.'
        Assert-Anvl ($result.component_wasmtime -ceq $observations[0]) 'Component observation disagrees with the complete oracle.'
    }
    foreach ($cell in $expectedCells) { Assert-Anvl ($seen.ContainsKey($cell)) "Missing crossing cell: $cell" }
    [pscustomobject]@{ schema = 'anvl-portable-crossing-matrix/1'; status = 'complete-four-cell-agreement'; commit = $Commit; cells = 4; observation_sha256 = $Results[0].component_wasmtime }
}

function Test-AnvlPortabilityWorkflow([string]$Path) {
    Assert-Anvl (Test-Path -LiteralPath $Path -PathType Leaf) 'Missing M2 portability workflow.'
    $text = Get-Content -Raw -LiteralPath $Path
    foreach ($token in @(
        'workflow_dispatch:', 'permissions:', 'contents: read', 'ubuntu-24.04', 'ubuntu-24.04-arm',
        'persist-credentials: false', 'timeout-minutes:', 'cancel-in-progress: true',
        'sudo apt-get update', 'sudo apt-get install --yes bubblewrap apparmor-profiles apparmor-utils',
        'bwrap-userns-restrict', 'apparmor_parser -r',
        'actions/checkout@de0fac2e4500dabe0009e67214ff5f5447ce83dd',
        'actions/upload-artifact@043fb46d1a93c77aae656e7c1c64a875d1fc6a0a',
        'actions/download-artifact@3e5f45b2cfb9172054b4087a40e8e0b5a5461e7c',
        'x86_64/x86_64', 'x86_64/aarch64', 'aarch64/x86_64', 'aarch64/aarch64',
        'implementation-check.ps1', 'run-cross.ps1', 'run-arm-containment.ps1', 'containment_status'
    )) { Assert-Anvl ($text.Contains($token, [StringComparison]::Ordinal)) "Workflow omits required control: $token" }
    foreach ($forbidden in @('pull_request:', 'push:', 'schedule:', 'contents: write', '${{ secrets.', 'attest-build-provenance', 'not-yet-attempted', '@v4', '@v5', '@v6', '@v7', '@v8')) {
        Assert-Anvl (-not $text.Contains($forbidden, [StringComparison]::Ordinal)) "Workflow contains forbidden trigger, authority, claim, or moving pin: $forbidden"
    }
}

function Assert-AnvlImplementationRecord {
    param($Record, [string]$RepositoryRoot)
    Assert-Anvl ($Record.schema -ceq 'anvl-portable-hardware-implementation-results/1' -and $Record.task_id -ceq 'M2-006') 'Wrong M2-006 implementation record.'
    Assert-Anvl ($Record.status -ceq 'local-workflow-ready-no-remote-run') 'Local implementation record falsely claims remote evidence.'
    Assert-Anvl ($Record.remote_repository_created -eq $false -and $Record.remote_run_started -eq $false) 'Local implementation record falsely claims external work.'
    Assert-Anvl ($Record.authority.decision -ceq '0043' -and $Record.authority.owner_approved) 'Decision 0043 approval is absent.'
    foreach ($input in $Record.input_hashes.PSObject.Properties) {
        $path = Join-Path $RepositoryRoot $input.Name
        Assert-Anvl (Test-Path -LiteralPath $path -PathType Leaf) "Missing implementation input: $($input.Name)"
        Assert-Anvl ($input.Value -ceq (Get-AnvlSha256 $path)) "Stale implementation input: $($input.Name)"
    }
    Assert-Anvl ($Record.tests.fail_first_observed -and $Record.tests.architecture_mutations_detected -ge 7 -and $Record.tests.crossing_mutations_detected -ge 3) 'TDD/mutation record is incomplete.'
}
