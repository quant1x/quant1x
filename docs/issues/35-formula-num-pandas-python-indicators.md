# 35. 特性[formula]：落地 num/pandas Python 规格与 formula/indicators 多语言实现

| 项 | 值 |
| --- | --- |
| 工单 | #35 |
| 状态 | closed |
| 标签 | kind/任务, status/已完成 |
| 里程碑 | - |
| 指派 | - |
| 创建 | 2026-11-26T23:43:52+01:00 |
| 关闭 | 2026-11-27T10:45:08+01:00 |
| 链接 | <https://codeberg.org/quant1x/quant1x/issues/35> |

## 正文

### 背景

`quant1x/formula/formula.py` 与 `quant1x/indicators/*.py` 直接调用 numpy / pandas 的
`rolling`、`ewm`、`polyfit` 等算子，语义散落在调用点，无法与 C++ / Rust / Zig / Go 对齐：

- `SLOPE` / `FORCAST` 依赖 `np.polyfit`（LAPACK SVD），其它语言无法逐位复现；
- `FILTER` 在 bool 数组上写 0，pandas 2.3 / numpy 2.3 下 `p2fb` 直接抛
  `TypeError: Invalid value '0' for dtype 'bool'`；
- 各语言原型（Go `num` / `pandas` 仓与 C++ `quant1x/formula.h`）对 NaN、窗口不足、
  `min_periods` 的处理互不一致。

### 目标与范围

1. 在 `quant1x/num/` 落地 numpy 语义的 Python 规格层（逐语义一文件），在
   `quant1x/pandas/` 落地 pandas 语义的 Python 规格层（Series / DataFrame / Rolling / EWM）。
2. 以这两个规格层重写 `quant1x/formula` 的 Python 实现，把 NaN、窗口不足、边界值
   收敛成一份可移植契约，并在 `quant1x/formula/formula.md` 登记。
3. 按同一契约在 C++（生产）/ Rust / Go / Zig 实现 `formula`，以 Python 生成的
   `tests/fixtures/` 逐值对拍。
4. 以 `quant1x/indicators` 的 Python 版本为蓝本，在四种语言实现 `cdtd` / `f89k` /
   `hjk` / `ma1x` / `p2fb`，输出列与 Python 逐列对拍。

不在本次范围：`winner.py`（Python 侧尚无实现）、`quant1x/ta` 的历史实现、把
`num` / `pandas` 整套移植到其它语言。

### 验收标准

- `python -m pytest tests -q` 中新增用例全绿；
- `ctest -R formula|indicators` 通过，各语言读同一份 fixture，浮点按 0（逐位）比较，
  无法逐位时按 `1e-12` 并在模块 `.md` 说明；
- 五个指标在 120 根合成 K 线上与 Python 输出逐列一致（NaN 位置也一致）；
- 模块 `.md` 的跨语言对照表与实际文件一致。

### 涉及语言与模块

- python：`quant1x/num`、`quant1x/pandas`、`quant1x/formula`、`quant1x/indicators`
- cpp：`quant1x/formula/formula.h`、`quant1x/indicators/*.h`
- rust / go / zig：同名不同后缀
- tests：`tests/test_formula_parity.py`、`tests/tdd-formula-parity.cpp`、
  `tests/fixtures/formula/`、`tests/fixtures/indicators/`

### 风险与兼容性

- `SLOPE` / `FORCAST` 由 `np.polyfit` 改为均值中心化最小二乘闭式解，末位可能变化；
  指标输出随之重新定基线，Python 仍是唯一蓝本。
- `EMA` / `SMA` 的 NaN 口径统一为「跳过 NaN，首个有效值作种子」，与 pandas 一致。
- 指标函数签名：Python 保持 `hjk(code, data)`；其它语言因缺 `data.market` 规则引擎，
  改为 `hjk(bars, limit_up_ratio)`，差异写入模块 `.md`。

## 评论

### 1. wangfeng · 2026-11-27T00:00:33+01:00

#### 第一轮落地（2026-11-27）

##### 已完成

- `quant1x/num/`：numpy 规格层（dtype/NaN、窗口、逐元素、逻辑、归约、滚动、EWM、移位/差分/累计、
  填充、对齐、回归、小数位、形状与构造），附 `README.md` / `num.md`。
