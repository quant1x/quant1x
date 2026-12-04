# 29. 任务[python]：科创板涨停比例改回 20%

| 项 | 值 |
| --- | --- |
| 工单 | #29 |
| 状态 | closed |
| 标签 | kind/任务, status/已完成 |
| 里程碑 | - |
| 指派 | - |
| 创建 | 2026-11-17T11:24:37+01:00 |
| 关闭 | 2026-11-17T11:25:20+01:00 |
| 链接 | <https://codeberg.org/quant1x/quant1x/issues/29> |

## 正文

### 背景

上一单按字面把科创板比例设为 30%，owner 确认是笔误：应为科创板 20%、北交所 30%。

### 目标与范围

- `quant1x/data/market.py`：`LIMIT_RATIO_STAR` 由 0.30 改为 0.20（北交所 `LIMIT_RATIO_BSE` 保持 0.30）。
- `quant1x/data/market_test.py`：科创板用例断言改为 0.20。
- **不做**：其余口径不变（ST 统一 5%、创业板 20%、其它 10%）。

### 验收标准

- `python -m unittest quant1x.data.market_test` 通过。
- `py_compile` 通过。

### 涉及语言与模块

| 语言 | 模块 | 落地范围 |
| --- | --- | --- |
| python | `quant1x/data/market.py`、`quant1x/data/market_test.py` | 科创板常量 |
| 其它语言 | — | 不涉及 |

### 风险与兼容性

- 单常量调整，科创板涨停价恢复为按 20% 计算。

## 评论

### 1. wangfeng · 2026-11-17T11:25:04+01:00

已随 0f8009d 落地：LIMIT_RATIO_STAR 0.30 → 0.20，北交所仍 30%。验证：python -m unittest quant1x.data.market_test（11 passed）；hjk/p2fb 合成数据跑通；py_compile 通过。
