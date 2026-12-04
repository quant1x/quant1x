# 36. 任务[tests]：记录 Go 与 NumPy 的 1 ULP 差异与 FMA 折叠处理

| 项 | 值 |
| --- | --- |
| 工单 | #36 |
| 状态 | closed |
| 标签 | kind/任务, status/已完成 |
| 里程碑 | - |
| 指派 | - |
| 创建 | 2026-11-27T03:10:37+01:00 |
| 关闭 | 2026-11-27T03:10:37+01:00 |
| 链接 | <https://codeberg.org/quant1x/quant1x/issues/36> |

## 正文

### 背景

Go 的 `math.Log` / `math.Pow` 是纯 Go 实现，与 NumPy 使用的 libm 在末位相差至多 1 ULP；另外
`GOAMD64>=v3` 时 Go 编译器会把 `a*b + c` 折叠成 FMA，改变递推 / 归约的末位结果。两者都会破坏
与 Python spec 的逐位对拍。

### 目标与范围

- 记录上述两条跨语言差异与已采用的处理口径，供后续维护者查证；
- 不在本单范围内：重写 Go 的 `log` / `pow` 以对齐 libm，或关闭 Go 的 FMA 优化。

### 处理口径

- `quant1x/num`、`quant1x/formula` 中所有乘加递推 / 累加用 `//go:noinline mulOnly` 阻断 FMA；
- Go 对拍（`num_parity_test.go` / `formula_parity_test.go`）对 `log` / `pow` 按相对误差 1e-12 比较，
  其余算术、归约、滚动、指标逐位相等；
- 已在 `num.md` / `formula.md` 的测试表注明。

### 验收标准

- `go test ./quant1x/num/ ./quant1x/formula/ ./quant1x/indicators/` 全部通过；
- 文档说明与实际实现对得上。

### 涉及语言与模块

Go：`quant1x/num`、`quant1x/formula`、`quant1x/indicators`；文档 `num.md`、`formula.md`。

### 风险与兼容性

无公开 API 变化；仅记录测试口径。已随 c8c3394 / 4c3b6e6 落地。

## 评论

（无）
