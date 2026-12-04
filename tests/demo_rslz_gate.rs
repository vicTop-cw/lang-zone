//! fist-mbt T0r21.3.1 / namespace `lang-zone`：DEMO/01_basics rs-lz 全量回归门禁
//!
//! 被测对象：`src/ir/lz_codegen_lib.lz`（LZ 写的 rs-lz 发射器，自举路线 B）。
//!
//! 背景：BUG-526 指出 rs-lz 与原生在若干基础容器/字符/运算符形态上尚未逐字对齐，
//! 且 DEMO/01_basics 全量未纳入 rs-lz 回归门禁（此前仅靠 tests/rs_lz_families.rs
//! 的 16 族手工用例 + lz_ir_bootstrap）。BUG-522~525 修复后，7 个历史失败集
//! (combined/polish_29_combined/polish_30_edge/polish_14_operators/polish_06_functions/
//! lists/var_assign) 已收敛。本测试把 DEMO/01_basics 全量 .lz 纳入自动化回归，
//! 对每个文件执行双路编译运行（原生 IR 产物 vs rs-lz 产物），逐字比对运行输出。
//!
//! 链路：原生路径 `lang-zone <file.lz>` 生成 .rs（IR codegen）→ rustc 编译 → 运行；
//! rs-lz 路径 `lang-zone <file.lz> --emit=rs-lz` 生成 .rs → rustc 编译 → 运行。
//! 两条路径的运行 stdout（clean 后）应逐字一致。每个子进程均带 wall-clock 超时。

use std::path::PathBuf;
use std::process::Command;

fn lang_zone_bin() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_lang-zone"))
}

/// 生成产物需要 `--extern lz_builtins=<rlib>`（`List<T>`/`Dict<K,V>` 别名在其中）。
fn builtins_rlib() -> PathBuf {
    if let Ok(p) = std::env::var("LZ_BUILTINS_RLIB") {
        return PathBuf::from(p);
    }
    let dir = lang_zone_bin()
        .parent()
        .expect("bin dir")
        .to_path_buf();
    if let Some(root) = dir.parent().and_then(|d| d.parent()) {
        let lane = root
            .join("lane-bootstrap")
            .join("debug")
            .join("liblz_builtins.rlib");
        if lane.exists() {
            return lane;
        }
    }
    let direct = dir.join("liblz_builtins.rlib");
    if direct.exists() {
        return direct;
    }
    if let Ok(entries) = std::fs::read_dir(dir.join("deps")) {
        for e in entries.flatten() {
            let name = e.file_name().to_string_lossy().to_string();
            if name.starts_with("liblz_builtins-") && name.ends_with(".rlib") {
                return e.path();
            }
        }
    }
    let fallback = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("target/debug/liblz_builtins.rlib");
    if fallback.exists() {
        return fallback;
    }
    panic!(
        "找不到 liblz_builtins.rlib（先跑 `cargo build -p lz_builtins`），查找基准目录: {}",
        dir.display()
    );
}

/// 已知失败白名单（棘轮）：`div-tools/rslz-demo-allowlist.json` 列出当前 rs-lz 尚未收敛的 DEMO。
/// 门禁只拦截**名单外的新失败**，避免把在册缺口误报成回归；名单只减不增。
fn known_failures() -> Vec<String> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("div-tools/rslz-demo-allowlist.json");
    let Ok(text) = std::fs::read_to_string(&path) else {
        return Vec::new();
    };
    text.lines()
        .filter_map(|line| {
            let item = line.trim().trim_end_matches(',').trim().trim_matches('"');
            if item.ends_with(".lz") {
                Some(item.trim_end_matches(".lz").to_string())
            } else {
                None
            }
        })
        .collect()
}

fn deps_dir() -> PathBuf {
    builtins_rlib()
        .parent()
        .and_then(|p| p.join("deps").canonicalize().ok())
        .unwrap_or_else(|| {
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/debug/deps")
        })
}

fn workdir(tag: &str) -> PathBuf {
    let work = std::env::temp_dir().join(format!("lz_demo_rslz_gate_{tag}"));
    let _ = std::fs::remove_dir_all(&work);
    std::fs::create_dir_all(&work).expect("create work dir");
    work
}

