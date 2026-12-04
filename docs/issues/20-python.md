# 20. 任务[python]：清理未使用变量，指标模块按公式保留步骤

| 项 | 值 |
| --- | --- |
| 工单 | #20 |
| 状态 | closed |
| 标签 | kind/任务, status/已完成 |
| 里程碑 | - |
| 指派 | - |
| 创建 | 2026-11-16T22:19:57+01:00 |
| 关闭 | 2026-11-16T22:20:24+01:00 |
| 链接 | <https://codeberg.org/quant1x/quant1x/issues/20> |

## 正文

### 背景

`ruff --select F841` 报 70 处「局部变量赋值后从未使用」，用户报的 `unit` 只是其中一例（`money.py`、`xdxr_hkex.py` 各一处）。分布：指标模块 51 处、tdx 与 base 若干、两处测试。

### 目标与范围

- 指标模块（`quant1x/indicators/*`）：
  - 9 处 `pandas.eval('A & B')` 改成直接表达式（`(A > B) & (C > D)`），变量引用从字符串里解放出来，静态可查；
  - 公式移植里的中间序列按原步骤保留 —— 这些是算法文档，删掉会让文件失去与公式脚本的对照，因此 `pyproject.toml` 为 `quant1x/indicators/*.py` 豁免 F841 并写明理由。
- 其它文件逐处处理：无副作用的死赋值直接删；有副作用的读取（`fh.read`、`struct.unpack` 的长度校验）保留、结果落 `_`。涉及 `base/filesystem.py`、`base/system.py`、`tdx/level1/{auction,ext/__init__,ext/hk_f10,ext/xdxr_hkex,std/security_quote,money,sector,xdxr}.py`、`learn/regime`、`runtime/ringbuffer_test.py`、`tests/test_share_holder.py`、`tests/test_xdxr.py`。
- 顺带修两处过时注释：`money.py` 的 `split_number` 注释仍在提 `ratio_shares`，`system.py` 删掉死代码后「方法3」重编号为「方法2」。

### 验收标准

- `ruff check --select F841 .` 全绿。
- 改动文件 `py_compile` 通过。
- `cdtd` / `f89k` / `ma1x` 用合成 OHLCV 数据跑通并返回 DataFrame（改写后的表达式在真实 pandas 上可执行）。

### 涉及语言与模块

| 语言 | 模块 | 落地范围 |
| --- | --- | --- |
| python | `quant1x/indicators`、`quant1x/base`、`quant1x/contrib/data/tdx`、`quant1x/learn`、`quant1x/runtime`、`tests`、`pyproject.toml` | 死赋值清理与指标豁免 |
| 其它语言 | — | 不涉及 |

### 风险与兼容性

- 删除的都是无副作用赋值；`struct.unpack` 的越界校验、`fh.read(384)` 的文件指针推进都保留。
- `pandas.eval` → 运算符：布尔系列按 `&` / `|` 加括号，与 eval 语义一致，已用合成数据实跑验证。
- 指标模块的 F841 豁免只影响这 5 个公式移植文件。

## 评论

### 1. wangfeng · 2026-11-16T22:20:19+01:00

已随 6c69fc4 落地：ruff check --select F841 . 全绿（指标模块按公式保留步骤，pyproject 显式豁免并注明理由）；改动文件 py_compile 通过；cdtd / f89k / ma1x 用合成数据跑通。hjk / p2fb 因 quant1x.basic 缺失本就无法导入，属既有问题。
