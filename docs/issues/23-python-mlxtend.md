# 23. 任务[python]：补齐 mlxtend 依赖

| 项 | 值 |
| --- | --- |
| 工单 | #23 |
| 状态 | closed |
| 标签 | kind/任务, status/已完成 |
| 里程碑 | - |
| 指派 | - |
| 创建 | 2026-11-16T22:57:32+01:00 |
| 关闭 | 2026-11-16T22:57:53+01:00 |
| 链接 | <https://codeberg.org/quant1x/quant1x/issues/23> |

## 正文

### 背景

`quant1x/learn/fpgrowth/fp_growth_example.py` 在模块顶层 `from mlxtend.frequent_patterns import fpgrowth` / `from mlxtend.preprocessing import TransactionEncoder`，但 `mlxtend` 没有写进 `pyproject.toml` 的依赖。该文件在包内（`quant1x/learn/fpgrowth/`），导入即失败。

### 目标与范围

- `pyproject.toml` 依赖新增 `mlxtend~=0.25`。
- **不做**：不改示例代码；不动其它依赖。

### 验收标准

- `python -m quant1x.learn.fpgrowth.fp_growth_example` 跑通、退出码 0，正常输出频繁项集与关联规则。

### 涉及语言与模块

| 语言 | 模块 | 落地范围 |
| --- | --- | --- |
| python | `pyproject.toml`、`quant1x/learn/fpgrowth/fp_growth_example.py` | 依赖声明 |
| 其它语言 | — | 不涉及 |

### 风险与兼容性

- `mlxtend` 依赖的 numpy / pandas / scipy / scikit-learn 均已在 dependencies 中，只多一个纯 Python 包。
- 版本用 `~=0.25`，与当前最新 0.25.0 一致。

## 评论

### 1. wangfeng · 2026-11-16T22:57:49+01:00

已随 2b6d06c 落地：pyproject.toml 增加 mlxtend~=0.25。验证：python -m quant1x.learn.fpgrowth.fp_growth_example 退出码 0，正常输出频繁项集与关联规则。
