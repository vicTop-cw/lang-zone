#!/bin/bash
# 批量 rs-lz 差分扫描（本轮 iter-18:00 新增）
# 用法: bash scripts/rslz_batch_sweep.sh <outdir> [glob-dir...]
# 对每个 .lz：
#  1) native:  lang-zone <p> -> <p>.rs（快照 _native.rs）
#  2) rs-lz:   lang-zone <p> --emit=rs-lz -> stdout 里的全量 Rust（去掉 Generated 行）
#  3) 两者各自 rustc 编译并运行，比对 stdout（真正跑，不看字符串）
# 输出 TSV: status  probe  detail
set -u
RUSTC="/mnt/c/Users/Administrator/.cargo/bin/rustc.exe"
BIN=./target/debug/lang-zone.exe
RLIB=target/debug/liblz_builtins.rlib
DEPS=target/debug/deps
OUT="${1:-temp/rslz_sweep}"
shift || true
mkdir -p "$OUT"
RES="$OUT/results.tsv"
: > "$RES"

sweep_one() {
  local P="$1"
  local BASE H DIR NRS LRS NEXE LEXE NOUT LOUT D
  BASE="${P%.lz}"
  H=$(echo -n "$P" | md5sum | cut -c1-12)
  D="$OUT/$H"
  mkdir -p "$D"
  NRS="$D/native.rs"
  LRS="$D/lz.rs"
  NEXE="$D/native.exe"
  LEXE="$D/lz.exe"

  # native
  "$BIN" "$P" >/dev/null 2>&1
  if [ -f "$BASE.rs" ]; then cp "$BASE.rs" "$NRS"; else echo -e "SKIP_NATIVE\t$P\tno .rs emitted"; return; fi

  # rs-lz（全量在 stdout）
  "$BIN" "$P" --emit=rs-lz 2>/dev/null | grep -v '^Generated' > "$LRS"
  if [ ! -s "$LRS" ]; then echo -e "SKIP_LZ\t$P\tempty rs-lz output"; return; fi

  # 编译 native
  if ! "$RUSTC" --edition 2021 "$NRS" --crate-name probe --extern lz_builtins="$RLIB" -L dependency="$DEPS" -o "$NEXE" >"$D/native.compile.log" 2>&1; then
    echo -e "NATIVE_NOCOMPILE\t$P\tnative rustc failed (corpus issue)"; return
  fi
  # 编译 rs-lz
  if ! "$RUSTC" --edition 2021 "$LRS" --crate-name probe_lz --extern lz_builtins="$RLIB" -L dependency="$DEPS" -o "$LEXE" >"$D/lz.compile.log" 2>&1; then
    ERR=$(grep -E '^error' "$D/lz.compile.log" | head -2 | tr '\n' ' ' | cut -c1-220)
    echo -e "LZ_NOCOMPILE\t$P\t$ERR"; return
  fi

  NOUT=$("$NEXE" 2>&1)
  LOUT=$("$LEXE" 2>&1)
  if [ "$NOUT" = "$LOUT" ]; then
    echo -e "MATCH\t$P\t"
  else
    D2=$(diff <(printf '%s\n' "$NOUT") <(printf '%s\n' "$LOUT") | head -4 | tr '\n' '|' | cut -c1-220)
    echo -e "MISMATCH\t$P\t$D2"
  fi
}

export -f sweep_one
export BIN RUSTC RLIB DEPS OUT

FILES=$( (for g in "$@"; do [ -d "$g" ] && find "$g" -name '*.lz' -type f; done) | sort )
echo "[sweep] $(echo "$FILES" | wc -l) probes"

echo "$FILES" | xargs -P 4 -I{} bash -c 'sweep_one "$@"' _ {} >> "$RES" 2>/dev/null

echo "=== SUMMARY ==="
cut -f1 "$RES" | sort | uniq -c | sort -rn
echo "=== FAILURES ==="
grep -E '^(LZ_NOCOMPILE|MISMATCH|NATIVE_NOCOMPILE)' "$RES" || echo "(none)"