#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""rs-lz 端到端基线测量（DEMO 全量门禁的前置工具）

对目录内每个 .lz：
  1) `lang-zone <f>.lz --emit=rs-lz` -> 得到 Rust 源（stdout；回执走 stderr）
  2) rustc 编译该 Rust 源（--extern lz_builtins / -L dependency=<deps>）
  3) 运行产物（限时）
按 EMIT_FAIL / RUSTC_FAIL / RUN_FAIL / OK 四类记账，输出 Markdown + JSON。

用法（在仓库根执行）：
  python div-tools/rslz_demo_baseline.py \
      --demo-dir DEMO/01_basics \
      --out Reports/rslz-demo-baseline.md \
      --rlib target/r1fresh/debug/liblz_builtins.rlib \
      --deps target/r1fresh/debug/deps

环境变量 LZ_RUSTC 指定 rustc（本机钉版 gnu 缺席时须指向可用工具链）。
"""
import argparse
import json
import os
import re
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


def find_bin() -> Path:
    for rel in ("target/debug/lang-zone.exe", "target/debug/lang-zone"):
        p = ROOT / rel
        if p.is_file():
            return p
    raise SystemExit("找不到 lang-zone 可执行文件（先 cargo build --bin lang-zone）")


def first_error_code(text: str) -> str:
    m = re.search(r"error(?:\[(E\d{4})\])?", text)
    if not m:
        return ""
    code = m.group(1) or ""
    line = next((l for l in text.splitlines() if l.startswith("error")), "")
    return (f"{code}: {line}" if code else line)[:200]


def run_one(bin_path: Path, src: Path, work: Path, rlib: Path, deps: Path, rustc: str,
            mode: str = "rs-lz", fast: bool = False):
    rec = {"file": src.name, "category": "", "detail": ""}
    if mode == "native":
        # native 路径：`lang-zone <f>.lz` 在源文件旁产出 .rs（不打印源码）→ rustc → run。
        # 先把输入复制进 work，避免把产物写进 DEMO/。
        local = work / src.name
        local.write_text(src.read_text(encoding="utf-8"), encoding="utf-8")
        emit = subprocess.run(
            [str(bin_path), str(local)],
            capture_output=True, text=True, encoding="utf-8", errors="replace", timeout=180,
        )
        if emit.returncode != 0:
            rec["category"] = "EMIT_FAIL"
            rec["detail"] = first_error_code(emit.stderr)
            return rec
        rs = local.with_suffix(".rs")
    else:
        emit = subprocess.run(
            [str(bin_path), str(src), "--emit=rs-lz"],
            capture_output=True, text=True, encoding="utf-8", errors="replace", timeout=180,
        )
        if emit.returncode != 0:
            rec["category"] = "EMIT_FAIL"
            err = emit.stderr
            rec["detail"] = ("probe/self-check: " if "自检" in err else "") + first_error_code(err)
            return rec
        rs = work / (src.stem + ".rs")
        rs.write_text(emit.stdout, encoding="utf-8")
    if not rs.is_file():
        rec["category"] = "EMIT_FAIL"
        rec["detail"] = "无 .rs 产物"
        return rec
    exe = work / (src.stem + ".exe")
    if fast:
        # 快档：只做类型检查（--emit=metadata），不链接不运行。
        # OK = TYPECHECK_OK，用于按族收敛时的快速判据；收口轮仍跑全档。
        rmeta = work / (src.stem + ".rmeta")
        build = subprocess.run(
            [rustc, "--edition", "2021", "--emit=metadata", str(rs),
             "--extern", f"lz_builtins={rlib}", "-L", f"dependency={deps}",
             "-o", str(rmeta)],
            capture_output=True, text=True, encoding="utf-8", errors="replace", timeout=300,
        )
        if build.returncode != 0:
            rec["category"] = "RUSTC_FAIL"
            rec["detail"] = first_error_code(build.stderr)
        else:
            rec["category"] = "OK"
            rec["detail"] = "typecheck-only"
        return rec
    build = subprocess.run(
        [rustc, "--edition", "2021", str(rs),
         "--extern", f"lz_builtins={rlib}", "-L", f"dependency={deps}",
         "-o", str(exe)],
        capture_output=True, text=True, encoding="utf-8", errors="replace", timeout=300,
    )
    if build.returncode != 0:
        rec["category"] = "RUSTC_FAIL"
        rec["detail"] = first_error_code(build.stderr)
        return rec
    try:
        run = subprocess.run([str(exe)], capture_output=True, text=True,
                             encoding="utf-8", errors="replace", timeout=60)
        if run.returncode != 0:
            rec["category"] = "RUN_FAIL"
            rec["detail"] = f"exit={run.returncode}"
        else:
            rec["category"] = "OK"
    except subprocess.TimeoutExpired:
        rec["category"] = "RUN_FAIL"
        rec["detail"] = "timeout(60s)"
    return rec


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--demo-dir", default="DEMO/01_basics")
    ap.add_argument("--out", default="Reports/rslz-demo-baseline.md")
    ap.add_argument("--rlib", default="")
    ap.add_argument("--deps", default="")
    ap.add_argument("--limit", type=int, default=0)
    ap.add_argument("--mode", choices=["rs-lz", "native"], default="rs-lz")
    ap.add_argument("--fast", action="store_true")
    args = ap.parse_args()

    bin_path = find_bin()
    rlib = Path(args.rlib) if args.rlib else Path(os.environ.get("LZ_BUILTINS_RLIB", ""))
    if not rlib.is_file():
        raise SystemExit(f"rlib 不存在: {rlib}（--rlib 或 LZ_BUILTINS_RLIB）")
    deps = Path(args.deps) if args.deps else rlib.parent / "deps"
    if not deps.is_dir():
        raise SystemExit(f"deps 目录不存在: {deps}（先 scripts/prepare_lane_deps.ps1）")
    rustc = os.environ.get("LZ_RUSTC") or "rustc"

    files = sorted(p for p in (ROOT / args.demo_dir).glob("*.lz"))
    if args.limit:
        files = files[: args.limit]
    if not files:
        raise SystemExit(f"{args.demo_dir} 下没有 .lz")

    work = Path(tempfile.mkdtemp(prefix="lz_rslz_baseline_"))
    records = []
    for i, f in enumerate(files, 1):
        try:
            rec = run_one(bin_path, f, work, rlib, deps, rustc, args.mode, args.fast)
        except subprocess.TimeoutExpired:
            rec = {"file": f.name, "category": "EMIT_FAIL", "detail": "timeout"}
        records.append(rec)
        print(f"[{i}/{len(files)}] {rec['category']:<10} {f.name} {rec['detail']}", flush=True)

    counts = {}
    for r in records:
        counts[r["category"]] = counts.get(r["category"], 0) + 1
    out = ROOT / args.out
    out.parent.mkdir(parents=True, exist_ok=True)
    lines = [
        "# rs-lz 端到端基线（DEMO 全量测量）",
        "",
        f"- 目录：`{args.demo_dir}`（{len(files)} 个 .lz） · 模式 `{args.mode}`",
        f"- rlib：`{rlib}`",
        f"- 判据：{args.mode} → rustc 编译 → 运行",
        f"- 汇总：" + "、".join(f"{k}={v}" for k, v in sorted(counts.items())),
        "",
        "| # | 文件 | 分类 | 首错/备注 |",
        "|---|---|---|---|",
    ]
    for i, r in enumerate(records, 1):
        lines.append(f"| {i} | {r['file']} | {r['category']} | {r['detail']} |")
    out.write_text("\n".join(lines) + "\n", encoding="utf-8")
    (out.with_suffix(".json")).write_text(
        json.dumps({"counts": counts, "records": records}, ensure_ascii=False, indent=2),
        encoding="utf-8")
    print("SUMMARY", counts)
    print("OUT", out)


if __name__ == "__main__":
    sys.exit(main())
