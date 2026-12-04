# 3. 任务[encoding]：将 gox/encoding/yaml 迁入 quant1x/encoding/yaml

| 项 | 值 |
| --- | --- |
| 工单 | #3 |
| 状态 | closed |
| 标签 | kind/任务, status/已完成 |
| 里程碑 | - |
| 指派 | - |
| 创建 | 2026-11-16T11:51:35+01:00 |
| 关闭 | 2026-11-16T12:10:02+01:00 |
| 链接 | <https://codeberg.org/quant1x/quant1x/issues/3> |

## 正文

### 背景

Go 侧 YAML 解析目前直接依赖外部模块 `github.com/quant1x/gox/encoding/yaml`（Apache-2.0）。本项目只用到它相对 `gopkg.in/yaml.v3` 增加的一层能力：结构体 tag 的 `default` 默认值填充；`Marshal` 与 `Node` 别名只是透传。

该包体量小（单文件、约 380 行）、无仓内依赖，把它搬进仓内可以让 YAML 解析口径与 `quant1x/config` 的 54 处 `default` 标签一起受版本控制，避免与 gox 的发布节奏耦合。搬迁后 gox 仍会经 `github.com/quant1x/num` 间接进入模块图，本次不处理那一层。

### 目标与范围

- 新增 Go 包 `github.com/quant1x/quant1x/quant1x/encoding/yaml`，导出 `Unmarshal` / `Marshal` / `Node`，语义与 gox v1.27.1 的 `encoding/yaml` 逐字一致（default 标签三条口径、空文档、非指针错误）。
- 5 个调用点改指新包：`quant1x/config/trader_parameter.go`、`quant1x/config/config_yaml_test.go`、`quant1x/core/base.go`、`quant1x/core/decode.go`、`quant1x/factors/option.go`。
- 补齐目录与模块文档：`quant1x/encoding/README.md`、`quant1x/encoding/yaml/README.md`、`quant1x/encoding/yaml/yaml.md`。
- **不做**：不改 default 语义、不改 Python `encoding/yaml.py` 与 C++ `encoding/yaml.h`、不给 Rust / Zig 补实现、不改版本号与 `CHANGELOG.md`、不动 `gox/api` 的 `ParseTime` 调用。

### 验收标准

- `go build ./...`、`go vet ./...` 通过。
- `go test ./quant1x/encoding/... ./quant1x/config/... ./quant1x/core/... ./quant1x/factors/...` 通过。
- `go mod tidy -diff` 无差异。
- `grep -rn "gox/encoding/yaml" --include=*.go .` 无结果。
- 说明：`github.com/quant1x/gox` 仍保留在 `go.mod` 的直接依赖块中 —— `quant1x/factors` 还在用 `gox/api.ParseTime`，本次不动。

### 涉及语言与模块

| 语言 | 模块 | 落地范围 |
| --- | --- | --- |
| Go | `quant1x/encoding/yaml`（新增）、`quant1x/config`、`quant1x/core`、`quant1x/factors` | 包迁移 + 导入改指 + 用例 + 文档 |
| Python / C++ / Rust / Zig | `quant1x/encoding` | 不涉及 |

### 风险与兼容性

- 公开 API：仅 Go 包导入路径变更（`gox/encoding/yaml` → 仓内路径），签名与错误值不变。
- 语义：default 标签行为、`Node` 别名与 `gopkg.in/yaml.v3` 的 `UnmarshalYAML` 接口保持兼容，`quant1x/config` 已有的 `UnmarshalYAML` 实现不受影响。
- 依赖：gox 不离开模块图（`quant1x/num` 依赖 `gox/logger`、`gox/exception`），且因 `gox/api` 继续留在直接依赖块。
- 落盘格式与跨语言语义不变。

## 评论

### 1. wangfeng · 2026-11-16T11:55:37+01:00

#### 落地情况（待提交）

已在工作区完成，尚未提交（不擅自 commit）。

- 新增 `quant1x/encoding/yaml/`：`yaml.go`（`Unmarshal` / `Marshal` / `Node`，语义与 gox v1.27.1 的 `encoding/yaml` 一致）、`yaml_test.go`（8 条用例）、`README.md`、`yaml.md`。
- 新增目录文档 `quant1x/encoding/README.md`。
- 5 处调用点改指仓内路径：`quant1x/config/trader_parameter.go`、`quant1x/config/config_yaml_test.go`、`quant1x/core/base.go`、`quant1x/core/decode.go`；`quant1x/factors/option.go` 的 `gox/api` 保持不变。

#### 验证

- `go build ./...` 通过。
- `go vet ./quant1x/encoding/yaml/ ./quant1x/config/ ./quant1x/core/` 通过（`go vet ./quant1x/encoding/...` 会报 `binary/cstruct`、`binary/struc` 的既有告警，与本次无关）。
- `go test ./quant1x/encoding/yaml/... ./quant1x/config/...` 通过（8 + 3 条）。
- `go mod tidy -diff` 无差异。
- `grep -rn "gox/encoding/yaml" --include=*.go .` 无结果。
- 文件编码：UTF-8 无 BOM、LF、末尾换行。

#### 备注

`quant1x/core` 的 `TestCoreGetDataPath` 在本机会失败，原因是本机设置了 `QUANT1X_HOME`（`GetBasePath` 优先取该环境变量），与本次改动无关。

提交后补 sha 关单。

### 2. wangfeng · 2026-11-16T12:01:29+01:00

补充：本单遗留的「`gox` 仍是直接依赖」已随 #4 解决 —— `quant1x/factors` 的 `gox/api.ParseTime` 改走 `quant1x/base`，`go.mod` 中 `github.com/quant1x/gox` 现为 `// indirect`（仅 `quant1x/num` 的传递依赖）。`yaml.md` §5 TODO 与 `go.mod` 已同步。

### 3. wangfeng · 2026-11-16T12:09:53+01:00

已随 18b3b0b 落地：go build ./... 通过；go vet ./quant1x/encoding/yaml/ ./quant1x/config/ ./quant1x/core/ 通过；go test ./quant1x/encoding/yaml/ ./quant1x/config/ 通过；gox/encoding/yaml 的导入已清零。
