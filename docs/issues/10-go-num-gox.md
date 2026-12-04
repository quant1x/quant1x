# 10. 任务[go]：升级 num 到 0.8.4，移除 gox 传递依赖

| 项 | 值 |
| --- | --- |
| 工单 | #10 |
| 状态 | closed |
| 标签 | kind/任务, status/已完成 |
| 里程碑 | - |
| 指派 | - |
| 创建 | 2026-11-16T14:29:10+01:00 |
| 关闭 | 2026-11-16T14:29:31+01:00 |
| 链接 | <https://codeberg.org/quant1x/quant1x/issues/10> |

## 正文

### 背景

仓内代码早就不 import `github.com/quant1x/gox`（`encoding/yaml` 已在 #3 内联，`api.ParseTime` 已在 #4 改走 `base`），但 `go.mod` 里它还以间接依赖的形式挂着，来源是 `github.com/quant1x/num` 的传递链。

`num` 升到 v0.8.4 后不再引用 gox，`go mod tidy` 随之把 `github.com/quant1x/gox` 从 `go.mod` / `go.sum` 里删掉。

### 目标与范围

- 提交这一版依赖清单：`github.com/quant1x/num` 0.8.3 → 0.8.4、`golang.org/x/sys` 0.49.0 → 0.50.0，移除 `github.com/quant1x/gox`。
- 不动任何源码。

### 验收标准

- `go mod tidy -diff` 无差异；`grep "quant1x/gox" go.mod go.sum` 无结果。
- `go build ./...`、`go vet ./quant1x/command/ ./quant1x/base/ ./quant1x/encoding/yaml/ ./quant1x/config/ ./tools/tail/` 通过。
- `go test ./quant1x/command/ ./quant1x/base/ ./quant1x/encoding/yaml/ ./quant1x/config/` 通过。

### 涉及语言与模块

| 语言 | 模块 | 落地范围 |
| --- | --- | --- |
| go | `go.mod`、`go.sum` | 依赖升级与移除 |
| 其它语言 | — | 不涉及 |

### 风险与兼容性

- `num` 0.8.3 → 0.8.4 与 `x/sys` 0.49 → 0.50 属于补丁级升级，编译与用例已覆盖。
- 移除 gox 后模块图更小，`go.sum` 少 2 条校验和。

## 评论

### 1. wangfeng · 2026-11-16T14:29:27+01:00

已随 397dc8c 落地：go.mod / go.sum 移除 github.com/quant1x/gox（num 0.8.3 → 0.8.4 后不再引用）；go mod tidy -diff 无差异，go build ./... 与相关 go vet / go test 全部通过。
