# 8. 任务[multi]：Python/C++/Rust 的 main 入口迁到 base/argparser

| 项 | 值 |
| --- | --- |
| 工单 | #8 |
| 状态 | closed |
| 标签 | kind/任务, status/已完成 |
| 里程碑 | - |
| 指派 | - |
| 创建 | 2026-11-16T13:53:34+01:00 |
| 关闭 | 2026-11-16T14:22:46+01:00 |
| 链接 | <https://codeberg.org/quant1x/quant1x/issues/8> |

## 正文

### 背景

Go 侧入口已从 cobra 迁到 `quant1x/base/argparser`（#7）。其余三门语言的 `main` 仍各用一套外部解析器：Python 用 `click`、C++ 用 p-ranav `argparse`、Rust 用 `clap`。同一件事在仓内有五套对位实现，入口却用外力解析，命令形状与帮助版式各不相同。

### 目标与范围

只**换解析器**，保留各语言现有的选项与子命令集合（不合并 CLI 形状）：

- Python `main.py`：`click.group` / `@click.option` → `quant1x.base.argparser.Parser`，`update` 子命令与 `--all/--base/--feature` 保持不变。
- C++ `main.cpp` + `quant1x/command.{h,cpp}` + `quant1x/app.{h,cpp}`：p-ranav `argparse::ArgumentParser` → `quant1x::argparser`；`SubCommand::handler` 与 `app::daemon` 的形参从 `argparse::ArgumentParser&` 改为 `argparser::Namespace`。
- Rust `main.rs` + `quant1x/app.rs`：`clap` → `quant1x::argparser`；`try_run_subcommand` 的 `&clap::ArgMatches` 改为 `&Namespace`；`Cargo.toml` 去掉 `clap`。

**不做**：不统一三门的选项集；不改 `update` / `service` 的业务逻辑；不动版本号、`CHANGELOG.md`、tag。

### 验收标准

- Python：`python main.py --help` 与 `python main.py update --help` 退 0；未知选项退 2；`python main.py update` 在无插件时打印 `Nothing to update.`。
- C++：`cmake --build build-msvc --config Release -j` 通过；可执行文件 `--help` / `update --help` 正常；`grep -r "argparse/argparse.hpp" main.cpp quant1x` 无结果。
- Rust：`cargo build --bin q1x`、`cargo test` 通过；`cargo run --bin q1x -- --help` 与 `update --help` 正常；`grep -rn "clap" main.rs quant1x/app.rs Cargo.toml` 无结果。
- Go 侧防回退：`go build ./...`、`go test ./quant1x/command/` 通过。

### 涉及语言与模块

| 语言 | 模块 | 落地范围 |
| --- | --- | --- |
| python | `main.py` | 解析器替换 |
| cpp | `main.cpp`、`quant1x/command.{h,cpp}`、`quant1x/app.{h,cpp}` | 解析器替换 + 库侧 handler / daemon 形参 |
| rust | `main.rs`、`quant1x/app.rs`、`Cargo.toml` | 解析器替换 + 库侧 `try_run_subcommand` 形参 + 去 clap 依赖 |
| go / zig | — | 不涉及（Go 已在 #7 完成） |

### 风险与兼容性

- 公开签名变化：`quant1x::app::daemon`、`quant1x::try_run_subcommand`、C++ `SubCommand::handler`；仓内调用点只在这几个文件。
- 帮助版式统一为 argparser 的 clap 风格，选项文字保持不变。
- 退出码统一为「帮助 / 版本 0，用法错误 2」。
- Rust 去掉 `clap` 后若有隐藏引用，编译期即暴露。

## 评论

### 1. wangfeng · 2026-11-16T14:22:42+01:00

已随 8ed69c5（python）/ 28d6984（cpp）/ 361a049（rust）/ 4f38d63（docs）落地。验证：python -m py_compile 与解析器接线脚本通过（本机缺 python-dotenv，main.py 端到端未跑）；cmake --build --target q1x 通过，--help 退 0、--no-such 退 2；cargo build/test（228 passed）通过，--help / update --help / --version 正常、未知选项退 2。
