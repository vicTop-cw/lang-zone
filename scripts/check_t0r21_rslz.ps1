# 判据：T0r21 rs-lz 四条缺口收口验证（BUG-522/523/524/525）
# 真 cargo test 跑四条回归锁，全绿则 passed（exit 0），任一红则 failed（exit 1）
# 注意 cargo 只接受一个 TESTNAME 位置参数；多过滤词须置于 `--` 之后。
$ErrorActionPreference = "Continue"
$env:CARGO_TERM_COLOR = "never"

cargo test --test rs_lz_families -- m_assert_mixed_numeric_eq_promotes m_closure_return_uses_arc_dyn_fn m_user_struct_magic_method_clones_recv_and_args 2>&1 | Select-String -Pattern "test result|FAILED|panicked"
$rc1 = $LASTEXITCODE

cargo test --test lz_ir_bootstrap -- rs_lz_unannotated_param_defaults_i64 2>&1 | Select-String -Pattern "test result|FAILED|panicked"
$rc2 = $LASTEXITCODE

if ($rc1 -eq 0 -and $rc2 -eq 0) {
    Write-Output "T0r21-CHECK-PASSED"
    exit 0
} else {
    Write-Output "T0r21-CHECK-FAILED rc1=$rc1 rc2=$rc2"
    exit 1
}