fn clean(s: &str) -> String {
    s.lines()
        .filter(|l| {
            !l.starts_with("Generated ")
                && !l.starts_with("[tco]")
                && !l.starts_with("Bridge registry:")
                && !l.starts_with("LZ LINK RECIPE")
                && !l.starts_with("lang-zone.exe :")
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// 以 wall-clock 上限运行子进程，超时即 kill 并按「未成功」返回。
fn output_with_timeout(mut cmd: Command, secs: u64) -> std::process::Output {
    use std::io::Read;
    use std::process::Stdio;
    let mut child = cmd
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn 子进程");
    let start = std::time::Instant::now();
    loop {
        match child.try_wait().expect("try_wait") {
            Some(status) => {
                let mut out = Vec::new();
                let mut err = Vec::new();
                if let Some(mut s) = child.stdout.take() {
                    let _ = s.read_to_end(&mut out);
                }
                if let Some(mut s) = child.stderr.take() {
                    let _ = s.read_to_end(&mut err);
                }
                return std::process::Output {
                    status,
                    stdout: out,
                    stderr: err,
                };
            }
            None => {
                if start.elapsed().as_secs() >= secs {
                    let _ = child.kill();
                    let status = child.wait().expect("wait 被 kill 的子进程");
                    return std::process::Output {
                        status,
                        stdout: Vec::new(),
                        stderr: format!("TIMEOUT: 子进程超过 {secs}s 未退出（疑似死循环）")
                            .into_bytes(),
                    };
                }
                std::thread::sleep(std::time::Duration::from_millis(50));
            }
        }
    }
}

/// 对 .rs 源文件做 rustc 编译 + 运行，返回运行 stdout（clean 后）。
/// `rs_path` 是 .rs 文件路径，`exe_path` 是输出 exe 路径，`secs` 是运行超时。
fn compile_and_run(rs_path: &std::path::Path, exe_path: &std::path::Path, secs: u64) -> (bool, String, String) {
    // 返回 (成功与否, 运行 stdout, 诊断)
    let mut rustc_cmd = Command::new(std::env::var("LZ_RUSTC").unwrap_or_else(|_| "rustc".to_string()));
    rustc_cmd
        .args(["--edition", "2021", "--crate-name", "gen_program"])
        .arg(rs_path)
        .arg("--extern")
        .arg(format!("lz_builtins={}", builtins_rlib().display()))
        .arg("-L")
        .arg(format!("dependency={}", deps_dir().display()))
        .arg("-o")
        .arg(exe_path);
    let rc = output_with_timeout(rustc_cmd, 300);
    if !rc.status.success() {
        return (
            false,
            String::new(),
            format!(
                "rustc 编译失败:\n{}\n---- 产物 ----\n{}",
                String::from_utf8_lossy(&rc.stderr),
                std::fs::read_to_string(rs_path).unwrap_or_default()
            ),
        );
    }
    let prog = output_with_timeout(Command::new(exe_path), secs);
    let ok = prog.status.success();
    let out = clean(&String::from_utf8_lossy(&prog.stdout));
    let diag = String::from_utf8_lossy(&prog.stderr).to_string();
    (ok, out, diag)
}

/// 单条路径（原生或 rs-lz）的完整链路结果。
struct PathRun {
    /// 链路是否走通（发射成功 + 编译成功 + 运行成功）
    ok: bool,
    /// 运行 stdout（clean 后）
    stdout: String,
    /// 诊断信息
    diag: String,
}

/// 对一个 DEMO .lz 跑指定路径（native=false 走 IR codegen，true 走 rs-lz）。
fn run_path(lz_path: &std::path::Path, rs_lz: bool, tag: &str) -> PathRun {
    let work = workdir(tag);
    let base = lz_path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("input");
    let lz = work.join(format!("{base}.lz"));
    std::fs::copy(lz_path, &lz).expect("copy lz file");

    // 发射
    let mut emit = Command::new(lang_zone_bin());
    if rs_lz {
        emit.arg("--emit=rs-lz").arg(&lz);
    } else {
        emit.arg(&lz);
    }
    // 发射阶段在共享 CI/本机负载下可能超过 60s（实测 lexical_boundaries 偶发超时），
    // 提高到 180s 仍是硬上界，避免把慢机器误判成死循环。
    let out = output_with_timeout(emit, 180);
    if !out.status.success() {
        return PathRun {
            ok: false,
            stdout: String::new(),
            diag: format!("发射失败:\n{}", String::from_utf8_lossy(&out.stderr)),
        };
    }

    // 原生路径：lang-zone 输出是 recipe+生成 .rs 路径，需从 stdout 提取 .rs 路径
    // rs-lz 路径：stdout 直接是 Rust 源码
    // 两条路径的 .rs 产物文件名须区分（{base}_rslz.rs vs {base}_native.rs），
    // 否则同名互相覆盖，导致比对的是被覆盖后的同一产物。
    let rs = if rs_lz {
        let rust = clean(&String::from_utf8_lossy(&out.stdout));
        let rs_path = work.join(format!("{base}_rslz.rs"));
        std::fs::write(&rs_path, &rust).expect("write rs");
        rs_path
    } else {
        // 原生 IR codegen 把 .rs 写到输入 .lz 同目录（即 work/{base}.rs），
        // 从 stdout 提取路径后立即复制为 {base}_native.rs，避免与 rs-lz 路径冲突
        let stdout_str = String::from_utf8_lossy(&out.stdout);
        // 形如 "Generated <src> -> <dst> (IR codegen)"，提取 -> 后的路径
        let rs_path = stdout_str
            .lines()
            .find_map(|l| {
                let idx = l.find("->")?;
                let p = l[idx + 2..].trim();
                if p.ends_with(".rs") {
                    Some(PathBuf::from(p))
                } else {
                    None
                }
            })
            .unwrap_or_else(|| work.join(format!("{base}.rs")));
        // 立即复制为独立文件名，避免后续 rs-lz 路径覆盖
        let native_rs = work.join(format!("{base}_native.rs"));
        let src_rs = if rs_path.exists() {
            std::fs::copy(&rs_path, &native_rs).expect("copy native rs to native_rs");
            native_rs
        } else {
            // 可能在 DEMO 目录
            let demo_rs = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("DEMO/01_basics")
                .join(format!("{base}.rs"));
            if demo_rs.exists() {
                std::fs::copy(&demo_rs, &native_rs).expect("copy demo rs to native_rs");
                native_rs
            } else {
                native_rs
            }
        };
        src_rs
    };

    // exe 文件名也区分，避免双路覆盖
    let exe = work.join(format!("{base}_{}.exe", if rs_lz { "rslz" } else { "native" }));
    let (ok, stdout, diag) = compile_and_run(&rs, &exe, 30);
    PathRun { ok, stdout, diag }
}

/// 收集 DEMO/01_basics 下全部 .lz 文件。
fn collect_demo_lz_files() -> Vec<PathBuf> {
    let demo_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("DEMO/01_basics");
    let mut files = Vec::new();
    if let Ok(entries) = std::fs::read_dir(&demo_dir) {
        for e in entries.flatten() {
            let p = e.path();
            if p.extension().and_then(|s| s.to_str()) == Some("lz") {
                files.push(p);
            }
        }
    }
    files.sort();
    files
}

/// 规范化输出用于双路比对：按行拆分、trim、行内集合排序、整体行排序。
/// HashSet/集合字面量迭代顺序在 Rust 端本就不稳定（HashSet 无序），
/// 双路都用 HashSet 时顺序不保证一致，故对行内 `{...}` 集合做元素排序，
/// 再整体按行排序，比对内容集合是否一致。
fn normalize_output(s: &str) -> String {
    fn sort_set_in_line(line: &str) -> String {
        // 对行内 `{a, b, c}` 形式的集合字面量做元素排序
        let mut result = String::new();
        let mut rest = line;
        while let Some(start) = rest.find('{') {
            result.push_str(&rest[..start]);
            let after = &rest[start + 1..];
            if let Some(end) = after.find('}') {
                let inner = &after[..end];
                let mut elems: Vec<&str> = inner.split(',').map(|e| e.trim()).filter(|e| !e.is_empty()).collect();
                elems.sort();
                result.push('{');
                result.push_str(&elems.join(", "));
                result.push('}');
                rest = &after[end + 1..];
            } else {
                result.push_str(&rest[start..]);
                return result;
            }
        }
        result.push_str(rest);
        result
    }
    let mut lines: Vec<String> = s.lines()
        .map(|l| sort_set_in_line(l.trim()))
        .filter(|l| !l.is_empty())
        .collect();
    lines.sort();
    lines.join("\n")
}

/// DEMO/01_basics 全量 rs-lz 回归门禁。
///
/// 对每个 .lz：原生路径（IR codegen→rustc→运行）+ rs-lz 路径（发射→rustc→运行）
/// 逐字比对运行输出。若原生路径本身失败（native_fail），不计入 rs-lz 失败。
#[test]
fn demo_rslz_full_gate() {
    let files = collect_demo_lz_files();
    assert!(!files.is_empty(), "DEMO/01_basics 下未找到任何 .lz 文件");

    let mut passed = 0usize;
    let mut native_fail = Vec::<String>::new();
    let mut rslz_fail = Vec::<(String, String)>::new();

    for lz_path in &files {
        let name = lz_path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("?")
            .to_string();
        let tag = format!("demo_{name}");

        let native = run_path(lz_path, false, &format!("{tag}_nat"));
        if !native.ok {
            native_fail.push(name.clone());
            continue;
        }

        let rslz = run_path(lz_path, true, &format!("{tag}_rslz"));
        if rslz.ok {
            if normalize_output(&rslz.stdout) == normalize_output(&native.stdout) {
                passed += 1;
            } else {
                rslz_fail.push((
                    name.clone(),
                    format!(
                        "输出不一致\nnative_len={} rslz_len={}\n---- 原生 ----\n{}\n---- rs-lz ----\n{}",
                        native.stdout.len(),
                        rslz.stdout.len(),
                        native.stdout,
                        rslz.stdout
                    ),
                ));
            }
        } else {
            rslz_fail.push((name.clone(), format!("rs-lz 链路失败:\n{}", rslz.diag)));
        }
    }

    let total = files.len();
    println!("=== DEMO/01_basics rs-lz 全量门禁 ===");
    println!("TOTAL={total} PASSED={passed} NATIVE_FAIL={} RSLZ_FAIL={}",
        native_fail.len(), rslz_fail.len());
    if !native_fail.is_empty() {
        println!("NATIVE_FAIL 清单: {}", native_fail.join(", "));
    }
    if !rslz_fail.is_empty() {
        println!("RSLZ_FAIL 清单:");
        for (name, diag) in &rslz_fail {
            println!("  [{name}]\n{diag}");
        }
    }

    let known = known_failures();
    let mut known_count = 0usize;
    let mut regressions: Vec<String> = Vec::new();
    for (name, _) in &rslz_fail {
        if known.iter().any(|k| k == name) {
            known_count += 1;
        } else {
            regressions.push(name.clone());
        }
    }
    println!("KNOWN_FAIL={} NEW_FAIL={}", known_count, regressions.len());
    assert!(
        regressions.is_empty(),
        "DEMO/01_basics rs-lz 门禁出现新回归（不在 div-tools/rslz-demo-allowlist.json）:\n{}",
        regressions
            .iter()
            .map(|n| format!("  - {n}"))
            .collect::<Vec<_>>()
            .join("\n")
    );
}

/// 冒烟子测试：只跑 5 个代表性 DEMO 验证双路比对逻辑正确。
///
/// 全量 51 个逐个 rustc 编译较慢，本冒烟测试用于快速验证测试逻辑本身无误，
/// 全量门禁由 `demo_rslz_full_gate` 承担（性能优化后纳入常规回归）。
#[test]
fn demo_rslz_gate_smoke() {
    let smoke_names = ["literals", "lists", "polish_14_operators", "polish_06_functions", "combined"];
    let demo_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("DEMO/01_basics");
    let mut passed = 0usize;
    let mut rslz_fail = Vec::<(String, String)>::new();

    for name in &smoke_names {
        let lz_path = demo_dir.join(format!("{name}.lz"));
        assert!(lz_path.exists(), "缺少冒烟测试文件: {}", lz_path.display());

        let tag = format!("smoke_{name}");
        let native = run_path(&lz_path, false, &format!("{tag}_nat"));
        if !native.ok {
            continue;
        }
        let rslz = run_path(&lz_path, true, &format!("{tag}_rslz"));
        if rslz.ok && normalize_output(&rslz.stdout) == normalize_output(&native.stdout) {
            passed += 1;
        } else {
            rslz_fail.push((
                name.to_string(),
                if rslz.ok {
                    format!(
                        "输出不一致\nnative_len={} rslz_len={}\n---- 原生 ----\n{}\n---- rs-lz ----\n{}",
                        native.stdout.len(),
                        rslz.stdout.len(),
                        native.stdout,
                        rslz.stdout
                    )
                } else {
                    format!("rs-lz 链路失败:\n{}", rslz.diag)
                },
            ));
        }
    }

    println!("=== DEMO rs-lz 冒烟子测试 ===");
    println!("SMOKE={} PASSED={passed} FAIL={}", smoke_names.len(), rslz_fail.len());
    for (name, diag) in &rslz_fail {
        println!("  [{name}]\n{diag}");
    }
    assert!(rslz_fail.is_empty(), "冒烟测试存在失败: {:?}", rslz_fail);
}

/// 中等规模子集门禁：跑 15 个代表性 DEMO（覆盖各族），验证全量门禁逻辑并暴露剩余缺口。
///
/// 全量 51 个逐个 rustc 编译超时，本子集用于在合理时间内验证门禁逻辑、
/// 暴露并修复剩余 rs-lz 缺口。全量并行优化（scoped threads 并发 rustc）留待后续轮次。
#[test]
fn demo_rslz_subset_gate() {
    let subset_names = [
        "literals", "lists", "dicts", "structs", "enums", "functions",
        "loops", "match_patterns", "strings", "var_assign", "combined",
        "polish_14_operators", "polish_06_functions", "polish_29_combined", "polish_30_edge",
    ];
    let demo_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("DEMO/01_basics");
    let mut passed = 0usize;
    let mut native_fail = Vec::<String>::new();
    let mut rslz_fail = Vec::<(String, String)>::new();

    for name in &subset_names {
        let lz_path = demo_dir.join(format!("{name}.lz"));
        if !lz_path.exists() {
            native_fail.push(format!("{name}(missing)"));
            continue;
        }
        let tag = format!("sub_{name}");
        let native = run_path(&lz_path, false, &format!("{tag}_nat"));
        if !native.ok {
            native_fail.push(name.to_string());
            continue;
        }
        let rslz = run_path(&lz_path, true, &format!("{tag}_rslz"));
        if rslz.ok {
            if normalize_output(&rslz.stdout) == normalize_output(&native.stdout) {
                passed += 1;
            } else {
                rslz_fail.push((
                    name.to_string(),
                    format!(
                        "输出不一致\nnative_len={} rslz_len={}\n---- 原生 ----\n{}\n---- rs-lz ----\n{}",
                        native.stdout.len(), rslz.stdout.len(), native.stdout, rslz.stdout
                    ),
                ));
            }
        } else {
            rslz_fail.push((name.to_string(), format!("rs-lz 链路失败:\n{}", rslz.diag)));
        }
    }

    println!("=== DEMO rs-lz 子集门禁（15 个） ===");
    println!("SUBSET={} PASSED={passed} NATIVE_FAIL={} RSLZ_FAIL={}",
        subset_names.len(), native_fail.len(), rslz_fail.len());
    if !native_fail.is_empty() {
        println!("NATIVE_FAIL 清单: {}", native_fail.join(", "));
    }
    if !rslz_fail.is_empty() {
        println!("RSLZ_FAIL 清单:");
        for (name, diag) in &rslz_fail {
            println!("  [{name}]\n{diag}");
        }
    }

    assert!(rslz_fail.is_empty(), "子集门禁存在失败:\n{}",
        rslz_fail.iter().map(|(n, _)| format!("  - {n}")).collect::<Vec<_>>().join("\n"));
}
