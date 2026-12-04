# 9. 任务[tools]：tail 工具的命令行解析由 cobra 迁到 base/argparser

| 项 | 值 |
| --- | --- |
| 工单 | #9 |
| 状态 | closed |
| 标签 | kind/任务, status/已完成 |
| 里程碑 | - |
| 指派 | - |
| 创建 | 2026-11-16T14:23:32+01:00 |
| 关闭 | 2026-11-16T14:26:08+01:00 |
| 链接 | <https://codeberg.org/quant1x/quant1x/issues/9> |

## 正文

### 背景

`tools/tail/main.go` 用 cobra 但关掉了它的解析（`DisableFlagParsing: true`），在 `Run` 里手写扫描 argv，为的是支持 GNU 风格写法：`-10`、`-n10`、`-n=10`、`--lines=+10`、`-c5`、`--bytes=5` 等。仓内已有 `base/argparser`（五语言对位），四门语言的 main 入口已接入；`tools/tail` 是 cobra 在仓内的最后一个使用点，迁完 `go.mod` 可以直接去掉 `spf13/cobra`。

### 目标与范围

- `tools/tail/main.go` 改用 `base/argparser`：
  - 选项：`-f/--follow`、`-q/--quiet`、`-v/--verbose`（开关）、`-n/--lines`、`-c/--bytes`（取值）；
  - 位置参数：`file`（一个及以上）；
  - `--lines` / `--bytes` 的取值保留 `+N` 语义（`+N` 表示从第 N 行 / 第 N 字节开始）。
- 为保留 GNU 的裸数字写法（`-10`、`-+10`），在交给解析器之前把这类 token 归一成 `--lines=N`（argparser 把签名数字当位置参数，不会当选项）。
- `go mod tidy` 后从 `go.mod` / `go.sum` 去掉 `spf13/cobra` 与只被它用到的间接依赖。
- **不做**：不改 `TailFile*` / `printLastLines` / `printLastBytes` / `printFromLine` / `printFromByte` 的读取与跟随逻辑；不改输出格式。

### 验收标准

- `go build ./...`、`go vet ./tools/tail/` 通过。
- `go run ./tools/tail --help` 退 0；`--no-such` 退 2。
- 对一个临时文件：`-10`、`-n 2`、`-n2`、`--lines=+3`、`-c 5`、`--bytes=+5` 输出与改动前一致（同一份文件逐字节比对）。
- `grep -rn "spf13/cobra" --include=*.go .` 无结果；`go mod tidy -diff` 无差异。

### 涉及语言与模块

| 语言 | 模块 | 落地范围 |
| --- | --- | --- |
| go | `tools/tail/main.go`、`go.mod`、`go.sum` | 解析器替换 + 依赖清理 |
| python / cpp / rust / zig | — | 不涉及 |

### 风险与兼容性

- 同时给 `--lines` 与 `--bytes` 时改为用法错误（原来按出现顺序后者覆盖前者，argparser 不保留选项出现顺序，无法逐字复刻）。
- 没有文件参数时按用法错误退 2（原实现打印 usage 后返回，进程退出码 0）。
- 帮助版式换成 argparser 的 clap 风格；`Usage:` 行沿用 `tail [-f] [-n #] [file]`。

## 评论

### 1. wangfeng · 2026-11-16T14:26:04+01:00

已随 f8514c1 落地：go build ./... 与 go vet ./tools/tail/ 通过；go mod tidy -diff 无差异，go.mod 已无 spf13/cobra 与 pflag/mousetrap；tail --help 退 0、--no-such 退 2、无文件退 2；-10 / -n 2 / -n2 / -n=2 / --lines=+3 / -c 5 / --bytes=+5 的输出与系统 tail 一致。
