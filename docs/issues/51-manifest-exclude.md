# 51. 任务[python]：MANIFEST.in 补齐其它语言后缀排除，修复发布校验失败

| 项 | 值 |
| --- | --- |
| 工单 | #51 |
| 状态 | closed |
| 标签 | kind/任务, status/已完成 |
| 里程碑 | - |
| 指派 | - |
| 创建 | 2026-12-13T11:36:59+01:00 |
| 关闭 | 2026-12-13T11:37:49+01:00 |
| 链接 | <https://codeberg.org/quant1x/quant1x/issues/51> |

## 正文

### 背景

`labs-tool-publish` 在第 6/9 步「校验 sdist 内容」中止：sdist 里有 24 个属于其它语言的文件——`quant1x/base/argparser/` 下 6 个 `.hpp`、`quant1x/num/` 下 18 个 `.zig`。这些源码由 git 跟踪，sdist 按 SCM 清单打包，而 `MANIFEST.in` 第 3 节的 `global-exclude` 只列了 `*.go *.rs *.cc *.cpp *.c++ *.h *.java`，漏掉 `.hpp` / `.hh` / `.c` / `.cxx` / `.zig` / `.kt` / `.cs`，于是它们随发行物一起发布。

### 目标与范围

- 把 `MANIFEST.in` 的 `global-exclude` 补全到发布工具认定的其它语言后缀全集：`*.c *.cc *.cpp *.cxx *.h *.hh *.hpp *.rs *.go *.zig *.java *.kt *.cs`。
- 保持现有口径不变：sdist 只带 Python 源码与打包元数据，不通过 `[tool.labs-publish] languages` 声明其它语言。
- 不在本次范围：`MANIFEST.in` 末尾 `include THIRD_PARTY_NOTICES.md` 与实际文件名 `THIRD-PARTY-NOTICES.md` 不符那条（现由 `license-files` 兜底，另案）；`meson.build`、`.clangd`、`license-header.toml` 等顶层元数据是否入 sdist；不改版本号与 `CHANGELOG.md`。

### 验收标准

- `python -m build --sdist` 产出的 sdist 里不再含 `.hpp` / `.zig` 等其它语言文件；发布工具 `foreign_files()` 返回空列表。
- `labs-tool-publish` 走到第 7/9 步「版本查重」为止不再失败（上传步骤不在本地验证）。
- `quant1x/**/*.py` 与 `README.md` / `LICENSE` / `THIRD-PARTY-NOTICES.md` 仍完整在 sdist 里。

### 涉及语言与模块

- 构建配置：`MANIFEST.in`（sdist 白名单）。
- 不涉及 C++ / Rust / Go / Zig / Java 代码，也不改动 `pyproject.toml`。

### 风险与兼容性

- 只影响 sdist 内容，wheel 侧由 `include-package-data = false` 与 `packages.find` 决定，不受影响。
- 少打包的只是不会被 import 的 C++/Zig 源码；升级后若真要让它们随 sdist 分发，再在 `[tool.labs-publish] languages` 声明即可。

## 评论

### 1. wangfeng · 2026-12-13T11:37:42+01:00

已落地：`MANIFEST.in` 第 3 节的 `global-exclude` 由 `*.go *.rs *.cc *.cpp *.c++ *.h *.java` 补全为 `*.go *.rs *.zig *.c *.cc *.cpp *.cxx *.c++ *.h *.hh *.hpp *.java *.kt *.cs`，与发布工具认定的其它语言后缀全集对齐；pyproject.toml 与 wheel 侧规则未动。

验证：`python -m build --sdist` 成功产出 `quant1x-0.9.3.dev0.tar.gz`；`foreign_files()` 返回空列表、`check_sdist()` 通过；sdist 内 `.py` 仍为 203 个，`README.md`、`LICENSE`、`THIRD-PARTY-NOTICES.md`、`pyproject.toml` 均在，`.hpp` / `.zig` 已消失（此前 6 个 `.hpp` + 18 个 `.zig`）。
