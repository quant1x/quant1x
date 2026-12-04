# 21. 任务[python]：补齐 rich 与 python-dotenv 依赖

| 项 | 值 |
| --- | --- |
| 工单 | #21 |
| 状态 | closed |
| 标签 | kind/任务, status/已完成 |
| 里程碑 | - |
| 指派 | - |
| 创建 | 2026-11-16T22:22:57+01:00 |
| 关闭 | 2026-11-16T22:23:16+01:00 |
| 链接 | <https://codeberg.org/quant1x/quant1x/issues/21> |

## 正文

### 背景

`rich.console` / `rich.progress` 无法解析，`python main.py` 也直接 `ModuleNotFoundError: No module named 'dotenv'`。

根因不是编辑器选错解释器，而是 `pyproject.toml` 的 `dependencies` 里根本没有这两项：

- `main.py` 用 `rich` 画进度条；
- `quant1x/config/config.py` 第 8 行 `import dotenv`，而 `python-dotenv` 未声明。

按 pyproject 建出来的干净环境必然缺这两个包，于是静态检查报 unresolved、运行报 ImportError。

### 目标与范围

- `pyproject.toml` 依赖新增：`rich~=15.0.0`、`python-dotenv~=1.0`。
- **不做**：不改编辑器配置、不提交 venv / pyrightconfig；不动其它依赖版本。

### 验收标准

- `python main.py --help` 退 0（不再缺 rich / dotenv）。
- `python main.py update --help` 退 0；`--no-such` 退 2；`update` 无插件打印 `Nothing to update.` 并退 0。
- `pyright main.py` 0 errors。

### 涉及语言与模块

| 语言 | 模块 | 落地范围 |
| --- | --- | --- |
| python | `pyproject.toml`、`main.py`、`quant1x/config/config.py` | 依赖声明 |
| 其它语言 | — | 不涉及 |

### 风险与兼容性

- `rich~=15.0.0` 与本机已装版本一致；`python-dotenv~=1.0` 是纯 Python 包，无传递依赖。
- 只补声明，不改代码逻辑。

## 评论

### 1. wangfeng · 2026-11-16T22:23:12+01:00

已随 c7bf248 落地：pyproject.toml 补 rich~=15.0.0 与 python-dotenv~=1.0。验证：python main.py --help 退 0、update --help 退 0、--no-such 退 2、update 无插件打印 Nothing to update. 退 0；pyright main.py 0 errors。
