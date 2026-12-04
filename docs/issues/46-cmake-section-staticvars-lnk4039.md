# 46. 修复[cmake]：删除指向不存在节的 /SECTION:.staticvars，消除 LNK4039

| 项 | 值 |
| --- | --- |
| 工单 | #46 |
| 状态 | closed |
| 标签 | kind/任务, status/已完成 |
| 里程碑 | - |
| 指派 | - |
| 创建 | 2026-11-29T02:31:13+01:00 |
| 关闭 | 2026-11-29T02:35:13+01:00 |
| 链接 | <https://codeberg.org/quant1x/quant1x/issues/46> |

## 正文

### 背景

Release 链接时每个可执行目标都报：

```
LINK : warning LNK4039: 用 /SECTION 选项指定的节“.staticvars”不存在
```

来源是 `cmake/compile_options.cmake` 的 MSVC 高级保护段：

```cmake
        # 确保静态变量在独立段
        target_link_options(global_compile_options INTERFACE /SECTION:.staticvars,RWS)
```

`/SECTION` 只是给「已存在的节」改名/改属性，不会创建节。而全仓没有任何 `#pragma section(".staticvars", read, write)`、`__declspec(allocate(".staticvars"))`，也没有 GCC 侧 `-fdata-sections` 的 MSVC 对等开关能把静态变量拆进独立段（`/Gy` 只拆函数），所以这个节从来不存在——该指令是意图未落地的残留，只会给每次链接刷一条 LNK4039。

### 目标与范围

删掉该 `target_link_options(... /SECTION:.staticvars,RWS)` 及其注释，保留同一 `if` 里的 `/volatile:iso`、`/Zc:threadSafeInit-` 等编译选项。

不做什么：不新增 `#pragma section` / `__declspec(allocate)` 去凭空创建该节（那会改变静态变量的落段与初始化行为）；不动其它段与 GC 相关选项。

### 验收标准

- `cmake -S . -B build-msvc` 无 `CMake Warning`，`Configuring done` / `Generating done` 正常；
- 生成的各 `.vcxproj` 链接选项中不再出现 `.staticvars`；
- 重新链接任一可执行目标不再出现 LNK4039。

### 涉及语言与模块

仅 CMake 构建配置：`cmake/compile_options.cmake`。不涉及源码、产物格式与公开 API。

### 风险与兼容性

链接选项只减不加：原先指向不存在段的指令被移除，无任何目标曾真正生成过该节，故对产物无影响。

## 评论

### 1. wangfeng · 2026-11-29T02:35:11+01:00

已随 `c43077a` 落地（分支 `0.9.x`）。

- 删除 `target_link_options(global_compile_options INTERFACE /SECTION:.staticvars,RWS)` 及其注释；`/SECTION` 只改已存在节的属性、不创建节，全仓无 `#pragma section(".staticvars")` / `__declspec(allocate(".staticvars"))`，MSVC 也无 `-fdata-sections` 的对等开关，该节从来不存在
- 同段内 `/volatile:iso`、`/Zc:threadSafeInit-` 保持不变；未新增任何造节的 pragma

验证：

- `cmake -S . -B build-msvc` 无 `CMake Warning`，`Configuring done` / `Generating done` 正常
- 生成的 `build-msvc/*.vcxproj`（含 `benches/`）中 `staticvars` 出现次数为 0，链接命令行不再带 `/SECTION:.staticvars,RWS`
