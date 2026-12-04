# 4. 任务[factors]：时间解析改用 base，去掉 gox/api.ParseTime 依赖

| 项 | 值 |
| --- | --- |
| 工单 | #4 |
| 状态 | closed |
| 标签 | kind/任务, status/已完成 |
| 里程碑 | - |
| 指派 | - |
| 创建 | 2026-11-16T11:58:32+01:00 |
| 关闭 | 2026-11-16T12:10:33+01:00 |
| 链接 | <https://codeberg.org/quant1x/quant1x/issues/4> |

## 正文

### 背景

`quant1x/factors` 仍直接用 `github.com/quant1x/gox/api.ParseTime`（`quant1x/factors/option.go` 3 处），而仓内 `quant1x/base/time.go` 已有同类能力（`ParseDate` / `ParseTime`，C++ 侧 `parse_date` / `parse_time` 对位）。这是 `gox` 至今仍留在 `go.mod` 直接依赖块的原因。

对比两边能力，base 的本土实现比 gox 少了三种格式：`060102`（yyMMdd）、`20060102150405`（14 位紧凑日期时间）、`2006-01-02 15:04:05.000`（带毫秒）。直接切换会缩小可解析范围。

### 目标与范围

- `quant1x/factors/option.go` 的 3 处 `api.ParseTime` 改为走 `quant1x/base`，去掉 `gox/api` 导入。
- 补齐 `quant1x/base/time.go` 的日期格式表，覆盖 gox 原有的 6 / 8 / 10 / 14 / 19 / 23 位输入。
- `go mod tidy` 后 `github.com/quant1x/gox` 由直接依赖降为间接依赖（`quant1x/num` → `gox/logger`、`gox/exception`）。
- **不做**：不给 `base` 新增返回 `(time.Time, error)` 的公开 API（沿用 `ParseDate` 的「0 表示无法解析」既有约定）；不动 `data/meta.ParseTimestamp`；不改 Python / C++ / Rust / Zig。

### 验收标准

- `go build ./...`、`go vet ./quant1x/factors/ ./quant1x/base/` 通过。
- `go test ./quant1x/base/ ./quant1x/encoding/yaml/ ./quant1x/config/` 通过；`factors` 中时间解析的用例通过（其余用例依赖在线行情，按既有约定跳过或忽略）。
- `grep -rn "gox/api" --include=*.go quant1x` 无结果。
- `go mod tidy` 后 `go.mod` 中 `github.com/quant1x/gox` 位于间接依赖块。

### 涉及语言与模块

| 语言 | 模块 | 落地范围 |
| --- | --- | --- |
| Go | `quant1x/factors`、`quant1x/base` | 调用点改指 + 日期格式表补齐 + 用例 |
| Python / C++ / Rust / Zig | — | 不涉及（`C++ parse_date` 的格式表本就比 Go 宽，无需改动） |

### 风险与兼容性

- `base.ParseDate` 只**扩大**可解析格式，既有输入的返回值不变；无法解析仍返回 0。
- `factors` 的「无效的交易日期」错误文案保持原样；`OptionRiskIndicatorSSE` 里忽略错误的用法保持原样（落零值时间）。
- `time.UnixMilli` 与 `time.ParseInLocation(..., time.Local)` 得到同一时刻，到期日天数计算不受影响。
- 公开 API 无变化；`gox` 仍在模块图中（`num` 依赖），但不再被本仓代码直接引用。

## 评论

### 1. wangfeng · 2026-11-16T12:01:19+01:00

#### 落地情况（待提交）

- `quant1x/base/time.go`：`dateTimeLayouts` 补 `060102`（YYMMDD）、`20060102150405`（14 位紧凑日期时间）、`2006-01-02 15:04:05.000`（带毫秒），覆盖 gox `api.ParseTime` 原有的 6 / 8 / 10 / 14 / 19 / 23 位输入。
- `quant1x/factors/option.go`：3 处 `api.ParseTime` 改为本文件内的 `parseTradeDate`（`base.ParseDate` + `time.UnixMilli`，0 视为无法解析并返回 `无效的交易日期: %s`），删除 `gox/api` 导入，改引 `quant1x/base`。
- `quant1x/factors/option_test.go`：新增 `TestParseTradeDate`（5 种格式 + 3 种非法输入）。
- `quant1x/base/time_test.go`：`TestParseDate` 补 3 条新格式。
- `go.mod`：`github.com/quant1x/gox` 由直接依赖降为 `// indirect`（仅剩 `quant1x/num` → `gox/logger`、`gox/exception` 的传递链）。

#### 验证

- `go build ./...` 通过。
- `go vet ./quant1x/base/ ./quant1x/factors/ ./quant1x/encoding/yaml/ ./quant1x/config/` 通过。
- `go test ./quant1x/base/ ./quant1x/encoding/yaml/ ./quant1x/config/` 通过；`go test ./quant1x/factors/ -run TestParseTradeDate` 通过。
- `go mod tidy` 后 gox 位于间接依赖块；`grep -rn "quant1x/gox" --include=*.go quant1x` 只剩 `encoding/yaml/yaml.go` 的来源说明注释。
- gofmt 无差异；改动文件 UTF-8 无 BOM、LF、末尾换行。

#### 备注

没有给 `base` 新增 `(time.Time, error)` 的公开 API：`ParseDate` / `ParseTime` 的「0 表示无法解析」是既有契约（C++ `parse_date` 对位），沿用它可以避免只在一门语言里造接口；本次只把缺失的格式补齐。

`factors` 其余用例依赖在线行情接口（`OptionFinanceBoard` / `OptionRiskIndicatorSSE`），按既有约定不在离线环境执行。

提交后补 sha 关单。

### 2. wangfeng · 2026-11-16T12:10:29+01:00

已随 761a374 落地：go.mod 中 github.com/quant1x/gox 降为间接依赖；go test ./quant1x/base/ 与 go test ./quant1x/factors/ -run TestParseTradeDate 通过；base 新增三种格式的正反用例。
