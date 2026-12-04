# 47. 修复[cpp]：Meson 补齐头文件安装、平台 daemon 源与版本号来源

| 项 | 值 |
| --- | --- |
| 工单 | #47 |
| 状态 | closed |
| 标签 | kind/任务, status/已完成 |
| 里程碑 | - |
| 指派 | - |
| 创建 | 2026-11-29T03:00:48+01:00 |
| 关闭 | 2026-11-29T03:02:58+01:00 |
| 链接 | <https://codeberg.org/quant1x/quant1x/issues/47> |

## 正文

### 背景

`meson.build` 与 CMake 构建存在三处不对等，均在 Meson 侧缺失：

1. **不安装头文件**：`static_library(..., install: true)` 只装 `.lib`，全文件没有 `install_headers()` / `install_subdir()`，`meson install` 出来的包没有头文件，下游无法 `#include <quant1x/...>`；CMake 侧有 `install(DIRECTORY quant1x/ DESTINATION include/quant1x FILES_MATCHING PATTERN *.h *.hpp *.inl)`。
2. **平台源不全**：只加了 Windows 的 `quant1x/runtime/daemon_service.cpp`，Linux 的 `daemon_systemd.cpp` 与 macOS 的 `daemon_macosx.cpp` 未按平台加入（CMake 三分支齐全）。
3. **版本号硬编码**：`version: '0.8.19'` 以及 `PROJECT_VERSION_MAJOR/MINOR/PATCH` 三处字面量，与当前 tag `v0.9.0` 已不一致，等于同一版本号在仓库里多处固定值。

### 目标与范围

- 补齐头文件安装：`.h`/`.hpp` 共 205 个，装到 `<includedir>/quant1x/<原目录结构>`，与 CMake 口径一致（`.py`/`.go`/`.rs`/`.pyc` 等一概不装）；
- 按 `host_machine.system()` 补 `darwin` → `daemon_macosx.cpp`、`linux` → `daemon_systemd.cpp`；
- 版本号改为用工具读取：`project(version:)` 内直接 `run_command('git', 'describe', '--tags', '--abbrev=0')` 并去掉前缀 `v`，`PROJECT_VERSION_*` 由它拆分派生，不再有第二处字面量。

不做什么：不改任何版本值本身、不打 tag、不动 CMake 侧；不引入 `VERSION` 文本文件（那只是把硬编码换个位置）。

### 验收标准

- `meson setup build-meson --native-file build-meson/conan_meson_native.ini` 无 ERROR / WARNING；
- `meson install --dry-run -C build-meson` 中 `include/quant1x*` 条目 205 条，子目录结构保留（如 `quant1x/trader/tracker.h` → `include/quant1x/trader/tracker.h`）；
- `meson.build` 内不再出现版本号字面量，`meson configure` 的 Project version 与 `git describe --tags --abbrev=0` 一致（当前 `0.9.0`），生成的 `build-info.h` 三个宏随之变化；
- 无 tag 时不越界（三个宏退化为 `0`）。

### 涉及语言与模块

仅 Meson 构建配置：`meson.build`。不涉及 C++ 源码、公开 API 与跨语言语义。

### 风险与兼容性

`install_headers` 的清单是显式的（Meson 无 glob），新增/删除头文件需同步；已在注释中写明。配置期新增对 `git` 的依赖，与 CMake 侧 `find_package(Git REQUIRED)` 同级要求。

## 评论

### 1. wangfeng · 2026-11-29T03:02:55+01:00

已随 `a3e52dc` 落地（分支 `0.9.x`）。

- **头文件安装**：新增 `quant1x_headers`（205 个 `.h`/`.hpp`）与 `install_headers(..., preserve_path: true)`，装到 `<includedir>/quant1x/<原目录结构>`；`.py`(204) / `.go`(291) / `.rs`(137) / `.pyc`(427) 等一律不装，与 CMake 的 `FILES_MATCHING PATTERN *.h *.hpp *.inl` 同口径
- **平台源**：`darwin` → `daemon_macosx.cpp`、`linux` → `daemon_systemd.cpp`，补齐后与 CMake 的 `WIN32/APPLE/UNIX` 三分支一致
- **版本号**：`project(version:)` 内直接 `run_command('git', 'describe', '--tags', '--abbrev=0')` 去 `v`，`PROJECT_VERSION_MAJOR/MINOR/PATCH` 由其拆分派生，文件内再无版本字面量；未引入 `VERSION` 文本文件（那只是把硬编码换位置）

验证：

- `meson setup build-meson --native-file build-meson/conan_meson_native.ini`（VS 开发环境）→ `Project version: 0.9.0`，26 个目标，无 ERROR / WARNING
- `meson install --dry-run -C build-meson` → `include/quant1x*` 条目 **205 条**，子目录保留（`quant1x/trader/tracker.h` → `include/quant1x/trader/tracker.h`）
- `build-meson/build-info.h` → `VERSION_STRING "0.9.0"` / `MAJOR 0` / `MINOR 9` / `PATCH 0`
- 空仓库（无 tag）探针 → version 为空、`_parts` 长度 0、三宏落 `0`，无数组越界
- 过程中踩到两个 Meson 约束并已规避：`project()` 必须是首条语句（故 `run_command` 写在参数内，实测可行）；`install_headers` 的关键字是单数 `preserve_path`
