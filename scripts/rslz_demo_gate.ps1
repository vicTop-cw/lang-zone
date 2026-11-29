# rs-lz DEMO 门禁（白名单棘轮）：DEMO/01_basics 全量 --emit=rs-lz 类型检查
#
# 用法：
#   powershell -NoProfile -ExecutionPolicy Bypass -File scripts/rslz_demo_gate.ps1
#   powershell ... -File scripts/rslz_demo_gate.ps1 -Update   # 明确修好一批后收紧白名单
#
# 判据：
#   1) 跑 div-tools/rslz_demo_baseline.py --fast（快档：--emit=metadatas 类型检查，不链接不运行）
#   2) 与 Reports/rslz-demo-allowlist.json 比对：
#        - 新增失败（白名单外） ⇒ FAIL（回归）
#        - 白名单内已变 OK ⇒ 提示"可收紧"，-Update 时自动移除
#   3) 退出码：0 = 无回归；1 = 有回归
#
# 环境前提：
#   - cargo build -p lz_builtins（当前工具链）
#   - scripts/prepare_lane_deps.ps1 -Profile <lane>\debug（shim 布局合成 deps/）
#   - $env:RUSTUP_TOOLCHAIN / $env:LZ_RUSTC（本机钉版 gnu 缺席时）
param(
    [switch]$Update,
    [string]$Rlib = "target/r1fresh/debug/liblz_builtins.rlib",
    [string]$Deps = "target/r1fresh/debug/deps",
    [string]$Allowlist = "div-tools/rslz-demo-allowlist.json"
)
$ErrorActionPreference = "Continue"
$Root = Split-Path -Parent (Split-Path -Parent $MyInvocation.MyCommand.Path)
Push-Location $Root
try {
    if (-not (Test-Path $Rlib)) { Write-Host "[GATE] rlib 不存在：$Rlib（先 cargo build -p lz_builtins）" -ForegroundColor Red; exit 1 }
    if (-not (Test-Path $Deps)) { Write-Host "[GATE] deps 不存在：$Deps（先 scripts/prepare_lane_deps.ps1）" -ForegroundColor Red; exit 1 }
    $env:LZ_BUILTINS_RLIB = (Resolve-Path $Rlib).Path
    $out = "Reports/rslz-demo-gate-latest.md"
    python "$Root\div-tools\rslz_demo_baseline.py" --mode rs-lz --fast --demo-dir DEMO/01_basics --out $out --rlib $Rlib --deps $Deps | Out-Null
    $json = [System.IO.Path]::ChangeExtension((Join-Path $Root $out), ".json")
    if (-not (Test-Path $json)) { Write-Host "[GATE] 未产出 $json" -ForegroundColor Red; exit 1 }
    $data = Get-Content $json -Raw -Encoding UTF8 | ConvertFrom-Json
    $failed = @($data.records | Where-Object { $_.category -ne "OK" } | ForEach-Object { [string]$_.file })
    # PS 5.1：ConvertFrom-Json 对 JSON 数组返回单个 Object[]，外层再 @() 会变成「1 个元素的数组」，
    # 必须逐元素展开后再收集，否则白名单恒为 1 条、所有失败都被判成回归。
    $allow = @()
    if (Test-Path (Join-Path $Root $Allowlist)) {
        $parsed = Get-Content (Join-Path $Root $Allowlist) -Raw -Encoding UTF8 | ConvertFrom-Json
        $allow = @($parsed | ForEach-Object { [string]$_ })
    }
    $newFails = @($failed | Where-Object { $allow -notcontains $_ })
    $fixed = @($allow | Where-Object { $failed -notcontains $_ })
    Write-Host ("[GATE] 失败 {0} / 白名单 {1}" -f $failed.Count, $allow.Count)
    if ($fixed.Count -gt 0) { Write-Host ("[GATE] 已修复（可收紧白名单）：" + ($fixed -join ", ")) -ForegroundColor Green }
    if ($newFails.Count -gt 0) {
        Write-Host ("[GATE] 新增失败（回归）：" + ($newFails -join ", ")) -ForegroundColor Red
        exit 1
    }
    if ($Update) {
        $allowNew = @($failed | Sort-Object)
        ConvertTo-Json -InputObject $allowNew | Set-Content (Join-Path $Root $Allowlist) -Encoding UTF8
        Write-Host ("[GATE] 白名单已收紧至 {0} 条 -> {1}" -f $allowNew.Count, $Allowlist) -ForegroundColor Yellow
    }
    exit 0
} finally {
    Pop-Location
}
