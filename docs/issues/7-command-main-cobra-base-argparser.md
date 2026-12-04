# 7. 任务[command]：main 的命令行解析由 cobra 迁到 base/argparser

| 项 | 值 |
| --- | --- |
| 工单 | #7 |
| 状态 | closed |
| 标签 | kind/任务, status/已完成 |
| 里程碑 | - |
| 指派 | - |
| 创建 | 2026-11-16T13:39:23+01:00 |
| 关闭 | 2026-11-16T14:22:33+01:00 |
| 链接 | <https://codeberg.org/quant1x/quant1x/issues/7> |

## 正文

### 背景

根 `main.go` 的命令行入口走 `command.GlobalFlags()` → `cobra.Command.Execute()`，`quant1x/command` 三个文件都依赖 `github.com/spf13/cobra`。仓内已有 `quant1x/base/argparser`（Go 侧与 Python argparse 同口径，五语言对位），当前 Go 侧没有调用方；同一件事用两套解析器，且 cobra 是外部依赖。

### 目标与范围

- `quant1x/command` 改用 `base/argparser`：根命令 + `update` 子命令，选项名与默认值保持不变：
  - 根：`--debug`（bool）、`--avx2`（bool）、`--cpu`（int，默认 `NumCPU/2`），三者 `Global`，子命令后仍可用；
  - `update`：`--all`、`--base`、`--features`、`--start`、`--end`（后两者默认最近交易日）。
- 全局开关的应用（`SetDebug` / `SetAvx2Enabled` / `GoMaxProcs`）从 cobra 的 `PersistentPreRun` 挪到解析成功后统一执行，顺序与原先一致。
- `main.go` 改为 `command.Run(os.Args[1:], os.Stdout, os.Stderr)` 取退出码；保留原有的耗时打印、`WaitForShutdown`、`CatchPanic` 收尾（用 `run() int` + `os.Exit` 让 defer 照常执行）。
- 删除 cobra 专有的死代码：`cmdFlag[T]` / `commandInit` / `type Command = cli.Command` / `parseFlagError`（解析 cobra 错误文本用）。
- **不做**：不动 `update` 的业务逻辑与输出文案；不动 `tools/tail`（独立工具，仍用 cobra）；不加 `--version`（原 cobra 命令也没有）；不改版本号与 `CHANGELOG.md`。

### 验收标准

- `go build ./...`、`go vet ./quant1x/command/` 通过。
- 新增 `quant1x/command/app_test.go`：根与子命令选项的解析结果正确（含全局选项写在子命令之后、默认值、帮助请求）。
- `go run . --help` 与 `go run . update --help` 输出正常、退出码 0；未知选项退出码 2。
- `grep -rn "spf13/cobra" --include=*.go quant1x/command main.go` 无结果。

### 涉及语言与模块

| 语言 | 模块 | 落地范围 |
| --- | --- | --- |
| go | `main.go`、`quant1x/command` | 解析器替换 + 用例 |
| python / cpp / rust / zig | — | 不涉及（`base/argparser` 各侧实现已存在，本次只增加 Go 侧调用方） |

### 风险与兼容性

- 退出码语义变化：帮助 / 版本 0，用法错误 2（原来是忽略 `Execute` 返回值，恒 0）。这是 argparser 的既定契约，属于有意的行为修正。
- 帮助版式由 argparser 渲染（`Usage:` 段 + 选项表），不再是 cobra 版式；选项名、默认值、说明文字不变。
- `update` 的 `--base` / `--features` 说明仍是插件表文本，仅作为 `Help` 内容呈现。
- `gox`/依赖图不变；cobra 因 `tools/tail` 仍在 `go.mod` 中。

## 评论

### 1. wangfeng · 2026-11-16T13:45:57+01:00

#### 落地情况（待提交）

- `main.go`：改为 `run() int` + `os.Exit(run())`，主流程末尾 `command.Run(os.Args[1:], os.Stdout, os.Stderr)`；耗时打印、`WaitForShutdown`、`CatchPanic` 收尾保持不变（defer 仍会执行）。
- `quant1x/command/app.go`：`newRootParser()` 用 `base/argparser` 构建根命令（`--debug` / `--avx2` / `--cpu`，三者 `Global`，子命令之后同样可用），注册 `update` 子命令；`Run()` 负责解析 → 应用全局开关（取代 cobra `PersistentPreRun`）→ 按 `command` 落值分发，未命中子命令时仍打印原来的 `log.Warnf`。
- `quant1x/command/command_update.go`：拆成 `registerUpdate()`（登记选项与默认值）与 `runUpdate()`（业务逻辑原样保留，`cmd.Usage()` 换成子命令的帮助输出）。
- `quant1x/command/command_flag.go`：删除 `cmdFlag[T]` / `commandInit` / `type Command = cli.Command`，补 `namespaceBool` / `namespaceString` / `namespaceInt` 三个取值助手。
- 新增 `quant1x/command/app_test.go`：全局选项写在子命令之后、默认值、`--help`、未知选项退 2，共 4 条用例。
- `quant1x/base/argparser/argparser.md`：§1 路线图与 §3 入向依赖补上 `quant1x/command` 这个调用方。

#### 验证

- `go build ./...`、`go vet ./quant1x/command/ ./quant1x/base/argparser/` 通过。
- `go test ./quant1x/command/ ./quant1x/base/argparser/` 通过（command 4 条 + argparser 既有用例）。
- 手工跑二进制：`--help` 输出根帮助退 0；`update --help` 输出子命令帮助（全局选项下沉、`--cpu` 默认 10）退 0；`--no-such-flag` 报用法错误退 2；`update` 缺 `--base/--features` 时按原文案提示并打印帮助、退 0。
- `grep -rn "spf13/cobra" main.go quant1x/command` 无结果；`go.mod` / `go.sum` 无改动（cobra 因 `tools/tail` 仍保留）。

#### 备注

退出码语义有变化：用法错误从「恒 0」变成 2（帮助 / 版本仍为 0），这是 argparser 的既定契约。`tools/tail` 仍是 cobra，不在本单范围。

提交后补 sha 关单。

### 2. wangfeng · 2026-11-16T14:22:29+01:00

已随 8318ccb 落地：go build ./... 通过；go vet ./quant1x/command/ ./quant1x/base/argparser/ 通过；go test ./quant1x/command/ ./quant1x/base/argparser/ 通过；q1x-go --help 退 0、update --help 退 0、--no-such-flag 退 2。
