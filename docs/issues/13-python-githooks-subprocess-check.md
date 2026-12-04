# 13. 任务[python]：消除 .githooks 的未使用解包与 subprocess 缺 check 告警

| 项 | 值 |
| --- | --- |
| 工单 | #13 |
| 状态 | closed |
| 标签 | kind/任务, status/已完成 |
| 里程碑 | - |
| 指派 | - |
| 创建 | 2026-11-16T14:33:45+01:00 |
| 关闭 | 2026-11-16T14:34:06+01:00 |
| 链接 | <https://codeberg.org/quant1x/quant1x/issues/13> |

## 正文

### 背景

`ruff --select RUF059,PLW1510` 在 `.githooks/` 报两条：

- `commit_msg_check.py:171`：`enc, label, recovered = hit` 里 `enc` 没用到；
- `text_check.py:40`：`subprocess.run` 没显式给 `check` 参数。

### 目标与范围

- `enc` 改名为 `_enc`（Ruff 认可的哑变量写法）。
- `_git()` 的 `subprocess.run` 显式传 `check=False`，保持“失败由 `returncode` 判断后抛 `RuntimeError`”的原有行为。
- **不做**：不扩散到 `quant1x/contrib/data/tdx/` 等处的 74 处同类告警（那些属于协议解析的占位解包，另案评估）。

### 验收标准

- `ruff check --select RUF059,PLW1510 .githooks` 无告警。
- 两个脚本 `py_compile` 通过，手工运行退出码 0。

### 涉及语言与模块

| 语言 | 模块 | 落地范围 |
| --- | --- | --- |
| python | `.githooks/commit_msg_check.py`、`.githooks/text_check.py` | 命名与显式参数 |
| 其它语言 | — | 不涉及 |

### 风险与兼容性

- 纯静态检查修复：变量改名不影响逻辑，`check=False` 与不传等价（`subprocess.run` 默认即 False）。

## 评论

### 1. wangfeng · 2026-11-16T14:34:03+01:00

已随 33ab207 落地：ruff check --select RUF059,PLW1510 .githooks 无告警；两个脚本 py_compile 通过、手工运行退出码 0。
