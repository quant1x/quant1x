# 24. 任务[python]：__init__ 的版本回退链记录异常

| 项 | 值 |
| --- | --- |
| 工单 | #24 |
| 状态 | closed |
| 标签 | kind/任务, status/已完成 |
| 里程碑 | - |
| 指派 | - |
| 创建 | 2026-11-16T23:20:02+01:00 |
| 关闭 | 2026-11-16T23:20:27+01:00 |
| 链接 | <https://codeberg.org/quant1x/quant1x/issues/24> |

## 正文

### 背景

`quant1x/__init__.py` 的 `_get_version()` 有 3 处 `except ...: pass`，静态检查（bandit S110）提示「考虑记录异常」。这三级回退（`_version.py` → 包元数据 → setuptools_scm）静默失败时，排查版本号异常基本没有线索。

### 目标与范围

- 3 处 `pass` 改为 `_logger.debug(...)`，带上异常对象与「回退到下一步」的说明。
- 日志用**标准库 logging**：`quant1x.log` 反向依赖 `quant1x.config`，在包初始化阶段引入会成环。
- **不做**：不改三级回退顺序与最终 `0.0.0-dev` 兜底；本次只处理 `quant1x/__init__.py`（全仓其余 60 处 S110 另议）。

### 验收标准

- `import quant1x` 正常，`__version__` 仍能取到（本机为 `0.8.13.dev11`）。
- `ruff check --select S110 quant1x/__init__.py` 无告警；`ruff check` 默认规则通过。

### 涉及语言与模块

| 语言 | 模块 | 落地范围 |
| --- | --- | --- |
| python | `quant1x/__init__.py` | 异常处理 |
| 其它语言 | — | 不涉及 |

### 风险与兼容性

- 只新增 debug 级日志（默认不输出），失败路径的返回值与顺序不变。
- `_get_version()` 成功路径无额外开销。

## 评论

### 1. wangfeng · 2026-11-16T23:20:23+01:00

已随 d58d782 落地：3 处 except pass 改为标准库 logging 的 debug 日志。验证：import quant1x 取到 0.8.13.dev11；ruff S110 与默认规则在 quant1x/__init__.py 上均无告警。全仓其余 60 处 S110 不在本单。
