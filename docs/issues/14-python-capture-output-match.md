# 14. 任务[python]：清理剩余静态检查（capture_output、match、未使用解包）

| 项 | 值 |
| --- | --- |
| 工单 | #14 |
| 状态 | closed |
| 标签 | kind/任务, status/已完成 |
| 里程碑 | - |
| 指派 | - |
| 创建 | 2026-11-16T14:38:08+01:00 |
| 关闭 | 2026-11-16T14:39:02+01:00 |
| 链接 | <https://codeberg.org/quant1x/quant1x/issues/14> |

## 正文

### 背景

按「发现问题就改」的要求，把上一轮遗留的静态检查问题一次清掉：

1. `.githooks/text_check.py` 仍把 `stdout` / `stderr` 显式指到 `PIPE`（Ruff UP022），且 `_git(binary=...)` 让返回类型变成 `bytes | str`，`split("\0")` / `split(b"\x0a")` / `startswith(b"+++")` 三处触发类型错误。
2. `quant1x/data/market.py` 用了 `match` 语句，而仓内基线与 Ruff 的 target 是 Python 3.8 —— 在 3.8 上直接语法错误。
3. 全仓 76 处 RUF059：解包出来却没用到的变量没加哑变量前缀（协议解析里 `struct.unpack` 的占位字段居多）。

### 目标与范围

- `text_check.py`：`subprocess.run(..., capture_output=True)`；拆成 `_run_git` / `_git` / `_git_bytes` 三个函数，让文本与字节各有明确返回类型；顺带把残留的 `.format` 改成 f-string。
- `scripts/run_lmax_benchmark.py`：`subprocess.run` 显式 `check=False`，失败仍由输出匹配判断。
- `market.py`：两处 `match` 改为 `if/elif`（`exchange → rules` 改为字典查表），逐分支保持原语义。
- 其余 72 处未使用解包变量加 `_` 前缀。

**不做**：不改 `pyproject.toml` 的 `requires-python` / Ruff 的 target-version；不改任何运行时逻辑。

### 验收标准

- `ruff check --select RUF059,PLW1510,UP022,UP031,UP032 .` 零告警（含 py38 语法解析）。
- `pyright .githooks/text_check.py quant1x/data/market.py` 0 errors。
- 改动过的 `.py` 全部 `py_compile` 通过；`.githooks` 两个脚本手工运行通过。

### 涉及语言与模块

| 语言 | 模块 | 落地范围 |
| --- | --- | --- |
| python | `.githooks/`、`scripts/`、`quant1x/data/market.py`、`quant1x/contrib/data/tdx/`、`quant1x/factors/`、`quant1x/learn/regime/`、`tests/` | 静态检查修复 |
| 其它语言 | — | 不涉及 |

### 风险与兼容性

- 哑变量改名与格式化改写都是机械替换，无行为变化。
- `market.py` 的 `match → if/elif` 需要逐分支核对：`case _` 对应 `else`，`case 4/5/6` 之间互斥，与改写后的 `elif` 等价。

## 评论

### 1. wangfeng · 2026-11-16T14:38:58+01:00

已随三个提交落地：text_check/基准脚本（capture_output、check=False、文本与字节分离）、market.py 去 match（改 if/elif + 字典查表）、其余 72 处未使用解包变量加前缀。验证：ruff check --select RUF059,PLW1510,UP022,UP031,UP032 . 全绿；pyright .githooks/text_check.py quant1x/data/market.py 0 errors；改动文件 py_compile 通过；两个钩子脚本手工运行通过。
