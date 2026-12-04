# 40. 任务[cpp]：清掉 CMakeLists.txt 的 cmake-lint 风格告警（C0307/C0303/C0103/C0111）

| 项 | 值 |
| --- | --- |
| 工单 | #40 |
| 状态 | closed |
| 标签 | status/已完成 |
| 里程碑 | - |
| 指派 | - |
| 创建 | 2026-11-27T11:43:56+01:00 |
| 关闭 | 2026-11-27T11:50:44+01:00 |
| 链接 | <https://codeberg.org/quant1x/quant1x/issues/40> |

## 正文

### 背景

`cmake-lint CMakeLists.txt` 目前除已修掉的行长告警（C0301）外，还报：

| 规则 | 条数 | 含义 |
| --- | --- | --- |
| C0307 | 127 | 缩进与 linter 期望不一致 |
| C0103 | 8 | 变量名不合 `[A-Z][0-9A-Z_]+` / `_[0-9a-z_]+` |
| C0303 | 7 | 行尾空白 |
| C0111 | 1 | 函数 / 宏缺 docstring |

C0307 的根因是 `.cmake-format.yaml` 只设了 `format.line_width`，缩进仍取 cmake_format 默认的 2 空格，
而本仓库（含 `tests/CMakeLists.txt`、`cmake/*.cmake`）统一用 4 空格，于是每条块内语句都被判为缩进错误。

### 目标与范围

- 让 `cmake-lint CMakeLists.txt` 在项目配置下不再报上述规则。
- **不做**：不跑 `cmake-format -i` 重排整份文件（即使 `tab_size: 4` 也会改动 459 行，包含重新折行
  的源文件清单），不重命名 BUILDING.md / CONTRIBUTING.md 里已登记的 `quant1x-headers` / `quant1x-sources`，
  不改 `lib_suffix` 的 CACHE 语义以外的行为。

### 落地方式

1. `.cmake-format.yaml` 增加 `format.tab_size: 4`：使 linter 与仓库既有的 4 空格缩进对齐，C0307 归零。
2. 清掉 7 处行尾空白（C0303）。
3. 给 `get_all_linked_targets` 补一行 `#` docstring（C0111）。
4. C0103 分两类处理：`argparse_VERSION` / `mimalloc_VERSION` 沿用 `find_package` 的 `<包名>_VERSION`
   约定、`quant1x-headers` / `quant1x-sources` 是文档登记在案的清单名，均按站点加
   `# cmake-lint: disable=C0103` 说明；`lib_suffix` / `quant1x_DEBUG_POSTFIX` 是内部变量，改为大写。

### 验收标准

- `cmake-lint CMakeLists.txt` 输出 0 条。
- `cmake -S . -B build-msvc` 仍能正常配置（0 错误）。
- `CMakeLists.txt` 除上述定点改动外无其它差异（不重排）。

### 涉及语言与模块

仅 CMake 构建脚本：根 `CMakeLists.txt` 与 `.cmake-format.yaml`。不涉及 Python / C++ / Rust / Go / Zig 源码与数据契约。

### 风险与兼容性

- 生成物不变：本次只改缩进、行尾空白、注释与变量名；`LIB_SUFFIX` / `QUANT1X_DEBUG_POSTFIX` 是内部高级变量，
  旧构建目录里的旧名字缓存项会被忽略。
- 公开 API、落盘格式、默认行为均不变。

## 评论

### 1. wangfeng · 2026-11-27T11:50:39+01:00

已随 1cd622b 落地：cmake-lint CMakeLists.txt 由 143 条（C0307 127 / C0103 8 / C0303 7 / C0111 1）降到 0 条；cmake -S . -B build-msvc 改动前后配置日志逐行一致（DEBUG_POSTFIX 仍为 -release-msvc-win）；未跑 cmake-format -i，文件写法未重排。
