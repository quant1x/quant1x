# 25. 任务[python]：可忽略的异常标注 S110，裸 except 收窄

| 项 | 值 |
| --- | --- |
| 工单 | #25 |
| 状态 | closed |
| 标签 | kind/任务, status/已完成 |
| 里程碑 | - |
| 指派 | - |
| 创建 | 2026-11-16T23:24:21+01:00 |
| 关闭 | 2026-11-16T23:25:01+01:00 |
| 链接 | <https://codeberg.org/quant1x/quant1x/issues/25> |

## 正文

### 背景

上一单修掉 `quant1x/__init__.py` 的 3 处 `except: pass` 后，全仓还有 59 处同类（bandit S110），以及 7 处裸 `except:`（E722）。按约定分两类处理：失败真的可忽略的加 `# noqa: S110 - 原因`；失败会影响结果的补日志。

### 目标与范围

- **标注（55 处）**：文件时间设置、缓存标记、套接字选项/关闭连接、dotenv 与文件存在性探测、可选因子字段、临时文件清理、本地缓存读取失败后重取 —— 都加 `# noqa: S110 - <原因>`。
- **补日志（3 处）**：`data/meta/calendar.py` 两处更新交易日历缓存、`contrib/data/tdx/instruments.py` 写证券列表缓存失败，改用 `logger.warning`。
- **裸 except（7 处）**：`base/time.py`、`ext/hk_f10.py` ×2、`tdx/money.py`、`data/schema/adjustment.py`、`learn/regime/regime_switching_framework.py`、`runtime/scheduler.py` 收窄为 `except Exception:`。
- **notebook**：`labs/akshare.ipynb` 的裸 `except:` 一并收窄并标注。
- **不做**：不改业务逻辑；不改成功的处理路径。

### 验收标准

- `ruff check --select S110,E722 .` 全绿。
- 改动文件 `py_compile` 通过；相关模块可导入。

### 涉及语言与模块

| 语言 | 模块 | 落地范围 |
| --- | --- | --- |
| python | `quant1x/base`、`quant1x/config`、`quant1x/core`、`quant1x/data`、`quant1x/io`、`quant1x/net`、`quant1x/runtime`、`quant1x/factors`、`quant1x/contrib/data/tdx`、`tests`、`labs/akshare.ipynb` | 异常处理与注释 |
| 其它语言 | — | 不涉及 |

### 风险与兼容性

- 收窄 `except:` → `except Exception:` 后，`KeyboardInterrupt` / `SystemExit` 不再被吞掉（这正是裸 except 的问题所在）。
- 新增的 warning 只在原来静默失败时出现，正常路径无额外输出。

## 评论

### 1. wangfeng · 2026-11-16T23:24:58+01:00

已随 389e572 落地（29 个文件）：55 处可忽略异常加 # noqa: S110 并写明原因；calendar.py 两处、tdx/instruments.py 一处改为 logger.warning；7 处裸 except 收窄为 except Exception:；labs/akshare.ipynb 同步。验证：ruff check --select S110,E722 . 全绿；改动文件 py_compile 通过；22 个相关模块导入成功。
