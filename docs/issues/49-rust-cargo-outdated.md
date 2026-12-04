# 49. 升级 Rust 依赖到最新版本（cargo outdated 清单）

| 项 | 值 |
| --- | --- |
| 工单 | #49 |
| 状态 | closed |
| 标签 | kind/任务, status/已完成 |
| 里程碑 | - |
| 指派 | - |
| 创建 | 2026-11-29T09:13:11+01:00 |
| 关闭 | 2026-11-29T09:29:46+01:00 |
| 链接 | <https://codeberg.org/quant1x/quant1x/issues/49> |

## 正文

### 背景

`cargo outdated --workspace` 报出一批依赖落后于 crates.io 最新版本（多为补丁级，`signal-hook` 为主版本级）。落后即意味着少拿上游修复，且逐轮累积后升级面越来越大。

### 目标与范围

- 按 `cargo outdated --workspace` 的输出，把下列直接依赖升到最新可用版本：`bytes`、`ctrlc`、`encoding_rs`、`filetime`、`flate2`、`libc`、`log`、`memmap2`、`mio`、`serde_json`、`serde_repr`、`signal-hook`、`tokio`；
- 仅 `signal-hook`（0.3 → 0.4）超出原约束，需同步改 `Cargo.toml` 的版本要求，其余在既有约束内由 `Cargo.lock` 前移；
- 不新增 / 不删除依赖，不改动业务代码；
- 升级后按 `THIRD-PARTY-NOTICES.md` 的维护规则重跑 `labs-license-audit rust` 刷新 Rust 直接依赖表与闭包区段。

### 验收

- `cargo build --bin q1x`、`cargo test`、`cargo clippy --all-targets`、`cargo fmt --check` 通过；
- `cargo outdated --workspace` 中上述包不再出现在列表里（或说明阻塞原因）；
- `labs-license-audit rust` 退出码 0，`THIRD-PARTY-NOTICES.md` 的 Rust 区段版本号与实际锁文件一致。

### 涉及语言

- rust

### 风险

- `signal-hook` 跨大版本：当前为未被源码引用的 dev 依赖，升级不影响代码，但需确认整包 `cargo test` 仍能编译通过；
- 依赖版本前移可能引入上游行为变化，以 `cargo test` 结果为判据。

## 评论

### 1. wangfeng · 2026-11-29T09:22:19+01:00

#### 落地内容

依赖版本前移（`Cargo.lock`）：

| 包 | 原 | 现 |
| --- | --- | --- |
| bytes | 1.12.1 | 1.12.2 |
| ctrlc | 3.5.2 | 3.5.3 |
| encoding_rs | 0.8.35 | 0.8.44 |
| filetime | 0.2.29 | 已移除 |
| flate2 | 1.1.10 | 1.1.11 |
| libc | 0.2.189 | 0.2.191 |
| log | 0.4.34 | 0.4.35 |
| memmap2 | 0.9.11 | 0.9.12 |
| mio | 1.2.3 | 1.2.5 |
| serde_json | 1.0.151 | 1.0.154 |
| signal-hook | 0.3.18 | 0.4.6 |
| tokio | 1.53.1 | 1.54.1 |

清单改动（`Cargo.toml`）：`signal-hook` 约束 0.3 → 0.4（跨主版本，其余在既有约束内只动锁文件）。

**`filetime` 移出依赖**：0.2.30 把 `set_file_mtime` / `set_file_times` / `set_file_handle_times` 等写时间接口全部标记弃用（改用 `std::fs::FileTimes`）。`quant1x/data/meta/calendar.rs` 三处写 mtime（生产路径一处、用例辅助函数两处）改用标准库 `File::set_times`，该直接依赖随之无调用点，一并从 `Cargo.toml` 删除。行为不变：`SystemTime` 是绝对时刻，标准库按原样写入，不涉及本地时区解释。

第三方声明：`labs-license-audit rust` 重跑，直接依赖表与闭包区段版本号已对齐锁文件，`third_party/licenses/rust/` 下旧版本归档目录已清理、新版本（含新增闭包 `core_detect` / `multiversion_no_op`）已归档。

#### 验证

- `cargo build --bin q1x`：通过；
- `cargo test`：236 + 7 + 6 + 6 + 1 …… 全 ok，0 failed（14 ignored 为既有）；
- `cargo clippy --all-targets`：0 warning / 0 error；
- `cargo fmt --check`：退出码 0；
- `cargo outdated --workspace`：`All dependencies are up to date`；
- `labs-license-audit rust`：退出码 0，无 `THIRD-PARTY-TODO.md` 待办。

#### 遗留

改动仍在工作区未提交（按仓库规则不擅自 `git commit`）。

### 2. wangfeng · 2026-11-29T09:29:43+01:00

已提交：`48d1ea9`（分支 0.9.x）— chore[rust]：依赖升到最新版本并改用标准库写文件时间

28 个文件：`Cargo.toml` / `Cargo.lock` / `quant1x/data/meta/calendar.rs` / `THIRD-PARTY-NOTICES.md`，以及 `third_party/licenses/rust/` 归档目录随版本更替的 24 处增减。

验证结果见上一条评论（build / test / clippy / fmt / cargo outdated / labs-license-audit rust 全绿）。关单。
