# 30. feat[multi]：在 base 落地锚定 glob 匹配 (globmatch)

| 项 | 值 |
| --- | --- |
| 工单 | #30 |
| 状态 | closed |
| 标签 | kind/任务, status/已完成 |
| 里程碑 | - |
| 指派 | - |
| 创建 | 2026-11-19T01:56:51+01:00 |
| 关闭 | 2026-11-19T02:01:55+01:00 |
| 链接 | <https://codeberg.org/quant1x/quant1x/issues/30> |

## 正文

### 背景

`base` 缺少锚定 glob 匹配能力：整条路径从根起逐段比对，`**` 跨段、其余段按 `*` / `?` / `[...]` 通配。该能力已在实验项目中完成五语言对等实现与用例，现转正到本仓库。

### 目标与范围

- 在 `quant1x/base/` 落地 `globmatch` 的 Python（spec）、C++、Rust、Go、Zig 实现与模块文档。
- 语义与 Python 3.13 `PurePath.full_match()`、bash `globstar` 同义；只做匹配，不访问文件系统。
- 同步在根 `CMakeLists.txt` 与 `tests/CMakeLists.txt` 登记 C++ 源文件与用例，并在 `quant1x/base/mod.rs` 注册 Rust 模块。

### 验收

- 五种语言的同一批样本断言结果一致。
- Python 用例通过；Rust / Go / Zig / C++ 相关用例通过，构建无新增告警。
- 新增文件 UTF-8 无 BOM、LF，文档与源码不出现实验项目名称。
- 模块 `.md` 的路线图、依赖、测试命令与落地状态与实际一致。

### 涉及语言

python, cpp, rust, go, zig

### 风险

- 新模块无仓内调用方，属于纯增量，不影响既有行为。

## 评论

### 1. wangfeng · 2026-11-19T02:01:51+01:00

已在 `quant1x/base/` 落地 globmatch：

- Python / C++ / Rust / Go / Zig 实现与对等用例，模块文档 `quant1x/base/globmatch.md`。
- 登记：根 `CMakeLists.txt`（`globmatch.hpp` / `globmatch.cpp`）、`tests/CMakeLists.txt`（`tdd-globmatch.cpp`）、`quant1x/base/mod.rs`（`pub mod globmatch;`）。

验证：

- `python -m quant1x.base.globmatch_test`：9 项通过。
- `cargo test --lib globmatch`：8 项通过。
- `go test ./quant1x/base/ -run '...'`：通过；`gofmt -l`、`go vet` 无输出。
- `zig test quant1x/base/globmatch_test.zig`：8 项通过。
- `ctest --test-dir build-msvc -C Release -R globmatch`：通过（38 断言 / 8 用例）。
- 新增文件均为 UTF-8 无 BOM、LF，无实验项目名称残留。
