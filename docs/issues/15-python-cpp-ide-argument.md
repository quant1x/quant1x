# 15. 任务[python+cpp]：修掉 IDE 报的 Argument 初始化与未来注解问题

| 项 | 值 |
| --- | --- |
| 工单 | #15 |
| 状态 | closed |
| 标签 | kind/任务, status/已完成 |
| 里程碑 | - |
| 指派 | - |
| 创建 | 2026-11-16T14:48:07+01:00 |
| 关闭 | 2026-11-16T14:48:42+01:00 |
| 链接 | <https://codeberg.org/quant1x/quant1x/issues/15> |

## 正文

### 背景

编辑器里报的四条，分两类：

**代码问题（要改）**
- `main.cpp` 的 `Argument` 用聚合初始化跳过 `names` 等字段，clangd 报 `Missing field 'names' initializer`。
- `main.py` 用了 PEP 585 注解（`dict[Future, Instrument]`），3.8 基线下要 `from __future__ import annotations`；全仓同类共 95 处。

**环境问题（不是仓库缺陷）**
- `'unistd.h' file not found`：clangd 读到了 `build/compile_commands.json`（11-12 的 mingw/g++ 库，`--driver-mode=g++` + vcpkg-mingw 的 include），但用 MSVC 的内建头去解析，导致包含链里找不到 `unistd.h`。同一份 main.cpp 在 `cmake --build build-msvc` 下编译通过。
- `rich.console` / `rich.progress` 无法解析：IDE 选的解释器里没装 rich；用装了依赖的解释器跑 `pyright main.py` 是 0 errors。

### 目标与范围

- `main.cpp`：`--verbose` / `--debug` / `--version` / `--pipe` 的 `Argument` 改为默认构造 + 赋值。
- 全仓补 `from __future__ import annotations`（95 处、19 个文件）。
- **不做**：不为 clangd 硬编码 conan/vcpkg 路径；不改 `pyproject.toml` 的基线；不动 `.clangd`（仓库里没有该文件，加半套 include 只会把 unistd 错误换成第三包头找不到）。

### 验收标准

- `ruff check --select FA102 .` 无告警。
- `cmake --build build-msvc --config Release --target q1x` 通过；`q1x --help` / `update --help` / `--no-such` 行为不变。
- 改动文件 `py_compile` 通过；argparser 四个 Python 用例通过；`pyright main.py` 0 errors。

### 涉及语言与模块

| 语言 | 模块 | 落地范围 |
| --- | --- | --- |
| cpp | `main.cpp` | 参数定义构造方式 |
| python | `main.py`、`quant1x/base/argparser/*`、`quant1x/base/*`、`quant1x/contrib/data/tdx/*`、`quant1x/data/*`、`scripts/*` | 补 future 导入 |
| 其它语言 | — | 不涉及 |

### 风险与兼容性

- 聚合初始化 → 赋值构造：登记结果不变，只去掉告警。
- future 导入让注解延迟求值：`typing.get_type_hints` 仍按模块命名空间解析，`derive.py` / `dataclass_utils.py` 的用法不受影响（用例已覆盖）。

## 评论

### 1. wangfeng · 2026-11-16T14:48:38+01:00

已随两个提交落地：main.cpp 的 Argument 改赋值构造（q1x 构建与 --help/update --help/--no-such 行为不变）；19 个 Python 文件补 from __future__ import annotations（ruff FA102 清零，argparser 四个用例与 pyright main.py 均通过）。unistd.h 与 rich 两条是编辑器环境问题，已在工单说明排查过程与建议，不改仓库。
