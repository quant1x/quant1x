# 1. 任务[base]：在 base 下落地跨语言命令行解析模块 argparser

| 项 | 值 |
| --- | --- |
| 工单 | #1 |
| 状态 | closed |
| 标签 | kind/任务, status/已完成 |
| 里程碑 | - |
| 指派 | - |
| 创建 | 2026-11-16T11:07:56+01:00 |
| 关闭 | 2026-11-16T11:08:48+01:00 |
| 链接 | <https://codeberg.org/quant1x/quant1x/issues/1> |

## 正文

### 背景

仓库缺少一套以 Python 标准库 `argparse` 语义为准、四语言对位的命令行解析实现。现有 `quant1x/base/argparse`
只覆盖 p-ranav 风格的 Go 链式 API，Python / C++ / Rust 两侧没有对位实现，跨语言的参数定义、错误文案与帮助
版式无处对齐，命令行相关的语义改动只能在单一语言里各自为政。

### 目标与范围

- 在 `quant1x/base/argparser` 落地五层：`spec`（参数本体）、`error`（异常与相似项建议）、`parser`（解析引擎）、
  `help`（usage / 分节帮助 / 着色）、`complete`（bash / zsh / fish 补全脚本），四语言同名同后缀并列。
- Python 作为 spec，实现 dataclass 派生式声明（`derive.py`，仅 Python 侧）。
- C++ 源文件登记进根 `CMakeLists.txt`，C++ 用例登记进 `tests/CMakeLists.txt`。
- 模块文档 `argparser.md` 与目录 `README.md` 随代码同批落地。

**不在本次范围**：不修改 `quant1x/base/argparse`；不接入任何调用方；不做命令分发与业务校验；不引入第三方依赖。

### 验收标准

- `python -m quant1x.base.argparser.parser_test` / `help_test` / `complete_test` / `derive_test` 全绿（274 条）。
- `go test ./quant1x/base/argparser` 通过（40 条）。
- `cargo test base::argparser` 通过（61 条）。
- `cmake --build build-msvc --config Release --target app-test-argparser-parser app-test-argparser-complete` 构建通过，
  两个可执行文件退出码 0。
- `gofmt -l`、`go vet`、`rustfmt --check` 对新增文件无输出。
- 文档中的路径与运行命令可直接复现。

### 涉及语言与模块

- 语言：python / cpp / rust / go
- 模块与目录：`quant1x/base/argparser/`、`tests/test-argparser-*.cpp`、根 `CMakeLists.txt`、`tests/CMakeLists.txt`、`README.md`
- 数据契约：无落盘字段；对外契约是参数定义 API、错误类别、退出码（帮助 / 版本 0，用法错误 2）与补全脚本字节

### 风险与兼容性

- 新增模块，不改动既有公开 API；`quant1x/base/argparse` 保持原样，两套实现互不调用。
- 无新增外部依赖；无落盘格式变化。
- C++ 侧新增 5 个翻译单元进入 `quant1x` 库，构建时间略增。

## 评论

### 1. wangfeng · 2026-11-16T11:08:40+01:00

已随 d93a67c 落地：新增 quant1x/base/argparser（Python / C++ / Rust / Go 四语言同名不同后缀，含 spec / error / parser / help / complete 五层与 Python 侧 derive），C++ 源文件与用例分别登记进 根 CMakeLists.txt 与 tests/CMakeLists.txt，模块文档与 README 同批提交。验证：python -m quant1x.base.argparser 四个用例全绿；go test ./quant1x/base/argparser 通过；cargo test base::argparser 61 条通过；app-test-argparser-parser / app-test-argparser-complete 退出码 0；gofmt -l、go vet、rustfmt --check 无输出。

### 2. wangfeng · 2026-11-16T11:22:09+01:00

补充落地：37ed34e 把 Zig 加进项目文档的语言位（CONTRIBUTING / AGENTS / BUILDING / README / Cargo.toml）并把工单平台切到 Codeberg；1b88db3 补齐 argparser 的 Zig 侧（spec / error / parser / help / complete + 三个用例）。验证：zig test 三份用例 25 / 9 / 5 全过，zig fmt --check 无差异。