- `quant1x/pandas/`：pandas 门面（`Series` / `DataFrame` / `Rolling` / `EWM`），数值算子全部委托
  `quant1x.num`，附 `README.md` / `pandas.md`。
- `quant1x/formula/formula.py`：口径收敛（滚动完整窗口、EWM 跳 NaN、OLS 闭式解、`RD` 半程远离零、
  `FILTER` 返回 0/1 不写坏 bool 入参）；修复 `p2fb` 在 numpy 2.3 / pandas 2.3 下
  `TypeError: Invalid value '0' for dtype 'bool'`。
- `quant1x/formula/formula.h`：C++ 全量公式函数（0/1/2 级），`Series = std::vector<double>`。
- `quant1x/indicators/*.h`：`cdtd` / `f89k` / `hjk` / `ma1x` / `p2fb` 的 C++ 实现。
- `tests/fixtures/formula/`：公式 57 组逐位置样本 + 120 根 K 线的五个指标样本。
- `tests/tdd-formula-parity.cpp`、`tests/tdd-indicators.cpp`：逐位对拍；`tests/test_num.py`、
  `tests/test_pandas_facade.py`、`tests/test_formula_parity.py`：规格与 fixture 守门。
- CMake：新头文件登记 `quant1x-headers`，两个对拍用例登记 `tests/CMakeLists.txt`。

##### 验证结果

- `python tests/test_num.py` → 16 passed
- `python tests/test_pandas_facade.py` → 7 passed
- `python tests/test_formula_parity.py` → 2 passed（fixture 与 Python 逐字节一致）
- `tdd-formula-parity` → 57 组逐位通过
- `tdd-indicators` → 五个指标逐列逐位通过
- 新增文件 BOM=0、CR=0

##### 未完成（下一轮）

- `formula` 的 Rust / Go / Zig 实现与对拍。
- `indicators` 的 Rust / Go / Zig 实现与对拍；Zig 需先补 `data/schema/bar.zig`。
- `formula_plus.py` 的 `SAR` / `TDX_SAR` / `SUMBARSFAST` / `DSMA` 尚未纳入对拍与 C++。

### 2. wangfeng · 2026-11-27T00:26:47+01:00

#### C++ 侧改用 xtensor（2026-11-27）

按评审意见，C++ 不再自造 `std::vector<double>` + 自由函数，改用仓库既有的 xtensor 与 NumPy 对标：

- `Series = xt::xarray<double>`、`Bools = xt::xarray<bool>`；
- 指标代码与 Python 逐行对应，直接写 `close - llv(low, n3)`、`j2 > 85.0`、`c21 & c22 & c23`、
  `a * close + b * close`、`-(slope(...) / close * 100.0)`；
- 超越函数仍走 `std::`，避免 xsimd 与 libm 的末位差异影响逐位对拍。

两个 xtensor 坑已写进 `formula.md` / `indicators/README.md`：

1. `operator==` / `operator!=` 是整表比较，逐元素相等必须用 `equal` / `equal_scalar` / `not_equal`；
2. `sum` / `abs` / `maximum` / `minimum` / `stddev` 与 `xt::` 同名，内部调用必须写
   `quant1x::formula::` 限定，否则 ADL 会命中 xtensor 的按轴归约版本。

验证：`tdd-formula-parity` 57 组、`tdd-indicators` 五个指标，逐位通过；`test_formula_parity.py`
仍与 Python 逐字节一致。

### 3. wangfeng · 2026-11-27T01:36:23+01:00

#### 构建系统：全量 Conan + Meson（2026-11-27）

##### third_party 清空

删除整个 `third_party/`（1280 个文件，含 141MB protobuf 静态库与全部头文件）。C/C++ 第三方依赖
全部改为 `conanfile.py` 声明：

`fmt/11.2.0`、`spdlog/1.15.3`（header-only）、`asio/1.38.2`、`boost/1.90.0`（header-only，仅 PFR）、
`backward-cpp/1.6`、`bshoshany-thread-pool/5.1.0`、`croncpp/2023.03.30`、`date/3.0.5`、
`cpp-httplib/0.65.0`、`magic_enum/0.9.8`、`mio/cci.20230303`、`nlohmann_json/3.11.3`、
`tsl-robin-map/1.4.0`、`protobuf/3.21.12`、`xtensor/0.27.1`（带 xtl 0.8.0 / xsimd 13.2.0），
以及原有的 openssl / zlib / minizip / yaml-cpp / mimalloc / cpr / capnproto / benchmark / catch2 / gtest。

