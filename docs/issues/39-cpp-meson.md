# 39. 重构[cpp]：C++ 测试按模块合并目标并接入 Meson 测试

| 项 | 值 |
| --- | --- |
| 工单 | #39 |
| 状态 | closed |
| 标签 | kind/任务, status/已完成 |
| 里程碑 | - |
| 指派 | - |
| 创建 | 2026-11-27T07:43:03+01:00 |
| 关闭 | 2026-11-27T07:43:04+01:00 |
| 链接 | <https://codeberg.org/quant1x/quant1x/issues/39> |

## 正文

### 现状与问题

- `tests/` 下 89 个 `*.cpp`：64 个 Catch2 文件各自编成一个可执行（`catch2-tdd-*`），17 个自带 `main` 的 app，2 个 gtest。
- `quant1x.lib` 是 1.1 GB 的静态库，每个测试 exe 都要链接一遍；实测单次链接 3～9 s，64 次纯属浪费。
- `ctest` 之前只有 8 个条目：`include(Catch)` 没做，`catch_discover_tests` 不存在，只能整包一个条目。
- 默认 `cmake --build` 会把全部测试编译出来，日常构建被拖慢。

### 处理

1. Catch2 用例按模块合并成 4 个可执行（`num` / `data` / `runtime` / `contrib`），
   每个 exe 只链接一次静态库；`app-*`（对拍/演示）与 `gtest-*` 保持独立。
2. 全部测试目标 `EXCLUDE_FROM_ALL`，新增 `tests` 聚合目标；默认构建只编库与 `q1x`。
3. `include(Catch)` 启用 `catch_discover_tests`：每条 `TEST_CASE` 一个 ctest 条目、独立进程，
   用例粒度与崩溃隔离不受合并影响。
4. Meson 同步：同一份分组清单，`catch2-with-main` / `gtest_main` 走 pkg-config，
   `build_by_default: false`——`meson compile` 不构建，`meson test` 按需构建并运行。

### 合并前修掉的问题

| 文件 | 问题 |
| --- | --- |
| `tdd-asio.cpp` | 两个 `TEST_CASE` 同名 |
| `tdd-all.cpp` / `tdd-cron.cpp` | `test_once` 非 static，同组重复定义 |
| `tdd-datasets.cpp` | `XTENSOR_USE_XSIMD` 重复定义（C4005 → /WX 报错） |
| `test-iconv.cpp` | `size_t → int` 窄化告警升级为错误 |
| `test-multibar.cpp` / `tdd-backtest-release.cpp` | 进度条仍在用已删除的 indicators，迁到 mpb |
| `tdd-strategies.cpp` | 残留 indicators 头 |
| `tdd-backtest-ashare.cpp` | 去掉多余 test.h 后缺 `<map>` / `<windows.h>` |
| `test_fp_growth.cpp` / `tdd-backtest-release.cpp` | 自带 `main`，会顶掉 Catch2WithMain，改为 app 目标 |

### 验收

| 检查 | 结果 |
| --- | --- |
| `--target tests` | 构建通过 |
| `ctest -N` | 282 条（num 97 / data 77 / runtime 78 / contrib 24 + app 6） |
| `ctest -R "rolling\|formula\|ndarray\|series\|dataframe"` | 19/19 通过（1 条 SKIP） |
| `meson compile` | 只构建库与 q1x，不构建测试 |
| `meson test catch2-num` | 构建并运行成功（该组含本地数据依赖用例） |

### 仍未纳入

- `tdd-snapshot.cpp`：capnp 头在 MSVC 下触发 `mswsockdef.h` 的 `UCHAR` 语法错误；
- `tdd-ta.cpp`：gtest，仍按旧 `ta::Series` 接口编写。

## 评论

（无）
