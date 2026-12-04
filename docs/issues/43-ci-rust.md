# 43. 任务[ci]：Rust 工具链升到 1.100.1 并升级直接依赖版本

| 项 | 值 |
| --- | --- |
| 工单 | #43 |
| 状态 | closed |
| 标签 | kind/任务, status/已完成 |
| 里程碑 | - |
| 指派 | - |
| 创建 | 2026-11-29T01:37:32+01:00 |
| 关闭 | 2026-11-29T02:13:49+01:00 |
| 链接 | <https://codeberg.org/quant1x/quant1x/issues/43> |

## 正文

### 背景

`rust-toolchain.toml` 锁定 1.100.0，补丁版本已到 1.100.1；`Cargo.toml` 多条直接依赖仍停在旧主版本，与当前编译器和生态脱节：

| crate | 当前 | 最新 |
| --- | --- | --- |
| zip | 0.6 | 9.9.0 |
| reqwest | 0.11 | 0.13.5 |
| dirs | 4.0 | 7.0.0 |
| env_logger | 0.10 | 0.11.12 |
| indicatif | 0.17 | 0.18.6 |
| cron | 0.12 | 0.17.0 |
| mio | 0.8 | 1.2.5 |
| criterion（dev） | 0.5.1 | 0.8.2 |
| tokio-cron-scheduler（dev） | 0.9 | 0.15.1 |

### 目标与范围

- `rust-toolchain.toml` 的 `channel` 改为 `1.100.1`；
- 上表直接依赖升到各自最新主版本，`Cargo.lock` 全量刷新（含传递依赖）；
- 源码按新 API 适配，保持行为不变；
- 刷新 `THIRD-PARTY-NOTICES.md` 的 Rust 两段与 `third_party/licenses/rust/` 归档（`labs-license-audit rust`）；
- 文档里的 Rust 基线版本同步。

不做什么：不新增或删除依赖，不替换 crate（`encoding` / `serde_yaml` 虽已停止维护仍保留），不动 Python / C++ / Go / Java 侧依赖与构建配置。

### 验收标准

- `cargo build --all-targets` 通过；`cargo build --all-targets --features vyukov` 通过；
- `cargo test` 通过（跳过项需说明原因）；
- `cargo clippy --all-targets -- -D warnings` 与 `cargo fmt -- --check` 无告警；
- `cargo build --benches` 与 `cargo build --bin q1x --bin vyukov_perf --bin vyukov_runner` 通过；
- `labs-license-audit rust` 退出码 0，`THIRD-PARTY-NOTICES.md` Rust 段与归档目录无待办。

### 涉及语言与模块

仅 Rust：`rust-toolchain.toml`、`Cargo.toml`、`Cargo.lock`、`quant1x/**/*.rs`（受影响调用点）、`examples/`、`benches/`、`THIRD-PARTY-NOTICES.md`、`third_party/licenses/rust/`、`README.md`、`BUILDING.md`、`CONTRIBUTING.md`、`quant1x/base/argparser/argparser.md` 中的基线版本描述。不涉及跨语言语义与数据契约。

### 风险与兼容性

reqwest 0.11→0.13、zip 0.6→9.9、cron 0.12→0.17、mio 0.8→1.2、criterion 0.5→0.8 属破坏性主版本升级，需要源码适配；`quant1x` 的公开 API、落盘格式与跨语言语义不受影响。zip 当前仅声明未使用，升级后同样无调用点。

## 评论

### 1. wangfeng · 2026-11-29T02:13:45+01:00

已随 6a96096 落地（分支 `0.9.x`）。

- 工具链：`rust-toolchain.toml` channel 1.100.0 → 1.100.1，本机 `cargo 1.100.1 / clippy 0.1.100` 生效
- 直接依赖升到最新主版本：zip 9.9.0、reqwest 0.13.5、dirs 7.0.0、env_logger 0.11.12、indicatif 0.18.6、cron 0.17.0、mio 1.2.3、log4rs 1.4.0、criterion 0.8.2、tokio-cron-scheduler 0.15.1
- `Cargo.lock` 全量重锁：TLS 栈由 native-tls/openssl 换成 rustls 0.23 + aws-lc-rs；`encoding` / `serde_yaml` 虽已停维护但仍为最新版，保留
- 顺带清掉同轮发现的两处遗留：`cargo fmt -- --check` 归零、`cargo clippy --all-targets -- -D warnings` 由 259 条降到 0 条（67 个文件，机器可修项走 `clippy --fix`，其余手改；10 处因会破坏公开 API / 跨语言命名改为定向 allow）
- `THIRD-PARTY-NOTICES.md` Rust 两段与 `third_party/licenses/rust/` 由 `labs-license-audit rust` 刷新，归档计数 24 + 364 = 388

验证结果：

- `cargo build --all-targets` 通过、无 warning；`cargo build --release --bin q1x` 通过
- `cargo test` 236 lib 用例 + 全部集成用例通过；`cargo test --features vyukov` 通过
- `cargo clippy --all-targets -- -D warnings`、`cargo fmt -- --check` 均 exit 0
- `tests/formula_parity.rs` 的 80 行 barssincen / filter 对拍用例通过（改写后行为不变）
- `labs-license-audit rust` 退出码 0，无 `THIRD-PARTY-TODO.md`
- `cargo bench --no-run` 通过