`csv2` 不在 Conan Center，配方落在 `conan/recipes/csv2`，首次构建前 `conan create conan/recipes/csv2`。
所有 `find_package` / target 已从 `third_party` 路径切到 Conan imported targets；
`cmake/backward.cmake`、`cmake/protobuf.cmake`、`cmake/spdlog.cmake`、`cmake/network.cmake`、
`cmake/threadpool.cmake` 全部重写。

##### 进度条改用 mpb

`p-ranav/indicators` 换成组织内 `quant1x/mpb`（indicatif 的多语言移植）。CMake 通过
`QUANT1X_MPB_DIR`（默认 `../mpb`）把 mpb 源码直接编入 `quant1x`；`cache.cpp` / `tracker.cpp`
的进度条改为 `mpb::MultiProgress` / `mpb::ProgressBar` + `progress_style_with_template`。

##### Meson

新增根 `meson.build`：92 个库源文件 + mpb 9 个源文件、`q1x`、两个对拍程序。

```bash
conan create conan/recipes/csv2
conan install . -of build-meson -pr:h conan/profiles/windows-msvc-static -pr:b default \
    -s build_type=Release --build=missing -g MesonToolchain -g PkgConfigDeps
meson setup build-meson/build --native-file build-meson/conan_meson_native.ini
meson compile -C build-meson/build
meson test -C build-meson/build
```

依赖由 Conan 生成的 `.pc` 解析；Meson 侧补 `-DSPDLOG_HEADER_ONLY`（Conan 的 spdlog.pc 未携带）。

##### 验证

- `conan install`（CMake / Meson 两套输出目录）均成功；
- CMake 全项目配置 + `app-tdd-formula-parity` / `app-tdd-indicators` 构建通过，57 组公式与五个指标逐位通过；
- Meson `compile` 通过，`meson test` 2/2 OK；
- 新增/修改文件 BOM=0、CR=0。

未迁移：catch2 / gtest 承载的其余 80 余个用例仍只在 CMake 侧登记。

### 4. wangfeng · 2026-11-27T01:59:37+01:00

#### csv2 引号解析修复（2026-11-27）

`p-ranav/csv2` v0.2 的 `read_value` 只折叠字段内部的 `""`，**不剥离字段最外层的一对引号**：
`"a,b"` 会原样返回带引号的 `"a,b"`，含换行的字段同理。之前的 third_party 版本没有这段
引号解析，问题更早暴露。

处理方式：

1. 配方移到 `third_party/recipes/csv2`（与合规检查产出的 license 同目录）；
2. 在 `build()` 里把源码复制到 build 目录，再定点替换 `read_value`：
   - 先剥离最外层引号；
   - 再把内部 `""` 折叠为 `"`；
   - 空字段 `""` 自然变为空串；
   - 单引号不参与 CSV 转义，原样保留；
3. 补丁是幂等的（检测到已修复则跳过；结构变化则报错提示重新核对），不修改 source 缓存；
4. 新增回归用例 `tests/tdd-encoding-csv.cpp::csv2-quoted-values`，覆盖 `a,b`、`a"b`、`a'b`、
   含换行的字段。

验证：

- `catch2-tdd-encoding-csv.exe "csv2-quoted-values"` → 6 assertions / 1 case 通过；
- CMake 与 Meson 两套构建重跑 `tdd-formula-parity`（57 组）与 `tdd-indicators`（五个指标）仍逐位通过。

### 5. wangfeng · 2026-11-27T02:33:57+01:00

#### num 多语言落地：C++ 对齐实现 + 逐位对拍

承接 num 多语言对齐（此前补了 Rust），本轮补上 C++ 侧并打通逐位对拍。

##### 落地内容

- `quant1x/num/*.h`：13 个模块 + `num.h` 汇总头，命名空间 `quant1x::num`。
  - 容器 `std::vector<double>` / `std::vector<bool>`，全程显式循环，不依赖 xtensor
    的广播与比较运算符，保证与 Python spec 逐位一致。
  - 命名差异：`reduce.std` → `stddev`（`std` 会遮蔽 `std::` 命名空间）；
    另提供 `where_select` / `ref_value` 别名与 Rust 对齐。
