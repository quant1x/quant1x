# 32. chore[rust]：全仓执行 cargo fmt 统一代码格式

| 项 | 值 |
| --- | --- |
| 工单 | #32 |
| 状态 | closed |
| 标签 | kind/任务, status/已完成 |
| 里程碑 | - |
| 指派 | - |
| 创建 | 2026-11-19T02:09:06+01:00 |
| 关闭 | 2026-11-19T02:09:54+01:00 |
| 链接 | <https://codeberg.org/quant1x/quant1x/issues/32> |

## 正文

### 背景

仓库 Rust 源码的格式与当前 rustfmt 默认规则存在偏差，`cargo fmt --check` 无法通过。

### 目标与范围

- 对全仓 Rust 源文件执行一次 `cargo fmt`，统一换行、缩进与 import 排序。
- 不改动任何逻辑、接口、依赖与版本号。

### 验收

- `cargo fmt --check` 通过。
- 相关 Rust 用例仍通过（`cargo test --lib globmatch`）。
- 改动仅限格式。

### 涉及语言

rust

### 风险

纯格式变更；diff 较大但无语义影响。

## 评论

### 1. wangfeng · 2026-11-19T02:09:50+01:00

已完成：全仓 cargo fmt，82 个文件仅格式调整；cargo fmt --check 通过，cargo test --lib globmatch 8 项通过。
