# 48. 任务[docs]：第三方声明按审计工具重跑并订正 LICENSE 版权人

| 项 | 值 |
| --- | --- |
| 工单 | #48 |
| 状态 | closed |
| 标签 | status/已完成 |
| 里程碑 | - |
| 指派 | - |
| 创建 | 2026-11-29T03:50:49+01:00 |
| 关闭 | 2026-11-29T03:51:32+01:00 |
| 链接 | <https://codeberg.org/quant1x/quant1x/issues/48> |

## 正文

### 背景

- `THIRD-PARTY-NOTICES.md` 由 `panshi.tool.license.audit` 机器生成，C++ 段仍停在 `xtensor 0.27.1`，与 `conanfile.py` 声明的 `xtensor/0.27.2` 不一致，版权列因此留空。
- 声明文件第 4 行写「版权持有人 Quant1X Team」，与仓库根 `LICENSE` 的 `Copyright (c) Quant1X` 写法不一致。

### 目标与范围

- 删除合规声明文档后由工具从骨架全量重建，重建结果应与删前字节一致，且不产生 `THIRD-PARTY-TODO.md`。
- 范围只含声明文件、许可证归档与 `LICENSE` 版权人写法；审计工具本身的改动不在本单范围。

### 验收标准

- 全语言重跑后 `git diff` 为空（幂等），`THIRD-PARTY-TODO.md` 不存在。
- 表格与声明面逐项相符：python 24/24；cpp 30 = 27 直接 + 3 传递；rust 直接 34 = 25 运行时 + 7 dev + 2 平台；go 29 与 `go list -mod=readonly -deps -test` 一致；java 2。
- 每个表行都有非空归档目录、无孤儿目录；`xtensor` 归档为 0.27.2 且带真实版权行。

### 涉及语言与模块

- multi：`third_party/licenses/`（python / cpp / rust / go / java）、`THIRD-PARTY-NOTICES.md`、`LICENSE`。

### 风险与兼容性

- 不涉及代码路径与公开 API；`LICENSE` 变更只影响署名写法。

## 评论

### 1. wangfeng · 2026-11-29T03:51:29+01:00

已随 `2d42791` 落地（分支 `0.9.x`，已推送）。

验证结论：

- 删除 `THIRD-PARTY-NOTICES.md` 后由 `python -m panshi.tool.license.audit` 从骨架全量重建，产物与删前 **SHA256 相同**（`2DC7BBBE…EF4E`），幂等成立；`THIRD-PARTY-TODO.md` 未产生。
- 表格与声明面逐项相符：python 24/24；cpp 30 = 27 直接 + 3 传递（`xtl`/`xsimd` ← xtensor、`libcurl` ← cpr）；rust 直接 34 = 25 运行时 + 7 dev + 2 平台；go 29 与 `go list -mod=readonly -deps -test` 完全一致；java 2。
- 归档：每个表行都有非空目录，无孤儿目录（python 24 / cpp 30 / rust 364 / java 2，Go 按模块路径嵌套）；`xtensor` 归档换为 0.27.2 的真实 `LICENSE`，版权行与声明文件一致。
- `panshi/tool/license/audit/audit_test.py`：97 passed。

依赖版本口径按「同库只保留当前版本」执行，未做多版本并列。
