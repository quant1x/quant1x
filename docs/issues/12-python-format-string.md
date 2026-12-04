# 12. 任务[python]：format 调用改为 f-string

| 项 | 值 |
| --- | --- |
| 工单 | #12 |
| 状态 | closed |
| 标签 | kind/任务, status/已完成 |
| 里程碑 | - |
| 指派 | - |
| 创建 | 2026-11-16T14:32:24+01:00 |
| 关闭 | 2026-11-16T14:32:52+01:00 |
| 链接 | <https://codeberg.org/quant1x/quant1x/issues/12> |

## 正文

### 背景

上一单（#11）把 `%` 拼接改成了 `str.format()`，`ruff --select UP032` 随即指出这些调用应改用 f-string：`.githooks/` 两个脚本、`quant1x/contrib/data/tdx/level1/ext/__init__.py`、`quant1x/io/connection_pool.py`、`quant1x/net/tcp_client_pool.py` 共 8 处。

### 目标与范围

- 8 处 `.format(...)` 改为 f-string，保留宽度与零填充（`{:02d}` → `{month:02d}`）。
- 只改字符串构造方式，不改取值、判断与输出文案。
- **不做**：不动 `quant1x/data/market.py` 的 `match` 语句报错（基线问题，另案）。

### 验收标准

- `ruff check --select UP031,UP032 .` 除 `market.py` 的 invalid-syntax 外无告警。
- 改动过的 `.py` 全部 `python -m py_compile` 通过；`.githooks` 两个脚本手工运行通过。

### 涉及语言与模块

| 语言 | 模块 | 落地范围 |
| --- | --- | --- |
| python | `.githooks/*.py`、`quant1x/contrib/...`、`quant1x/io/connection_pool.py`、`quant1x/net/tcp_client_pool.py` | format → f-string |
| 其它语言 | — | 不涉及 |

### 风险与兼容性

- f-string 需要 Python 3.6+，仓内基线 3.8，无兼容问题。
- `format` 与 f-string 对同一格式串等价，宽度/精度说明符逐处核对。

## 评论

### 1. wangfeng · 2026-11-16T14:32:49+01:00

已随 d1f164f 落地：ruff check --select UP031,UP032 . 只剩 quant1x/data/market.py 两条 invalid-syntax（基线问题，另案）；改动过的 .py 全部 py_compile 通过；.githooks 的 commit_msg_check.py 与 text_check.py 手工运行通过。
