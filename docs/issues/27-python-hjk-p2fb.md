# 27. 任务[python]：补涨停比例与涨停价实现，修好 hjk/p2fb

| 项 | 值 |
| --- | --- |
| 工单 | #27 |
| 状态 | closed |
| 标签 | kind/任务, status/已完成 |
| 里程碑 | - |
| 指派 | - |
| 创建 | 2026-11-17T10:32:22+01:00 |
| 关闭 | 2026-11-17T10:34:29+01:00 |
| 链接 | <https://codeberg.org/quant1x/quant1x/issues/27> |

## 正文

### 背景

`quant1x/indicators/hjk.py`（黄金坑）与 `p2fb.py`（趋势反包）从 89k / q1x-base 移植时带进了 `from quant1x import basic`，并调用 `basic.ZTBL(code)` / `basic.ZTPRICE(...)`。源码注释显示它们对应通达信的 `BASIC.涨停比例` 与 `ZTPRICE`。本项目从未有 `basic` 模块，两个函数也无任何定义，因此这两个指标从进仓库起 import 即失败。

### 目标与范围

- `quant1x/data/market.py` 新增 `limit_up_ratio(code, name="")`，按交易所与板块返回涨停比例：
  - 沪深主板 10%，创业板 / 科创板 20%，北交所 30%；
  - 主板 ST 5%（需传入 `name`），创业板 / 科创板 ST 仍 20%，北交所 ST 30%；
  - 港股 / 美股无涨跌幅限制，返回 0。
- `quant1x/formula/formula.py` 新增 `ZTPRICE(price, ratio)`：前收 × (1 + 比例)，`ROUND_HALF_UP` 到分，支持标量 / Series / ndarray，NaN 原样保留。
- `hjk.py`、`p2fb.py` 改用这两个函数，删除 `from quant1x import basic`。
- 新增 `quant1x/data/market_test.py`，覆盖各板块比例与四舍五入边界。
- **不做**：不改 `detect_symbol` 的规则冲突（88 段北交所与上交所标准券的既有歧义）；本轮只补 Python spec，C++ / Rust / Go 待推广。

### 验收标准

- `python -m unittest quant1x.data.market_test` 通过。
- `quant1x.indicators.hjk`、`quant1x.indicators.p2fb` 可导入，并用合成 OHLCV 跑通。
- 改动文件 `py_compile` 通过，`ruff check --select F,E9` 无新增告警。

### 涉及语言与模块

| 语言 | 模块 | 落地范围 |
| --- | --- | --- |
| python | `quant1x/data/market.py`、`quant1x/formula/formula.py`、`quant1x/indicators/{hjk,p2fb}.py`、`quant1x/data/market_test.py` | 涨停比例与涨停价 |
| 其它语言 | — | 本轮不涉及，待推广 |

### 风险与兼容性

- ST 比例依赖证券名称；指标只接收 code，调用 `limit_up_ratio(code)` 时按板块基础比例，需要精确 ST 比例时由调用方传入 name。
- `detect_symbol` 的 6 位纯数字分支里，`sse_rules` 的 `"8" → BOND` 会抢先命中 `830/870` 等老北交所代码；`limit_up_ratio` 用 43/83/87/92 前缀兜底识别北交所。

## 评论

### 1. wangfeng · 2026-11-17T10:34:26+01:00

已随 2735218 落地：market.limit_up_ratio 覆盖主板/创业板/科创板/北交所/ST/无涨跌幅市场；formula.ZTPRICE 用 Decimal ROUND_HALF_UP 到分，支持标量、Series、ndarray；hjk/p2fb 改调新函数。验证：python -m unittest quant1x.data.market_test（11 passed）；cdtd/f89k/hjk/ma1x/p2fb 用合成 OHLCV 跑通；py_compile 通过。ST 比例需传 name，指标只传 code 时按板块基础比例；88 段北交所与上交所示标准券的歧义未处理；C++/Rust/Go 待推广。
