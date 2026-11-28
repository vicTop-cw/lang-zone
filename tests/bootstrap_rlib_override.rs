//! T0r21 回归锁：自举链 lz_builtins rlib 候选解析
//!
//! 背景（本机实测复现）：`--emit=rs-lz`/`--emit=ir-lz`/`--emit=lex-lz` 共用的
//! `run_recursive_selfcheck` 通过 `probe_builtins_link()` 选 rlib，而旧实现：
//!   1. 只扫目录、从不读 `LZ_BUILTINS_RLIB` —— 该变量是 `builtins_rlib_path()`
//!      文档承诺的最高优先级覆盖，env 明确指向可用 rlib 时仍报
//!      “未找到与当前 rustc 兼容的 lz_builtins .rlib”（本机 shim 布局必现）；
//!   2. 候选只认 `liblz_builtins-<hash>.rlib`，把 `probe_rlib()` 的一等候选
//!      **无哈希 profile 根 rlib** 排除在外（shim 布局下 deps/ 整个缺席、
//!      只剩这一份）；
//!   3. `deps_dir_for()` 只看 rlib 同级 `deps/`，而 shim 布局的 rlib 在
//!      `build/<crate>/<hash>/out/`，真正的 deps/ 在上溯 3 级的 profile 目录。
//!
//! 判据用**真链路**：跑 `lzc --emit=rs-lz <tmp>.lz`，退出码 0 且 stdout 含
//! `fn main` 即说明 probe 找到可用 rlib、自检编译与运行全通。
//!
//! 跳过条件（环境而非代码）：既无 `LZ_BUILTINS_RLIB`，profile 下也找不到
//! `liblz_builtins.rlib`（例如只跑了 `cargo test` 未构建 builtins 的车道）。

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn bin() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_lang-zone"))
}

fn profile_dir_from_bin() -> Option<PathBuf> {
    let exe = bin();
    let dir = exe.parent()?.to_path_buf();
    if dir.file_name().map_or(false, |n| n == "deps") {
        dir.parent().map(|p| p.to_path_buf())
    } else {
        Some(dir)
    }
}

fn find_rlib() -> Option<PathBuf> {
    if let Ok(p) = std::env::var("LZ_BUILTINS_RLIB") {
        let p = PathBuf::from(p);
        if p.is_file() {
            return Some(p);
        }
    }
    let profile = profile_dir_from_bin()?;
    // 无哈希 profile 根 rlib（shim 布局唯一形态）
    let direct = profile.join("liblz_builtins.rlib");
    if direct.is_file() {
        return Some(direct);
    }
    // 标准布局：deps/liblz_builtins-<hash>.rlib
    let deps = profile.join("deps");
    if let Ok(rd) = fs::read_dir(&deps) {
        for e in rd.flatten() {
            let name = e.file_name().to_string_lossy().to_string();
            if name.starts_with("liblz_builtins-") && name.ends_with(".rlib") {
                return Some(e.path());
            }
        }
    }
    None
}

/// shim 布局没有 `deps/`：把 profile 下的全部 rlib 汇总到 `<profile>/deps`
/// （与 `scripts/prepare_lane_deps.ps1` 同口径，只为让 `-L dependency=` 可解析）。
fn ensure_flat_deps(rlib: &Path) -> bool {
    let Some(parent) = rlib.parent() else {
        return false;
    };
    let deps = parent.join("deps");
    if deps.is_dir() {
        return true;
    }
    // 只有无哈希根 rlib 才需要合成；deps/ 里的 rlib 本身已就位
    let Some(profile) = parent.parent().filter(|_| parent.join("liblz_builtins.rlib").is_file())
    else {
        return false;
    };
    if fs::create_dir_all(&deps).is_err() {
        return false;
    }
    let mut copied = 0usize;
    let mut stack = vec![profile.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let Ok(rd) = fs::read_dir(&dir) else { continue };
        for e in rd.flatten() {
            let p = e.path();
            if p.is_dir() {
                if p != deps {
                    stack.push(p);
                }
            } else if p.extension().map_or(false, |x| x == "rlib") {
                if let Some(name) = p.file_name() {
                    let _ = fs::copy(&p, deps.join(name));
                    copied += 1;
                }
            }
        }
    }
    copied > 0
}

#[test]
fn rs_lz_emit_succeeds_with_env_rlib_override() {
    let Some(rlib) = find_rlib() else {
        eprintln!(
            "[skip] 找不到 lz_builtins rlib（先 `cargo build -p lz_builtins` 或设 LZ_BUILTINS_RLIB）"
        );
        return;
    };
    if !ensure_flat_deps(&rlib) {
        eprintln!(
            "[skip] rlib 同级缺 deps/ 且无法合成（{}）",
            rlib.parent().unwrap_or(Path::new(".")).display()
        );
        return;
    }
    let work = std::env::temp_dir().join("lz_rs_lz_rlib_override");
    let _ = fs::remove_dir_all(&work);
    fs::create_dir_all(&work).expect("create work dir");
    let src = work.join("probe.lz");
    fs::write(
        &src,
        "def main() =\n    print(\"rlib override ok\")\n",
    )
    .expect("write input lz");

    let out = Command::new(bin())
        .arg(&src)
        .arg("--emit=rs-lz")
        .env("LZ_BUILTINS_RLIB", &rlib)
        .output()
        .expect("run lang-zone --emit=rs-lz");
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    let _ = fs::remove_dir_all(&work);

    assert!(
        out.status.success(),
        "--emit=rs-lz 失败（probe 未认 env 覆盖 rlib？）:\nSTDERR:\n{}\nSTDOUT(head):\n{}",
        stderr,
        stdout.chars().take(400).collect::<String>()
    );
    assert!(
        stdout.contains("fn main"),
        "产物缺 `fn main`（自检链没跑到 codegen？）:\nSTDOUT(head):\n{}",
        stdout.chars().take(400).collect::<String>()
    );
    assert!(
        !stderr.contains("未找到与当前 rustc 兼容"),
        "probe 仍报找不到兼容 rlib（T0r21 回归）:\n{}",
        stderr
    );
}
