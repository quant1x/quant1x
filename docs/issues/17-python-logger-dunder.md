# 17. 任务[python]：logger 改为导出公开名字，去掉 dunder 跨模块导入

| 项 | 值 |
| --- | --- |
| 工单 | #17 |
| 状态 | closed |
| 标签 | kind/任务, status/已完成 |
| 里程碑 | - |
| 指派 | - |
| 创建 | 2026-11-16T21:45:15+01:00 |
| 关闭 | 2026-11-16T21:45:41+01:00 |
| 链接 | <https://codeberg.org/quant1x/quant1x/issues/17> |

## 正文

### 背景

静态检查报 `"logger" is unknown import symbol`。根因在 `quant1x/log/__init__.py`：

```python
from .logger import __logger as logger
```

`__logger` 是模块私有（dunder）名字，跨模块导入时检查器不认这个符号；全仓 20 多处 `from quant1x.log import logger` 因此都可能被标红。

### 目标与范围

- `quant1x/log/__init__.py` 改成 `from .logger import logger`：`logger.py` 末尾本来就有 `logger = __logger` 的公开导出，`__all__` 也已经是 `logger`。
- **不做**：不改 `logger.py` 内部对 `__logger` 的使用；不改各调用方的导入语句。

### 验收标准

- `pyright quant1x/log/__init__.py` 0 errors。
- `from quant1x.log import logger` 实际导入成功，拿到 loguru 的 Logger 实例。

### 涉及语言与模块

| 语言 | 模块 | 落地范围 |
| --- | --- | --- |
| python | `quant1x/log/__init__.py` | 导出名 |
| 其它语言 | — | 不涉及 |

### 风险与兼容性

- 绑定的是同一个 loguru logger 实例，行为不变；`quant1x.log.logger` 公开名与 `__all__` 一致。

## 评论

### 1. wangfeng · 2026-11-16T21:45:31+01:00

已随提交落地：quant1x/log/__init__.py 改为 from .logger import logger（公开名）。验证：pyright quant1x/log/__init__.py 0 errors；from quant1x.log import logger 实测导入成功并拿到 loguru Logger（本机缺 python-dotenv，用 temp/stub 桩补齐依赖链，桩不入库）。
