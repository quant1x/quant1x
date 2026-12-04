# 16. 任务[go]：基准循环改用 b.Loop()

| 项 | 值 |
| --- | --- |
| 工单 | #16 |
| 状态 | closed |
| 标签 | kind/任务, status/已完成 |
| 里程碑 | - |
| 指派 | - |
| 创建 | 2026-11-16T15:21:39+01:00 |
| 关闭 | 2026-11-16T15:22:03+01:00 |
| 链接 | <https://codeberg.org/quant1x/quant1x/issues/16> |

## 正文

### 背景

gopls 的 modernize 提示：手写 `for i := 0; i < b.N; i++` 应改用 Go 1.24 引入的 `b.Loop()`（`go.mod` 是 1.27，可用）。全仓 6 个测试文件共 41 处。

### 目标与范围

- 把串行基准的 `for i := 0; i < b.N; i++` / `for index := 0; index < b.N; index++` 改成 `for b.Loop()`。
- **不做**：不动 `RunParallel` 里的 `pb.Next()`（`b.Loop` 不适用于并行基准）；不动 `b.N%2` 这类依赖迭代计数的写法。

### 验收标准

- `grep -rn "< b.N" --include=*_test.go` 无结果（`RunParallel` 的 `pb.Next()` 除外）。
- `go build ./...`、`go vet` 相关包通过。
- `go test -run '^$' -bench . -benchtime=1x` 在 base / data/meta / distributed/id{,128,64} / encoding/binary/struc 六个包跑通。

### 涉及语言与模块

| 语言 | 模块 | 落地范围 |
| --- | --- | --- |
| go | `quant1x/base`、`quant1x/data/meta`、`quant1x/distributed/{id,id128,id64}`、`quant1x/encoding/binary/struc` | 基准循环写法 |
| 其它语言 | — | 不涉及 |

### 风险与兼容性

- `b.Loop()` 首次迭代自动重置计时器，循环前的 setup 不再计入耗时；循环体不使用下标变量，改写后语义等价。
- 循环前已有的 `b.ResetTimer()` 变冗余但无害，保留原样。
- `go.mod` 的 `go 1.27.3` 已满足 `b.Loop()` 的最低版本要求。

## 评论

### 1. wangfeng · 2026-11-16T15:21:59+01:00

已随 41 处改写落地：6 个测试文件的串行基准改用 b.Loop()，RunParallel 的 pb.Next() 保持原样。验证：go build ./...；go vet 相关包（struc 的 Fields.String 告警为既有）；六个包的 go test -run '^$' -bench . -benchtime=1x 全部跑通。
