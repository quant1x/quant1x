# 45. 修复[cmake]：LTO 改用 CMake IPO，消除 link.exe 的 /LTCG 重启提示

| 项 | 值 |
| --- | --- |
| 工单 | #45 |
| 状态 | closed |
| 标签 | kind/任务, status/已完成 |
| 里程碑 | - |
| 指派 | - |
| 创建 | 2026-11-29T02:29:39+01:00 |
| 关闭 | 2026-11-29T02:35:04+01:00 |
| 链接 | <https://codeberg.org/quant1x/quant1x/issues/45> |

## 正文

### 背景

Release 构建时链接器输出：

```
main.obj : 找到 MSIL .netmodule 或使用 /GL 编译的模块；正在使用 /LTCG 重新启动链接；
将 /LTCG 添加到链接命令行以改进链接器性能
```

成因在 `cmake/compile_options.cmake` 的「工程瘦身」段：注释写着「MSVC 使用 /GL 和 /LTCG」，实际只 `target_compile_options(... /GL)` 给了编译侧，链接侧没有对应旗标。`link.exe` 发现对象带 `/GL` 却没有 `/LTCG`，于是丢弃首遍链接、带 `/LTCG` 重来一遍——链接耗时翻倍，增量链接也被隐式关掉（GCC/Clang 的 `-flto` 编译链接同名，故未暴露该问题）。

另外原写法用 `CMAKE_BUILD_TYPE STREQUAL "Release"` 做闸门，但本仓用 VS 17 2022 多配置生成器，该变量对 Debug/Release 都成立，等于 `/GL` 也压给了 Debug。

### 目标与范围

- 改用 CMake 的 IPO 机制（`INTERPROCEDURAL_OPTIMIZATION`），由 CMake 成对下发编译侧与链接侧旗标（MSVC: `/GL` + `/LTCG`，GCC/Clang: `-flto`）；
- 按配置开启（`RELEASE` / `MINSIZEREL` / `RELWITHDEBINFO`），Debug 不参与 LTO；
- 用 `check_ipo_supported()` 做能力检测，不支持时降级为 STATUS 提示而不是中断配置。

不做什么：不动优化级别与其它编译选项；不改各目标自身的源码与依赖。

### 验收标准

- `cmake -S . -B build-msvc` 输出 IPO 状态行且无 `CMake Warning`；
- 生成的 vcxproj 中 `<WholeProgramOptimization>true</WholeProgramOptimization>` 仅出现在 Release 配置；
- 实编单个 TU 的命令行含 `/GL`；
- 链接命令行含 `/LTCG`，构建输出不再出现「正在使用 /LTCG 重新启动链接」提示；
- Debug 配置的编译命令行不含 `/GL`。

### 涉及语言与模块

仅 CMake 构建配置：`cmake/compile_options.cmake`。不涉及 C++/Python/Rust/Go 源码与跨语言语义。

### 风险与兼容性

编译旗标变化会让 `build-msvc` 下的对象与静态库全量重编一次，属预期的一次性成本；对外 API、产物格式与默认行为不变。

## 评论

### 1. wangfeng · 2026-11-29T02:35:01+01:00

已随 `72b28f7` 落地（分支 `0.9.x`）。

- 「工程瘦身」段不再手写 `-flto` / `/GL` 塞进 `INTERFACE_COMPILE_OPTIONS`，改由 CMake 的 INTERPROCEDURAL_OPTIMIZATION 成对下发：MSVC `/GL` + `/LTCG`，GCC/Clang `-flto`
- 按配置开启 `RELEASE` / `MINSIZEREL` / `RELWITHDEBINFO`：本仓是 VS 多配置生成器，原先 `CMAKE_BUILD_TYPE` 闸门对 Debug 同样成立，等于 `/GL` 也压给了 Debug
- 能力检测改用 `check_ipo_supported()`，不支持时输出 STATUS 而非中断配置

验证：

- `cmake -S . -B build-msvc` → `-- IPO/LTO enabled for Release configs (flags issued by CMake)`，无 `CMake Warning`
- `build-msvc/quant1x.vcxproj` 的 `<WholeProgramOptimization>true</WholeProgramOptimization>` 仅出现在 `Release|x64`，Debug 配置不含
- `msbuild q1x.vcxproj /t:ClCompile /p:SelectedFiles=main.cpp` 的编译命令行含 `/O2 /Ob2 /GL`
- 最小工程（同 VS 17 2022 生成器 + IPO）实测链接命令为 `/LTCG:incremental ...`，构建输出不再出现「正在使用 /LTCG 重新启动链接」提示
- 整树 Release 构建已跑通，「正在生成代码 / All 5353 functions were compiled」即 LTCG 实际生效
