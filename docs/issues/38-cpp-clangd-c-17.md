# 38. 修复[cpp]：clangd 把嵌套命名空间误报为 C++17 扩展（缺编译数据库）

| 项 | 值 |
| --- | --- |
| 工单 | #38 |
| 状态 | closed |
| 标签 | kind/任务, status/已完成 |
| 里程碑 | - |
| 指派 | - |
| 创建 | 2026-11-27T07:14:30+01:00 |
| 关闭 | 2026-11-27T07:14:31+01:00 |
| 链接 | <https://codeberg.org/quant1x/quant1x/issues/38> |

## 正文

### 现象

IDE 的 clangd 静态检查在 C++20 项目里报 512 处：

```
nested namespace definition is a C++17 extension; define each namespace separately (fix available)
```

### 根因

clangd 在仓库根目录找不到 `compile_commands.json` 时按默认参数解析，`clangd --check` 的
cc1 参数显示 `-std=c++14`：

```
-std=c++14 ... -x objective-c++-header quant1x/pandas/dataframe.h
```

项目基线是 C++20（CMake `CMAKE_CXX_STANDARD=20`、Meson `cpp_std=c++20`），于是大量
`namespace quant1x::pandas` 一类嵌套命名空间被当成 C++17 扩展。

### 处理

- 根目录新增 `.clangd`：
  - `CompilationDatabase: build-meson/build`：Meson 生成的完整编译参数（include / define / std）；
  - `Add: [-std=c++20]`：数据库缺失时兜底，避免退回 C++14。
- `BUILDING.md` 新增 §2.12「IDE 与静态检查（clangd / clang-tidy）」，说明数据库来源、
  用 CMake 时的替代做法（Ninja + `-DCMAKE_EXPORT_COMPILE_COMMANDS=ON`），以及
  「不要为了迁就工具把嵌套命名空间拆开」。
- 不改代码：512 处全是工具配置问题，改写命名空间只会平白增加缩进层级。

### 验收

| 检查 | 结果 |
| --- | --- |
| `clangd --check=quant1x/pandas/dataframe.h` | 加载 `build-meson/build/compile_commands.json`，`-std=c++20`，`C++17 extension` 0 处、`file not found` 0 处 |
| `clangd --check=quant1x/num/ndarray.h` | 同上（clangd 推断到 `quant1x/app.cpp` 的编译参数） |

## 评论

（无）
