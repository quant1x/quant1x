# 26. 任务[python]：修掉 factors 与测试里残留的 quant1x.std 引用

| 项 | 值 |
| --- | --- |
| 工单 | #26 |
| 状态 | closed |
| 标签 | kind/任务, status/已完成 |
| 里程碑 | - |
| 指派 | - |
| 创建 | 2026-11-17T10:13:03+01:00 |
| 关闭 | 2026-11-17T10:15:42+01:00 |
| 链接 | <https://codeberg.org/quant1x/quant1x/issues/26> |

## 正文

### 背景

0.7.56 的「rename std to base across all four languages」把 `quant1x.std` 并入 `quant1x.base`，但 Python 侧漏改了 3 个文件，仍写着 `from quant1x import std`：

- `quant1x/factors/share_holder.py:12`
- `quant1x/factors/financial_report.py:12`
- `tests/test_share_holder.py:9`

`quant1x.std` 已不存在（代码收敛进 `base`），这 3 个文件因此 import 即失败。所调用的 `get_quarter_by_date` 现在位于 `quant1x/base/time.py:45`，并由 `quant1x/base/__init__.py` 导出。

### 目标与范围

- 3 个文件的 `from quant1x import std` 改为 `from quant1x import base`，`std.get_quarter_by_date` 改为 `base.get_quarter_by_date`。
- **不做**：不改函数签名与调用参数；不动其它模块。

### 验收标准

- `quant1x.factors.share_holder`、`quant1x.factors.financial_report`、`tests.test_share_holder` 均可导入。
- `python -m unittest tests.test_share_holder.TestShareHolder.test_get_quarter_by_date` 通过。
- `grep -rn "import std\|std\.get_quarter_by_date" --include=*.py quant1x tests` 无结果。

### 涉及语言与模块

| 语言 | 模块 | 落地范围 |
| --- | --- | --- |
| python | `quant1x/factors/share_holder.py`、`quant1x/factors/financial_report.py`、`tests/test_share_holder.py` | std → base |
| 其它语言 | — | 不涉及 |

### 风险与兼容性

- 重命名前的 `std.get_quarter_by_date` 与重命名后的 `base.get_quarter_by_date` 是同一实现，参数与返回值不变。

## 评论

### 1. wangfeng · 2026-11-17T10:15:39+01:00

已随 60265c9 落地：3 个文件 from quant1x import std 改为 base、std.get_quarter_by_date 改为 base.get_quarter_by_date。验证：grep 无残留；quant1x.factors.share_holder / financial_report 导入成功并返回 ('2023Q2','2023-04-01','2023-06-30')；test_get_quarter_by_date 通过；py_compile 通过。
