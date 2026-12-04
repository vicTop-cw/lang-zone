# 判据：T0r21.3.1 DEMO rs-lz 冒烟子测试（BUG-526 方向③）
# 真 cargo test 跑 demo_rslz_gate_smoke，全绿则 passed（exit 0），任一红则 failed（exit 1）
$ErrorActionPreference = "Continue"
$env:CARGO_TERM_COLOR = "never"

cargo test --test demo_rslz_gate -- demo_rslz_gate_smoke 2>&1 | Select-String -Pattern "test result|FAILED|panicked"
$rc = $LASTEXITCODE

if ($rc -eq 0) {
    Write-Output "T0r21.3.1-CHECK-PASSED"
    exit 0
} else {
    Write-Output "T0r21.3.1-CHECK-FAILED rc=$rc"
    exit 1
}
