# 判据：T0r21.3.1 DEMO rs-lz 冒烟子测试（BUG-526 方向③）
# 真 cargo test 跑 demo_rslz_gate_smoke，全绿则 passed（exit 0），任一红则 failed（exit 1）
import subprocess
import sys
import os

os.environ["CARGO_TERM_COLOR"] = "never"

result = subprocess.run(
    ["cargo", "test", "--test", "demo_rslz_gate", "--", "demo_rslz_gate_smoke"],
    capture_output=True, text=True, timeout=280
)

# 输出 test result 行
for line in (result.stdout + result.stderr).splitlines():
    if "test result" in line or "FAILED" in line or "panicked" in line:
        print(line)

if result.returncode == 0:
    print("T0r21.3.1-CHECK-PASSED")
    sys.exit(0)
else:
    print(f"T0r21.3.1-CHECK-FAILED rc={result.returncode}")
    sys.exit(1)
