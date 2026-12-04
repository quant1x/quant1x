# 28. 任务[python]：按 owner 口径调整涨停比例（ST 统一 5%、科创板 30%）

| 项 | 值 |
| --- | --- |
| 工单 | #28 |
| 状态 | closed |
| 标签 | kind/任务, status/已完成 |
| 里程碑 | - |
| 指派 | - |
| 创建 | 2026-11-17T10:44:12+01:00 |
| 关闭 | 2026-11-17T10:44:56+01:00 |
| 链接 | <https://codeberg.org/quant1x/quant1x/issues/28> |

## 正文

### 背景

`limit_up_ratio` 上一版按交易所现行规则实现：沪深主板 10%、创业板 / 科创板 20%、北交所 30%、主板 ST 5%、创业板 / 科创板 ST 仍 20%。owner 给出统一口径，需要按板块简化。

### 目标与范围

- 按以下口径调整 `quant1x/data/market.py` 的 `limit_up_ratio`：
  - ST 统一 5%（所有板块，判断优先于板块）；
  - 创业板 20%；
  - 科创板 30%；
  - 北交所 30%（保留）；
  - 其它（沪深主板）10%；
  - 港股 / 美股 0。
- 同步更新 `quant1x/data/market_test.py`。
- **不做**：不改 `ZTPRICE`；不改 `detect_symbol`；不改指标公式。

### 验收标准

- `python -m unittest quant1x.data.market_test` 通过。
- `hjk` / `p2fb` 用合成 OHLCV 仍跑通。
- `py_compile` 通过。

### 涉及语言与模块

| 语言 | 模块 | 落地范围 |
| --- | --- | --- |
| python | `quant1x/data/market.py`、`quant1x/data/market_test.py` | 涨跌幅口径 |
| 其它语言 | — | 不涉及 |

### 风险与兼容性

- 科创板 30% 与交易所现行 20% 不同，按 owner 口径执行；北交所保留 30%。
- ST 统一 5% 后，创业板 / 科创板 / 北交所 ST 不再按各自板块比例。

## 评论

### 1. wangfeng · 2026-11-17T10:44:52+01:00

已随 31d3bb0 落地：ST 统一 5%（优先于板块）、创业板 20%、科创板 30%、北交所 30%、其它主板 10%。验证：python -m unittest quant1x.data.market_test（11 passed）；cdtd/f89k/hjk/ma1x/p2fb 合成数据跑通；py_compile 通过。
