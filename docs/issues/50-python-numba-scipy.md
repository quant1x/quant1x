# 50. 移除未使用的 numba 依赖并抬升 scipy 下限

| 项 | 值 |
| --- | --- |
| 工单 | #50 |
| 状态 | closed |
| 标签 | kind/任务, status/已完成 |
| 里程碑 | - |
| 指派 | - |
| 创建 | 2026-12-13T11:12:41+01:00 |
| 关闭 | 2026-12-13T11:18:44+01:00 |
| 链接 | <https://codeberg.org/quant1x/quant1x/issues/50> |

## 正文

### 背景

`pyproject.toml` 声明了 `numba>=0.62.1`，但 `quant1x/` 下没有任何 `import numba` 或 `@njit` 使用；它是 2025-10 为对齐 numpy 2.3 加进来的传递依赖。`numba 0.68.1`（当前最新）仍要求 `numpy < 2.6`，成为 numpy 继续升级的硬上限；同时 `scipy 1.16.x` 也要求 `numpy < 2.6`。两者叠加使环境无法进入 numpy 2.6。

### 目标与范围

- 从 `[project.dependencies]` 移除未被使用的 `numba>=0.62.1`。
- 把 `scipy>=1.16.0` 抬到 `scipy>=1.18.1`：1.18 起允许 `numpy < 2.8`，与移除 numba 后新的 numpy 上限一致。
- 用 `labs-license-audit python` 刷新 `THIRD-PARTY-NOTICES.md` 的 Python 区段。
- 不在本次范围：不改 `numpy` 下限、不改 `pandas` / `scikit-learn` / `mlxtend` 等其它依赖、不改版本号与 `CHANGELOG.md`。

### 验收标准

- `pip install --dry-run -e .` 能解析，且不再出现 `numba`。
- `pip check` 输出 `No broken requirements found.`
- 使用 `scipy.stats` 的模块可导入；相关 Python 用例通过。
- `THIRD-PARTY-NOTICES.md` 的 Python 区段不再列 `numba`，`scipy` 版本与实际一致。

### 涉及语言与模块

- Python：`pyproject.toml`、`THIRD-PARTY-NOTICES.md`。
- 受影响代码：`quant1x/learn/regime/regime_switching_framework.py`、`quant1x/contrib/data/tdx/level1/ext/hk_f10.py`（只验证，不改语义）。
- 不涉及 C++ / Rust / Go / Zig / Java。

### 风险与兼容性

- 移除 numba 不改变任何 Python 语义：它没有被 import，也不参与编译扩展。
- `scipy>=1.18.1` 只抬高下限；现有 `scipy.stats.norm` / `multivariate_normal` 用法不变。
- 公开 API、落盘格式、默认行为均不变。

## 评论

### 1. wangfeng · 2026-12-13T11:18:32+01:00

已落地：`pyproject.toml` 移除 `numba>=0.62.1`，`scipy>=1.16.0` 抬到 `scipy>=1.18.1`；`THIRD-PARTY-NOTICES.md` 的 Python 区段与 `third_party/licenses/python/` 按实际环境刷新为 matplotlib 3.11.2 / numpy 2.5.5 / pandas 3.1.2 / scipy 1.18.1，numba 的条目与许可证副本一并删除。

验证：`pip check` 输出 `No broken requirements found.`；`pip install --dry-run -e .` 解析通过且不再出现 numba；`scipy.stats.norm` / `multivariate_normal`、`quant1x.learn.regime.regime_switching_framework`、`quant1x.contrib.data.tdx.level1.ext.hk_f10` 在 scipy 1.18.1 / numpy 2.5.5 / pandas 3.1.2 下导入通过。
