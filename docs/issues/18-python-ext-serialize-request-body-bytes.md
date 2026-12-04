# 18. 任务[python]：ext 协议 serialize_request_body 返回真正的 bytes

| 项 | 值 |
| --- | --- |
| 工单 | #18 |
| 状态 | closed |
| 标签 | kind/任务, status/已完成 |
| 里程碑 | - |
| 指派 | - |
| 创建 | 2026-11-16T22:11:47+01:00 |
| 关闭 | 2026-11-16T22:12:12+01:00 |
| 链接 | <https://codeberg.org/quant1x/quant1x/issues/18> |

## 正文

### 背景

`pyright` 在 `quant1x/contrib/data/tdx/level1/ext/__init__.py` 报 6 处 `reportReturnType`：方法声明 `-> bytes`，实际返回 `bytearray`。Pyright 新版默认不再把 `bytearray` / `memoryview` 当作 `bytes` 的子类型，所以这类返回都是类型错误。

### 目标与范围

- 6 处 `serialize_request_body(self) -> bytes` 的返回改成真正的 `bytes`：
  - `return padding` / `return pkg` / `return body`（`bytearray` 构建）→ 包一层 `bytes(...)`；
  - `return bytearray.fromhex(...)`（2 处）→ `bytes.fromhex(...)`。
- **不做**：不改协议字段与拼接逻辑；不改其它 `-> bytes` 方法（它们的 `body` 来自 `struct.pack`，本来就是 `bytes`）。

### 验收标准

- `pyright quant1x/contrib/data/tdx/level1/ext/__init__.py` 0 errors。
- 全包 `pyright quant1x` 不再出现 bytearray 相关报告。
- 高改动文件 `py_compile` 通过。

### 涉及语言与模块

| 语言 | 模块 | 落地范围 |
| --- | --- | --- |
| python | `quant1x/contrib/data/tdx/level1/ext/__init__.py` | 返回类型 |
| 其它语言 | — | 不涉及 |

### 风险与兼容性

- 内容与长度不变；调用方（`protocol.py`）只做 `len()` 与字节拼接，不修改返回值，换成不可变 `bytes` 无影响。

## 评论

### 1. wangfeng · 2026-11-16T22:12:06+01:00

已随提交落地：6 处 serialize_request_body 返回真正的 bytes（4 处包 bytes()，2 处 bytes.fromhex）。验证：pyright quant1x/contrib/data/tdx/level1/ext/__init__.py 0 errors；全包 pyright 不再有 bytearray 报告；py_compile 通过。
