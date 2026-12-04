# 11. 任务[python]：把 % 字符串拼接改为格式化字符串

| 项 | 值 |
| --- | --- |
| 工单 | #11 |
| 状态 | closed |
| 标签 | kind/任务, status/已完成 |
| 里程碑 | - |
| 指派 | - |
| 创建 | 2026-11-16T14:30:14+01:00 |
| 关闭 | 2026-11-16T14:31:47+01:00 |
| 链接 | <https://codeberg.org/quant1x/quant1x/issues/11> |

## 正文

### 背景

`ruff --select UP031` 在仓内报 22 处 `printf-string-formatting`：用 `%` 拼接字符串的地方应改成格式化字符串（f-string）。分布在 `.githooks/` 两个校验脚本、`quant1x/contrib/data/tdx/level1/ext/__init__.py`、`quant1x/io/connection_pool.py`、`quant1x/net/tcp_client_pool.py` 与 `quant1x/formula/formula.ipynb`。

### 目标与范围

- 把这些 `%` 拼接改成 f-string（含 `%-9s` 这类对齐，改写成 `{enc:<9}`）。
- 只改字符串构造方式，不改任何取值、判断或输出文案。
- **不做**：不动 `quant1x/data/market.py` 的两条 `invalid-syntax`（Python 3.8 基线 vs `match` 语句），那是另一件事。

### 验收标准

- `ruff check --select UP031 .` 无告警。
- 改动过的 `.py` 全部 `python -m py_compile` 通过。
- `.githooks/commit_msg_check.py` 与 `.githooks/text_check.py` 手工各跑一次，输出与改前一致。

### 涉及语言与模块

| 语言 | 模块 | 落地范围 |
| --- | --- | --- |
| python | `.githooks/*.py`、`quant1x/contrib/...`、`quant1x/io/connection_pool.py`、`quant1x/net/tcp_client_pool.py`、`quant1x/formula/formula.ipynb` | 字符串格式化改写 |
| 其它语言 | — | 不涉及 |

### 风险与兼容性

- f-string 要求 Python 3.6+，仓内基线 3.8，无兼容问题。
- `%` 与 f-string 在 `%s` 对 `None` 的处理上不同（`%s` 接受元组 / 任意对象，f-string 走 `str()`）——逐处核对改后输出。

## 评论

### 1. wangfeng · 2026-11-16T14:31:41+01:00

已随 643a4d2 落地：ruff check --select UP031 . 无告警（只剩 quant1x/data/market.py 两条 invalid-syntax，属 Python 3.8 基线与 match 语句，另案处理）；改动过的 .py 全部 py_compile 通过；.githooks 的 commit_msg_check.py 与 text_check.py 手工各跑一次均通过。
