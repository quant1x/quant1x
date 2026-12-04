# 22. 任务[python]：去掉 rich 依赖，修正 formula_plus 的坏导入

| 项 | 值 |
| --- | --- |
| 工单 | #22 |
| 状态 | closed |
| 标签 | kind/任务, status/已完成 |
| 里程碑 | - |
| 指派 | - |
| 创建 | 2026-11-16T22:28:16+01:00 |
| 关闭 | 2026-11-16T22:28:47+01:00 |
| 链接 | <https://codeberg.org/quant1x/quant1x/issues/22> |

## 正文

### 背景

两件事：

1. `main.py` 的进度条用 `rich`，而 `rich` 只是为它引入的；仓内已依赖 `tqdm`（且 `quant1x/` 其它模块也在用），没必要再挂一套控制台渲染库。
2. `quant1x/formula/formula_plus.py` 有两处坏导入：`from formula import SUM, DMA, REF`（应为 `quant1x.formula`）与 `from deprecated.sphinx import deprecated`（`Deprecated` 包未声明）。文件全仓无人引用，但导入即失败。

### 目标与范围

- `main.py`：去掉 `rich.console` / `rich.progress`，进度改 `tqdm`（外层 plugin、内层股票两级）；`console.print` 换 `print`。
- `pyproject.toml`：删除 `rich` 依赖（`tqdm` 本就是依赖）。
- `formula_plus.py`：导入路径改 `quant1x.formula`；弃用标记改为文件内的 `warnings` 装饰器，调用时照旧发 `DeprecationWarning`，不引入第三方包。
- **不做**：不改 update 的并发模型与计数逻辑；不改其它模块的日志/输出。

### 验收标准

- `python main.py --help` 退 0；`update --help` 退 0；`--no-such` 退 2；`update` 无插件时打印 `Nothing to update.` 退 0。
- `python -c "import quant1x.formula.formula_plus"` 成功；调用被标记函数触发 `DeprecationWarning`。
- `grep -rn rich main.py pyproject.toml` 无结果；改动文件 `py_compile` 通过。

### 涉及语言与模块

| 语言 | 模块 | 落地范围 |
| --- | --- | --- |
| python | `main.py`、`pyproject.toml`、`quant1x/formula/formula_plus.py` | 去 rich、修坏导入 |
| 其它语言 | — | 不涉及 |

### 风险与兼容性

- 进度条外观从 rich 换成 tqdm（无颜色渐变，仍是两级进度与 ETA）；成功/失败计数、SIGINT 中断与收尾文案不变。
- `formula_plus` 的弃用提示文案保持「函数名 + 起始版本 + 原因」。

## 评论

### 1. wangfeng · 2026-11-16T22:28:43+01:00

已随两个提交落地：main.py 的进度条改用 tqdm 并从 pyproject 删除 rich；formula_plus.py 的导入改为 quant1x.formula、弃用装饰器改用内置 warnings。验证：main.py --help/update --help 退 0、--no-such 退 2、update 打印 Nothing to update. 退 0；formula_plus 可导入且调用 HHV 触发 DeprecationWarning；py_compile 通过。
