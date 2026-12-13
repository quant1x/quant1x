# 52. 任务[python]：修正 MANIFEST.in 的第三方声明文件名

| 项 | 值 |
| --- | --- |
| 工单 | #52 |
| 状态 | closed |
| 标签 | kind/任务, status/已完成 |
| 里程碑 | - |
| 指派 | - |
| 创建 | 2026-12-13T11:39:20+01:00 |
| 关闭 | 2026-12-13T11:40:12+01:00 |
| 链接 | <https://codeberg.org/quant1x/quant1x/issues/52> |

## 正文

### 背景

`MANIFEST.in` 第 4 节写着 `include THIRD_PARTY_NOTICES.md`，但仓库里的文件是 `THIRD-PARTY-NOTICES.md`（连字符）。setuptools 找不到前者，只在构建日志里留一条 "no files found matching 'THIRD_PARTY_NOTICES.md'" 的提示；文件之所以还在 sdist 里，是靠 `pyproject.toml` 的 `license-files = ["LICENSE", "THIRD-PARTY-NOTICES.md"]` 兜底。也就是说这条 include 是空指令，sdist 的合规声明能否随包发布，实际取决于另一处配置。

### 目标与范围

- 把 `MANIFEST.in` 的 `include THIRD_PARTY_NOTICES.md` 改成与实际文件名一致的 `include THIRD-PARTY-NOTICES.md`。
- 不在本次范围：`meson.build`、`.clangd`、`license-header.toml`、`pyrightconfig.json` 等顶层元数据是否应从 sdist 剔除；`pyproject.toml` 的 `license-files` 白名单；不改版本号与 `CHANGELOG.md`。

### 验收标准

- `python -m build --sdist` 的输出里不再出现 "no files found matching" 针对 `THIRD_PARTY_NOTICES.md` 的提示。
- sdist 根目录有 `THIRD-PARTY-NOTICES.md`，且没有下划线写法的同名文件。
- `README.md`、`LICENSE`、`pyproject.toml` 与 `quant1x/**/*.py` 仍完整在 sdist 里。

### 涉及语言与模块

- 构建配置：`MANIFEST.in`（sdist 白名单第 4 节）。
- 不涉及任何语言的源码，也不改动 `pyproject.toml`。

### 风险与兼容性

- 只影响 sdist 的清单来源：此前后者靠 `license-files` 兜底，改动后由 MANIFEST.in 与 `license-files` 两处指向同一个真实文件，结果一致。
- wheel 侧不受影响，`dist-info/licenses/` 仍按 `license-files` 收 `THIRD-PARTY-NOTICES.md`。

## 评论

### 1. wangfeng · 2026-12-13T11:40:06+01:00

已落地：`MANIFEST.in` 第 4 节的 `include THIRD_PARTY_NOTICES.md` 改为 `include THIRD-PARTY-NOTICES.md`，与仓库实际文件名一致；`pyproject.toml` 的 `license-files` 白名单未动。

验证：`python -m build --sdist` 成功，构建日志里不再出现针对 `THIRD_PARTY_NOTICES.md` 的 "no files found matching" 提示（该串出现 0 次）；sdist 根目录为 `.clangd`、`LICENSE`、`PKG-INFO`、`README.md`、`THIRD-PARTY-NOTICES.md`、`license-header.toml`、`meson.build`、`pyproject.toml`、`pyrightconfig.json`、`setup.cfg`，无下划线写法的同名文件，`.py` 仍 203 个；`check_sdist()` 通过。
