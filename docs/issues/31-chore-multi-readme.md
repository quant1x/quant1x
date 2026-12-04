# 31. chore[multi]：统一项目元数据作者与 README 中文名

| 项 | 值 |
| --- | --- |
| 工单 | #31 |
| 状态 | closed |
| 标签 | kind/任务, status/已完成 |
| 里程碑 | - |
| 指派 | - |
| 创建 | 2026-11-19T02:06:24+01:00 |
| 关闭 | 2026-11-19T02:06:50+01:00 |
| 链接 | <https://codeberg.org/quant1x/quant1x/issues/31> |

## 正文

### 背景

`pyproject.toml` 的作者名与 `Cargo.toml` 的作者字段和仓库多数源码的版权头不一致；根 `README.md` 未记录 Quant1X 的中文名。

### 目标与范围

- `pyproject.toml`：`authors` 名称统一为 `Quant1X Team`，保留 `wangfengxy@sina.cn`，许可证保持 MIT。
- `Cargo.toml`：`authors` 改为 `Quant1X Team <wangfengxy@sina.cn>`，许可证保持 MIT。
- `README.md`：补充 Quant1X 的中文名「鲲腾」。

### 验收

- 两处清单的作者、邮箱、许可证与仓库版权头口径一致。
- README 标题能直接读出中文名。
- 不涉及版本号、tag 与代码逻辑。

### 涉及语言

multi

### 风险

仅元数据与文档，无运行时影响。

## 评论

### 1. wangfeng · 2026-11-19T02:06:47+01:00

已完成：pyproject.toml 两处作者名改为 Quant1X Team；Cargo.toml 作者改为 Quant1X Team <wangfengxy@sina.cn>；README 标题补中文名「鲲腾」。两处许可证均为 MIT，未改动版本号与代码逻辑。
