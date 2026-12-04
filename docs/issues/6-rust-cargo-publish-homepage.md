# 6. 任务[rust]：清理 cargo publish 的目标发现与 homepage 告警

| 项 | 值 |
| --- | --- |
| 工单 | #6 |
| 状态 | closed |
| 标签 | kind/任务, status/已完成 |
| 里程碑 | - |
| 指派 | - |
| 创建 | 2026-11-16T12:12:21+01:00 |
| 关闭 | 2026-11-16T12:15:42+01:00 |
| 链接 | <https://codeberg.org/quant1x/quant1x/issues/6> |

## 正文

### 背景

`cargo publish` 输出两类告警：

1. 目标发现告警 5 条 —— `examples/mio-client.rs`、`examples/mio-server.rs`、`examples/mpmc_demo.rs`、`tests/calendar_integration.rs`、`tests/fetch_securities.rs` 被 Cargo 自动识别为 example / test 目标，但 `Cargo.toml` 的 `include` 白名单只收 Rust 源码与许可证，这些文件不在包内，于是逐个 `warning: ignoring ...`。
2. `package.homepage` 与 `package.repository` 取值相同，触发 `redundant_homepage` 告警。

告警不影响发布结果，但每次发布都刷 6 行，且容易掩盖真正的异常。

### 目标与范围

- `include` 补 `/examples/*.rs` 与 `/tests/*.rs`：这几个文件本身就是 Rust 源码，与白名单「只发布 Rust 源码」的口径一致。
- 删除 `tests/Cargo.toml` 与 `tests/Cargo.lock`：`tests/` 下有一个空依赖的嵌套 crate（`quant1x_integration_tests` 0.1.0），Cargo 会把含 `Cargo.toml` 的子目录整体排除在父包之外，导致 `include` 里写 `/tests/*.rs` 也不生效。该嵌套 crate 全仓无引用，根目录 `cargo test` 本来就通过 autotests 发现并运行这两个集成测试，删掉它才能让根包统一持有 `tests/*.rs`。
- 删除 `package.homepage`（与 `repository` 重复，`cargo` 的建议就是删它）。
- **不做**：不动版本号、tag、`CHANGELOG.md`；不改任何 `.rs` 代码；不把 `examples/` `tests/` 下的非 Rust 资产（yaml、cpp、fixtures）放进包。

### 验收标准

- `cargo package --allow-dirty` 零 warning。
- `cargo package --list --allow-dirty` 含上述 5 个 `.rs`，且不含 `examples/*.cpp`、`tests/*.cpp`、`tests/fixtures`。
- `cargo test --test calendar_integration --no-run` 与 `cargo test --test fetch_securities --no-run` 仍能编译（目标发现未受影响）。

### 涉及语言与模块

| 语言 | 模块 | 落地范围 |
| --- | --- | --- |
| rust | 根 `Cargo.toml` | 打包白名单与包元数据 |
| 其它语言 | — | 不涉及 |

### 风险与兼容性

- 发布物体积增加约 20 KB（661 行 Rust 源码），不影响编译与依赖。
- 删除 `tests/Cargo.toml` / `tests/Cargo.lock` 只影响「在 `tests/` 里单独执行 cargo」这种用法；根目录的 `cargo test` 与 CI 用法不受影响（两个集成测试仍被识别）。
- 包元数据少一个 `homepage` 字段：crates.io 会回退用 `repository` 展示仓库链接，不丢信息。
- 不改 crate 版本，需随下一次版本发布才体现在 registry。

## 评论

### 1. wangfeng · 2026-11-16T12:15:38+01:00

已随 5708eed 落地：cargo package 零 warning（133 files，verification 编译通过）；打包清单含 3 个 example 与 2 个集成测试 .rs；cargo test --test calendar_integration --no-run 与 --test fetch_securities --no-run 通过。变更对下一次发布生效。
