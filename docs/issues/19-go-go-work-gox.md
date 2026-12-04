# 19. 任务[go]：忽略本地 go.work（gox 已不在依赖图）

| 项 | 值 |
| --- | --- |
| 工单 | #19 |
| 状态 | closed |
| 标签 | kind/任务, status/已完成 |
| 里程碑 | - |
| 指派 | - |
| 创建 | 2026-11-16T22:13:01+01:00 |
| 关闭 | 2026-11-16T22:13:24+01:00 |
| 链接 | <https://codeberg.org/quant1x/quant1x/issues/19> |

## 正文

### 背景

编辑器（gopls）提示某个 Go 文件位于模块缓存 `C:\runtime\work\pkg\mod\github.com\quant1x\gox@v1.27.1`，不在工作区内，并建议加 `go.work` 把该目录纳入。

但本仓已经完全不依赖 gox：`go mod graph` 与 `go list -m all` 里都没有它，`go.mod` / `go.sum` 也已移除（#10）。模块缓存里那份是历史副本，而且缓存目录只读、路径随版本号变化，把 `use <GOMODCACHE>/github.com/quant1x/gox@v1.27.1` 写进 `go.work` 既改不了文件，也会在升级后失效。

### 目标与范围

- `.gitignore` 增加 `go.work` / `go.work.sum`：这类文件是本机多模块编排，不应入库。
- **不做**：不提交 `go.work`，不把模块缓存路径写进仓库；不动 `go.mod` 依赖。

### 验收标准

- `.gitignore` 含 `go.work` 与 `go.work.sum`。
- `git status --short` 干净（本地若建了 `go.work` 也不会被跟踪）。

### 涉及语言与模块

| 语言 | 模块 | 落地范围 |
| --- | --- | --- |
| go | `.gitignore` | 忽略本地工作区文件 |
| 其它语言 | — | 不涉及 |

### 风险与兼容性

- 只是忽略规则，不影响构建；需要本地多模块联调时仍可自行创建 `go.work`。

## 评论

### 1. wangfeng · 2026-11-16T22:13:19+01:00

已随提交落地：.gitignore 增加 go.work / go.work.sum。未提交任何 go.work —— go mod graph 与 go list -m all 中 quant1x/gox 均为 0 条，模块缓存目录只读且路径随版本变化，不适合写进工作区文件。
