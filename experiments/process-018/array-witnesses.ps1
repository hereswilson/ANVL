param([switch]$InjectForwardOverlap)
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest

# Research falsifiers only: host models, not ANVL or foreign-language execution.
function Assert-Equal($Actual, $Expected, [string]$Case) {
    if ($Actual -cne $Expected) { throw "$Case expected [$Expected], got [$Actual]" }
}

[double]$a = 9007199254740992
[double]$b = 1
[double]$c = -9007199254740992
[double]$left = ($a + $b) + $c
[double]$right = $a + ($b + $c)
Assert-Equal $left 0.0 'binary64 left'
Assert-Equal $right 1.0 'binary64 right'
'PASS binary64: left=0; regrouped=1'

function Add-I8([int]$X, [int]$Y) {
    $sum = $X + $Y
    if ($sum -lt -128 -or $sum -gt 127) { throw 'modeled i8 overflow' }
    return $sum
}
$overflow = $false
try { $null = Add-I8 (Add-I8 127 1) -1 }
catch {
    if ($_.Exception.Message -cne 'modeled i8 overflow') { throw }
    $overflow = $true
}
Assert-Equal $overflow $true 'checked i8 first addition'
Assert-Equal (Add-I8 127 (Add-I8 1 -1)) 127 'checked i8 regrouped'
'PASS checked i8 model: left=overflow; regrouped=127'

$original = @(1, 2, 3, 4, 5)
$updated = $original.Clone()
for ($i = 1; $i -le 3; $i++) {
    if ($InjectForwardOverlap) {
        $updated[$i] = $updated[$i - 1] + $updated[$i + 1]
    } else {
        $updated[$i] = $original[$i - 1] + $original[$i + 1]
    }
}
Assert-Equal ($updated -join ',') '1,4,6,8,5' 'overlap snapshot'
Assert-Equal ($original -join ',') '1,2,3,4,5' 'overlap unchanged input'
'PASS overlap snapshot: 1,4,6,8,5'

$bins = @(0, 0)
$staleWrites = @(0, 0)
foreach ($index in @(0, 1, 0)) {
    $bins[$index] += 3
    $staleWrites[$index] = 0 + 3
}
Assert-Equal ($bins -join ',') '6,3' 'scatter accumulation'
Assert-Equal ($staleWrites -join ',') '3,3' 'scatter stale-write control'
'PASS scatter model: accumulated=6,3; stale-writes=3,3'

$columnMajor = @(11, 21, 12, 22, 13, 23)
# Shape is 2x3; inspect logical row 1, column 0 using element strides.
$withStrides = $columnMajor[1 * 1 + 0 * 2]
$wrongRowMajor = $columnMajor[1 * 3 + 0]
Assert-Equal $withStrides 21 'descriptor stride model'
Assert-Equal $wrongRowMajor 22 'descriptor wrong-layout control'
'PASS layout model: stride-aware=21; wrong-layout=22'
'PASS all five registered boundary witnesses; no performance or runtime qualification.'