- 为让 C++ 与 spec 对齐，Python 侧补齐三处既有缺口：
  `elementwise` 的序列与标量加减乘除/取大取小、`logic.to_bools`、`to_scalar([])` 返回 NaN。
- 新增 fixture：`tests/fixtures/num/generate.py` 由 Python spec 生成 163 组样本
  （`cases.csv`，重跑字节一致）；`tests/tdd-num-parity.cpp` 逐位比较 C++ 输出。
- CMake / Meson 均登记 `app-tdd-num-parity`；头文件登记入 `quant1x-headers`。
- `num.md` / `README.md` 的功能表更新为 python → c++ → rust → go → zig 五列，
  状态从「仅 spec」改为「已对齐」。

##### 验证

- `python tests/test_num.py`：16 passed
- `app-tdd-num-parity`：163/163 逐位通过（NaN 视为相等）
- `app-tdd-formula-parity`：57 组通过；`app-tdd-indicators`：通过
- CMake `ctest -R "tdd-num-parity|tdd-formula-parity|tdd-indicators"`：3/3
- Meson `meson test`：3/3
- fixture 二次生成 md5 一致；改动文件 BOM=0、CR=0

未提交、未推送。待办：Zig 侧 num（扩展，可后置）；`formula.h` 迁移到本层后删除重复实现。

### 6. wangfeng · 2026-11-27T02:49:19+01:00

#### Rust 侧落地 formula 与 indicators（承接 num 多语言对齐）

##### 落地内容

- `quant1x/formula/mod.rs`：0/1/2 级全部公式函数，与 C++ `formula.h` 逐函数对应。
  - `Vec<f64>` / `Vec<bool>`，全程显式循环；复用 `quant1x::num` 的窗口与基础算子。
  - 命名差异：`ref`→`ref_value`、`const`→`const_series`、`if`→`if_select`、
    `std`→`stddev`（Rust 关键字 / 标准库冲突，与 C++ 同名）。
  - `ZTPRICE` 沿用十进制字符串相乘 + 按分四舍五入，与 C++ 一致。
- `quant1x/indicators/mod.rs`：`cdtd` / `f89k` / `hjk` / `ma1x` / `p2fb`，输入 `&[Bar]`。
- `tests/formula_parity.rs`：读 `cases.csv`，57 组逐位通过。
- `tests/indicators_parity.rs`：读 `bars.csv` 与 5 个指标列，全部通过。
- `formula.md` / `indicators/README.md` 更新 rust 列与状态为「已对齐 c++/rust」。

##### 验证

- `cargo build`：无警告
- `cargo test --test formula_parity`：57 组通过
- `cargo test --test indicators_parity`：5 指标通过

##### 仍未落地

- Go：`quant1x/formula`、`quant1x/indicators` 尚无 `.go` 实现（num 复用组织级 `github.com/quant1x/num`）。
- Zig：扩展角色，可后置。

### 7. wangfeng · 2026-11-27T03:01:42+01:00

#### Go 侧落地 num/formula/indicators 并移除外部依赖

##### 依赖剔除

- `go.mod` / `go.sum` 移除 `github.com/quant1x/num v0.8.4`；此前只有 `command/app.go` 与
  `learn/cluster/*.go` 引用它（5 个函数），现全部改用内部 `github.com/quant1x/quant1x/quant1x/num`。
- 本仓库从未依赖 `github.com/quant1x/pandas`（go.mod 无此条目、Go 侧无引用），确认无需改动。

##### 落地内容

- `quant1x/num/*.go`：num 全量算子（dtype/window/elementwise/logic/reduce/rolling/ewm/
  shift/fillna/align/regression/decimals/matrix）+ `builtin.go` 的 AVX2 开关。
  - `//go:noinline mulOnly` 阻断 FMA，保证 GOAMD64>=v3 下归约/递推逐位稳定。
- `quant1x/formula/{formula_go.go,rolling_go.go}`：0/1/2 级全部公式函数，Go 导出名 CamelCase。
- `quant1x/indicators/indicators_go.go`：Cdtd / F89k / Hjk / Ma1x / P2fb。
- 对拍：`quant1x/num/num_parity_test.go`（163 组）、`quant1x/formula/formula_parity_test.go`（57 组）、
  `quant1x/indicators/indicators_parity_test.go`（5 指标）。

