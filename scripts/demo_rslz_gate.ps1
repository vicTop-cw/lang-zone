# 批量扫描 DEMO/01_basics 的 rs-lz 端到端通过率
# 对每个 .lz：lang-zone --emit=rs-lz -> 产物 .rs -> rustc -> 运行
# 输出 OK / FAIL_NATIVE_OK / BOTH_FAIL 三类
$ErrorActionPreference = "Continue"
$bin = "target\debug\lang-zone.exe"
$work = "temp\demo_rslz_gate"
$rlib = "target\debug\deps\liblz_builtins-ac8015e493b1317f.rlib"
# 动态找最新 rlib
$rlibItem = Get-ChildItem target\debug\deps\liblz_builtins-*.rlib -ErrorAction SilentlyContinue | Sort-Object LastWriteTime -Descending | Select-Object -First 1
if ($rlibItem) { $rlib = $rlibItem.FullName }
$deps = "target\debug\deps"

Remove-Item -Recurse -Force $work -ErrorAction SilentlyContinue
New-Item -ItemType Directory -Force -Path $work | Out-Null

$ok = 0; $failNativeOk = 0; $bothFail = 0
$failList = @()
Get-ChildItem DEMO\01_basics -Filter *.lz | ForEach-Object {
    $name = $_.BaseName
    $sub = Join-Path $work $name
    New-Item -ItemType Directory -Force -Path $sub | Out-Null
    $lzc = Join-Path $sub "$name.lz"
    Copy-Item $_.FullName $lzc

    # 原生路径
    $nativeOk = $false
    & $bin $lzc *> (Join-Path $sub "native.log")
    if ($LASTEXITCODE -eq 0) { $nativeOk = $true }

    # rs-lz 路径
    & $bin $lzc --emit=rs-lz *> (Join-Path $sub "rslz.log")
    $lzrs = Join-Path $sub "${name}.rs"
    # rs-lz 产物可能命名为 <name>.rs 或 <name>_lz.rs
    if (-not (Test-Path $lzrs)) { $lzrs = Join-Path $sub "${name}_lz.rs" }
    $rslzOk = $false
    if (Test-Path $lzrs) {
        $exe = Join-Path $sub "$name.exe"
        & rustc --edition 2021 $lzrs --extern "lz_builtins=$rlib" -L "dependency=$deps" -o $exe *> (Join-Path $sub "rustc.log")
        if ($LASTEXITCODE -eq 0 -and (Test-Path $exe)) {
            & $exe *> (Join-Path $sub "run.log")
            if ($LASTEXITCODE -eq 0) { $rslzOk = $true }
        }
    }
    if ($rslzOk) { $ok++ }
    elseif ($nativeOk) { $failNativeOk++; $failList += $name }
    else { $bothFail++ }
}
Write-Output "=== DEMO/01_basics rs-lz 端到端 ==="
Write-Output "TOTAL=$($ok + $failNativeOk + $bothFail) RSLZ_OK=$ok RSLZ_FAIL_NATIVE_OK=$failNativeOk BOTH_FAIL=$bothFail"
Write-Output "FAIL_NATIVE_OK 清单: $($failList -join ', ')"
