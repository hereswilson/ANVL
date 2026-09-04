$ErrorActionPreference = 'Stop'
. (Join-Path $PSScriptRoot '../portable-contract-001/test-contract.ps1')
Accept 'actual producer may exceed 4 MiB within the new 8 MiB producer-only cap' { param($f) Bind $f 'producer' ([byte[]]::new(8388608)) }
Reject 'producer remains bounded at 8 MiB' { param($f) Bind $f 'producer' ([byte[]]::new(8388609)) } 'input byte limit'
Reject 'source budget remains 4 MiB' { param($f) Bind $f 'source' ([byte[]]::new(4194305)) } 'input byte limit'
Reject 'total remains bounded even with the larger producer cap' {
    param($f)
    Bind $f 'producer' ([byte[]]::new(8388608))
    foreach ($role in @('source', 'core_ssa', 'debug')) { Bind $f $role ([byte[]]::new(4194304)) }
} 'total input byte limit'
Write-Host 'Producer-only budget extension: 4 controls passed; original corpus unchanged.'