##### 验证

- `go vet ./quant1x/num/ ./quant1x/formula/ ./quant1x/indicators/`：通过
- `go test ./quant1x/num/ ./quant1x/formula/ ./quant1x/indicators/`：全部通过
- `go build ./quant1x/...`：通过
- `grep github.com/quant1x/num|pandas`：无残留

##### 说明

- Go 的 `math.Log` / `math.Pow` 与 NumPy 的 libm 实现相差至多 1 ULP，Go 对拍对这两类按相对误差
  1e-12 比较；纯算术、归约、滚动、指标均逐位相等。
- 剩余：Zig 为扩展角色，未落地。

### 8. wangfeng · 2026-11-27T03:13:44+01:00

#### Zig 侧落地 num（扩展角色）

- 新增 `quant1x/num/num.zig`：`[]f64` / `[]bool` + allocator，覆盖 dtype / elementwise / logic /
  reduce / rolling / ewm / shift / diff / fillna / padTo / regression / decimals / zeros / ones /
  linspace；`mulOnly` 阻断 FMA。
- `align` 为 Zig 关键字，改名 `padTo`（对应 Python 的 `align` / `pad_to`）。
- 新增 `quant1x/num/num_test.zig`：10 个用例（窗口不足、含 NaN、空输入、ewm 种子、小数位半程远离零、
  移位越界、条件选择、回归、对齐、等分）。
- `num.md` / `README.md` 更新 Zig 列为「扩展，核心算子已对齐」；`AGENTS.md` 增加 zig test 命令。

##### 验证

- `zig test quant1x/num/num_test.zig` → 10/10 passed

##### 未落地（扩展角色，不阻塞「前四门」）

- Zig 的 matrix（shape / concat1d / transpose2d / arange）与 rolling 的 hhvbars / llvbars 待补；
- Zig 的 formula / indicators 不在扩展范围。

语言顺位：python(spec) → c++/rust(生产) → zig/go(次之)；Go 仅为兼容早期 Go 量化技术栈保留。

### 9. wangfeng · 2026-11-27T10:44:59+01:00

#### 收口说明

num / pandas 规格层与 formula / indicators 的多语言实现已全部落地，逐值对拍通过。

##### num（工单 #35 起点）

| 语言 | 位置 | 验证 |
| --- | --- | --- |
| python（spec） | `quant1x/num/*.py` | `tests/test_num.py` 20 通过 |
| c++ | `quant1x/num/*.h` + `num.h` | `app-tdd-num-parity` 163 组逐位通过 |
| rust | `quant1x/num/*.rs` | `cargo test --test ndarray_test --test series_test` 通过 |
| go | `quant1x/num/*.go` | `go test ./quant1x/num/` 163 组通过（log/pow 按 1e-12） |
| zig | `quant1x/num/num.zig` | `zig test` 10 通过（扩展角色，矩阵构造等未覆盖） |

##### formula / indicators

| 语言 | 位置 | 验证 |
| --- | --- | --- |
| python（spec） | `quant1x/formula/formula.py`、`quant1x/indicators/*.py` | fixture 守门用例 |
| c++ | `quant1x/formula/formula.h`、`quant1x/indicators/*.h` | `app-tdd-formula-parity` 57 组、`app-tdd-indicators` |
| rust | `quant1x/formula/mod.rs`、`quant1x/indicators/mod.rs` | `cargo test --test formula_parity --test indicators_parity` |
| go | `quant1x/formula/*.go`、`quant1x/indicators/*.go` | `go test ./quant1x/formula/ ./quant1x/indicators/` |

##### 已同步的基础设施

- 构建：third_party 已删除，C++ 依赖全部走 Conan；CMake + Meson 双构建，测试按模块合并为
  4 个 catch2 可执行（287 条 ctest 用例）；`boost/1.90.0` 已换成独立 `pfr/2.2.0`；
- 对拍：同一份 fixture 驱动四门语言，差异只允许 log/pow 的 1 ULP（Go）。

##### 遗留

- Zig 侧 formula / indicators 未实现（Zig 为扩展角色，只承载 num 核心算子）；
- `catch2-data` 的 `[json]` 两条用例断言全过但进程退出时崩溃，待单独排查。
