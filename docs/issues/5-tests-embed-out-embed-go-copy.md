# 5. 任务[tests]：embed 用例导出目标改用 .out，移除入库的 embed.go.copy

| 项 | 值 |
| --- | --- |
| 工单 | #5 |
| 状态 | closed |
| 标签 | kind/任务, status/已完成 |
| 里程碑 | - |
| 指派 | - |
| 创建 | 2026-11-16T12:04:59+01:00 |
| 关闭 | 2026-11-16T12:10:46+01:00 |
| 链接 | <https://codeberg.org/quant1x/quant1x/issues/5> |

## 正文

### 背景

`quant1x/base/embed_test.go` 的 `TestEmbed` 用 `Export` 把 `embed.go` 导出成 `embed.go.copy`。`.gitignore` 里虽然有 `*.copy`，但 `quant1x/base/embed.go.copy` 早于该规则入库，忽略规则对已跟踪文件无效 —— 每次跑 `go test ./quant1x/base/` 都会改写这个入库文件，工作区立刻变脏（在 #4 的验证过程中就撞上了，内容只差三行版权头）。

### 目标与范围

- 导出目标改用 `.gitignore` 已收录的扩展名：`embed_test.out`（`*.out` 已忽略）。
- 用例收尾删除导出文件，不在源码目录留产物。
- 用例补最小断言（`OpenEmbed` / `Export` 错误必须报出、导出文件确实存在），不再是只打印。
- 删除已入库的 `quant1x/base/embed.go.copy`（它是测试产物，内容就是 `embed.go` 的副本）。
- 修 `Export` 未关闭目标文件的缺陷：`os.Create` 之后从没 `Close`，句柄泄漏，Windows 上导致导出文件删不掉/覆盖失败（用例清理就是被它挡住的）。补 `defer src.Close()` 与显式 `output.Close()`，签名不变。
- **不做**：不动 `.gitignore`；不涉及其它语言。

### 验收标准

- `go test ./quant1x/base/ -run TestEmbed` 通过。
- 跑完用例后 `git status --short` 无新增未跟踪文件，`quant1x/base/` 下无 `*.out` / `*.copy` 残留。
- `git ls-files | grep "\.copy$"` 无结果。

### 涉及语言与模块

| 语言 | 模块 | 落地范围 |
| --- | --- | --- |
| Go | `quant1x/base` | `embed_test.go` 用例；删除 `embed.go.copy` |
| Python / C++ / Rust / Zig | — | 不涉及 |

### 风险与兼容性

- 只改测试，公开 API 与生产行为不变。
- 删除 `embed.go.copy` 不丢信息：其内容就是 `embed.go` 的副本，需要时可从 git 历史取回。

## 评论

### 1. wangfeng · 2026-11-16T12:06:37+01:00

#### 落地情况（待提交）

- `quant1x/base/embed_test.go`：导出目标 `embed.go.copy` → `embed_test.out`（命中 `.gitignore` 的 `*.out`）；用例改成有断言（`OpenEmbed` / `Stat` / `Close` / `Export` 失败即报错、导出文件必须存在），并用 `t.Cleanup` 删除产物。
- `quant1x/base/embed.go`：`Export` 补 `defer src.Close()` 与显式 `output.Close()`。原来 `os.Create` 之后从不关闭，句柄泄漏，Windows 上导出文件删不掉 —— 用例的 `t.Cleanup` 一开始就是被这个挡住的（`os.Remove` 静默失败）。
- 删除入库的 `quant1x/base/embed.go.copy`（`git rm`）。

#### 验证

- `go test ./quant1x/base/ -run TestEmbed -v` 通过；跑完 `quant1x/base/` 下无 `*.out` / `*.copy` 残留，`git status` 不再出现未跟踪文件。
- `go test ./quant1x/base/` 全量通过；`go build ./...`、`go vet ./quant1x/base/` 通过；gofmt 无差异。

#### 备注

`.gitignore` 里本来就有 `*.copy`，问题在于 `embed.go.copy` 早于该规则入库——忽略规则对已跟踪文件无效，所以每次跑用例都会把工作区改脏。改用 `.out` 并删掉库存副本后，这条链路才算干净。

提交后补 sha 关单。

### 2. wangfeng · 2026-11-16T12:10:42+01:00

已随 a487cdc 落地：go test ./quant1x/base/ -run TestEmbed 通过；跑完工作区无未跟踪产物；Export 补关闭后 Windows 上可正常删除导出文件。
