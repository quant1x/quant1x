# 44. 修复[ci]：清理 DataFrame 类型注解与 CMake -Os 误报告警

| 项 | 值 |
| --- | --- |
| 工单 | #44 |
| 状态 | closed |
| 标签 | kind/任务, status/已完成 |
| 里程碑 | - |
| 指派 | - |
| 创建 | 2026-11-29T02:22:17+01:00 |
| 关闭 | 2026-11-29T02:23:26+01:00 |
| 链接 | <https://codeberg.org/quant1x/quant1x/issues/44> |

## 正文

### 背景

两处编辑器/工具链诊断，属上一轮（#43）之外新暴露的告警：

1. `quant1x/pandas/dataframe.py` —— Pylance `reportReturnType`：`shape` 声明返回 `tuple[int, int]`，实现 `tuple(self._frame.shape)` 被推导为 `tuple[int, ...]`，元组长度不确定；另有两处 Ruff `UP037`（`"DataFrame"` 注解引号多余，文件已启用 `from __future__ import annotations`）。
2. `cmake/compile_options.cmake:406` —— 配置期 `CMake Warning: Compiler does not support -Os optimization`。实际原因是条件把 MSVC 主动排除（`/Os` 属 `/O` 组，与 `/O2` 互斥并会覆盖后者）写进了 `NOT MSVC`，从而落到 `else` 分支误报“不支持”。

### 目标与范围

- `DataFrame.shape` 返回值收敛为二元组，元素为 `int`；去掉两处多余引号；
- 把 MSVC 从 `-Os` 的 `else` 分支里拆出来，明确输出跳过原因；真正不支持 `-Os` 的编译器也由 WARNING 降为 STATUS（`-Os` 是可选瘦身项，不支持不算问题）。

不做什么：不改 `DataFrame` 的对外行为与其它方法的签名；不动其余编译选项与优化级别。

### 验收标准

- 该文件的 Pylance / Ruff 诊断归零，`ruff check` 与 `ruff format --check` 通过；
- `DataFrame(pd.DataFrame(...)).shape` 返回 `(行数, 列数)` 且元素为 `int`；
- `cmake -S . -B build-msvc` 配置输出不再出现该 `CMake Warning`，改为 STATUS 行，`Configuring done` / `Generating done` 正常。

### 涉及语言与模块

Python（`quant1x/pandas/dataframe.py`）、CMake（`cmake/compile_options.cmake`）。不涉及跨语言语义、落盘格式与公开 API。

### 风险与兼容性

`shape` 的元素由 numpy 标量改为 Python `int`（原实现 `tuple()` 并不改变元素类型，故实际无变化）；MSVC 分支只是消息级别与归类调整，编译选项集合不变。

## 评论

### 1. wangfeng · 2026-11-29T02:23:23+01:00

已落地（分支 `0.9.x`）：

- `58f416a` `fix[python]`：`DataFrame.shape` 改为解包返回 `rows, columns`，返回类型收敛为 `tuple[int, int]`；`from_pandas` / `copy` 的 `"DataFrame"` 去掉引号（文件已启用 `from __future__ import annotations`）
- `a4feaa0` `fix[cmake]`：`-Os` 检测拆出 MSVC 分支，输出 `MSVC /O group is mutually exclusive, skipping -Os`；真正不支持 `-Os` 的编译器由 `WARNING` 降为 `STATUS`

验证：

- Pylance `reportReturnType` 与 Ruff `UP037` ×2 均消失，`read_lints` 该文件 0 条
- `ruff check` / `ruff format --check` 通过
- 实跑 `DataFrame(pd.DataFrame({'a': [1, 2], 'b': [3, 4]})).shape` → `(2, 2)`，元素类型 `int`
- `cmake -S . -B build-msvc` 输出 `-- MSVC /O group is mutually exclusive, skipping -Os`，全文无 `CMake Warning`，`Configuring done` / `Generating done` 正常
