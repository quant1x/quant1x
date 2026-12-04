# 41. 任务[python]：以 quant1x/io 为准裁撤独立的 quant1x/net 包

| 项 | 值 |
| --- | --- |
| 工单 | #41 |
| 状态 | closed |
| 标签 | status/已完成 |
| 里程碑 | - |
| 指派 | - |
| 创建 | 2026-11-27T12:04:53+01:00 |
| 关闭 | 2026-11-27T14:19:54+01:00 |
| 链接 | <https://codeberg.org/quant1x/quant1x/issues/41> |

## 正文

### 背景

`quant1x/net` 与 `quant1x/io` 里的 Python 连接池是同一份代码的两份副本（2025-12-09 `将net并入io` 之后
又在 2026-02-04 `调整模块路径` 重建），今天逻辑等价，但已经出现分歧：

- 日志后端不同：io 用 stdlib `logging`（`%s`），net 用 `quant1x.log.logger`（loguru，`{}`）；
- 端点耗尽告警：io `warning`，net 已降为 `debug`；
- 新建连接日志内容、`network_handler` 类型标注不同；
- 维护历史分叉：仅改 net/*.py 的提交 5 个，仅改 io/*.py 的 2 个。

而 io 是跨语言 spec 所在（`connection_pool.h/.rs/.go`、`endpoint.h/.rs/.go`、`operation_handler.h/.rs/.go`），
net 是纯 Python、没有 README、没有测试；生产侧 `quant1x/contrib/data/tdx/{client,config,protocol}.py`
却指向 net，形成“spec 在 io、生产在 net、两边靠复制同步”的局面。

另外 `tests/test_connection_pool.py` 已经双重失效：`from quant1x.io.operation_handler import OperationHandler`
导入的名字不存在（模块里叫 `NetworkOperationHandler`）；即便改对导入，`acquire()` 返回的是
`ConnectionHandle`，测试却断言 `conn.is_open()` / `conn.endpoint`，实测 `AttributeError`。

### 目标与范围

- 以 `quant1x/io` 为唯一实现，**删除 `quant1x/net` 包**；
- `quant1x/io/connection_pool.py` 的日志统一到 `quant1x.log.logger`（loguru，`{}` 占位），
  stdlib `logging` 退出这个模块 —— 仓库的日志标准是 quant1x.log，两套后端并存的局面一并收掉；
- `quant1x/contrib/data/tdx/{client,config,protocol}.py` 的导入改到 `quant1x.io`；
- 修好 `tests/test_connection_pool.py`，让 io 侧连接池有可执行的用例；
- 其余依赖 stdlib `logging` 的模块按“无环就替换、base 不留日志”的原则处理：
  - `quant1x/base/singleton.py`：删掉 logging（含 `logging.basicConfig`，它会在导入时污染全局根 logger）与全部日志调用；
  - `quant1x/runtime/scheduler.py`：原代码把 `logger` 覆盖成被静音的 apscheduler logger，等于全模块日志不出；
    改用 quant1x.log，apscheduler 自带日志单独静音；
  - `quant1x/__init__.py`：实测无循环导入，改用 quant1x.log；
  - `quant1x/config/config.py`：保留 stdlib logging —— `quant1x.log.logger` 反向依赖它，替换会成环；
- 同步 `quant1x/encoding/README.md` 里对 `quant1x/net` 的引用。

**不做**：不改连接池语义（端点占用/归还、心跳、握手流程保持原样）；不动 io 的 C++/Rust/Go 实现；
不改 CHANGELOG 的历史条目；不新增 `io/conn.py` / `io/handler.py` 之类兼容壳。

### 落地方式

1. tdx 三个模块改为 `from quant1x.io.connection_pool import ConnectionHandle, TcpConnectionPool`、
   `from quant1x.io.operation_handler import NetworkOperationHandler`；
2. `quant1x/io/connection_pool.py`：`logging.getLogger` 换成 `from quant1x.log import logger`，
   17 处 `log.*` 调用改 `logger.*`，7 处 `%s`/`%s:%s` 占位改 `{}`；顺带去掉未使用的 `Tuple` 导入；
3. `git rm -r quant1x/net`；
4. `tests/test_connection_pool.py`：导入改为 `NetworkOperationHandler`；把 `is_open()` / `endpoint`
   断言换成句柄公开 API 的实际往返（dummy server 回声 + `sendall`/`recv`），不再触碰私有字段；
5. `quant1x/base/singleton.py`：删除 logging 导入、`basicConfig`、`logger` 及 8 处日志调用（含只做日志的
   `__del__` 与 `singleton_method` 里的实例校验块）；
6. `quant1x/runtime/scheduler.py`：`import logging` 留在标准库组，apscheduler 静音改用 `_apscheduler_logger`，
   `logger` 恢复为 quant1x.log；
7. `quant1x/__init__.py`：`_logger` 换成 `logger`，占位符 `%s` → `{}`；
8. `quant1x/log/logger.py`：配置从模块级 `if not getattr(__logger, "_quant1x_configured")` 改成
   `LoggingSetup(ThreadSafeSingletonABC)` 单例（LAZY），包入口与各模块共用同一个实例，多线程并发取实例
   只注册一组 sink。

### 验收标准

- `grep -rn "quant1x\.net" --include=*.py .` 无结果（CHANGELOG.md 的历史条目除外）；
- `python -m pytest tests/test_connection_pool.py -q` 通过；
- `python -c "import quant1x.contrib.data.tdx.client, quant1x.contrib.data.tdx.protocol, quant1x.contrib.data.tdx.config"` 通过；
- `quant1x/net/` 目录不存在；
- `grep -rn "import logging" quant1x` 只剩 `quant1x/config/config.py`（循环依赖）与
  `quant1x/runtime/scheduler.py`（apscheduler 静音）。

### 涉及语言与模块

Python：`quant1x/net`（删除）、`quant1x/io/connection_pool.py`（日志后端）、`quant1x/log/logger.py`（配置单例）、
`quant1x/contrib/data/tdx`、`tests/test_connection_pool.py`、`quant1x/base/singleton.py`、
`quant1x/runtime/scheduler.py`、`quant1x/__init__.py`、`quant1x/encoding/README.md`。
不涉及 C++ / Rust / Go / Zig 源码与数据契约。

### 风险与兼容性

- 破坏性：`import quant1x.net.*` 不再可用。仓库内唯一使用方是 tdx，已同批迁移；外部若有引用需改到
  `quant1x.io.connection_pool` / `quant1x.io.operation_handler`。
- 日志：io 侧输出从 stdlib logging 切到 loguru（统一格式、落到 `quant1x.log` 的文件/控制台 sink），
  调用点与级别不变；端点耗尽仍是 `warning`，不会像 net 那样静默。
- `quant1x/__init__.py` 引入 quant1x.log 后，`import quant1x` 会连带初始化 loguru 与 config（读取配置、
  创建日志目录，并打一行 INFO）；配置已收进 `LoggingSetup` 单例，进程内只执行一次，8 线程并发取实例
  仍只有一组 sink（stderr + file）。
- `quant1x/base/singleton.py` 不再调用 `logging.basicConfig`，也不再输出日志；原先依赖它配置根 logger 的
  调用方需自行配置。
- `quant1x/runtime/scheduler.py` 的日志从被静音的 `apscheduler` logger 换成 quant1x.log，级别与内容不变，
  但**会真正输出**了（此前 `logger.setLevel(CRITICAL)` 把本模块日志一并吞掉）。
- tdx 侧行为差异共两点：端点耗尽日志由 `debug` 变回 `warning`；新建连接日志不再携带 host:port。
  连接池语义、公开方法、返回类型不变。

## 评论

### 1. wangfeng · 2026-11-27T14:19:49+01:00

已随 5ea632e 落地：quant1x/net 已删除，tdx 的 client/protocol/config 改走 quant1x.io；日志统一到 quant1x.log（LoggerSetup 为 LoggingSetup 单例）。验证：pytest tests/test_connection_pool.py -q 1 passed；import quant1x / io.connection_pool / tdx.client / runtime.scheduler 均通过；8 线程并发取单例后 handlers 仍为 2、get_instance_count() 为 1；grep "quant1x.net" 无残留（CHANGELOG 历史条目除外）。
