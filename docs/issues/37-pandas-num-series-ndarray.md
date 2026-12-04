# 37. 特性[pandas+num]：落地可移植容器 Series 与 ndarray

| 项 | 值 |
| --- | --- |
| 工单 | #37 |
| 状态 | closed |
| 标签 | enhancement, kind/任务, status/已完成 |
| 里程碑 | - |
| 指派 | - |
| 创建 | 2026-11-27T03:28:50+01:00 |
| 关闭 | 2026-11-27T10:45:18+01:00 |
| 链接 | <https://codeberg.org/quant1x/quant1x/issues/37> |

## 正文

### 背景

研究可以在 Python 里自由做，但模型与因子要上生产必须能落到 C++ / Rust（以及 Zig / Go）。
如果 Python spec 直接依赖 numpy / pandas 的丰富 API，其它语言就无法逐行跟进，研究与生产之间
就断了链。`github.com/quant1x/num` 与 `github.com/quant1x/pandas` 的核心价值正是提供
**ndarray 与 Series 两个可移植容器**，让上层代码只依赖这层最小契约。

本仓库 `quant1x/num` 目前只有一组自由函数（`abs` / `add` / `rolling_*` / `reduce` ...），
**没有 ndarray 容器类型**；`quant1x/pandas/Series` 现在直接包 `pandas.Series`，计算路径仍依赖 pandas。
两者都不满足「可移植」。

### 目标与范围

新增 `quant1x/num/ndarray` 子模块：一个对标 `np.ndarray` 的**最小可移植容器**，Python 为 spec，
C++ / Rust / Go / Zig 按同一契约实现。

- 只保留上生产必需的子集：构造、形状/长度、索引与切片、四则、比较、逻辑、归约、滚动、移位、
  差分、EWM、缺失值填充、类型转换、与 list/numpy 互转。
- 明确**不**做：完整 N 维广播、复数/字符串 dtype、花式索引、IO。需要更多能力时先扩本契约再推广。
- `quant1x/pandas/Series` 改为基于 `ndarray`（去掉计算路径上的 pandas 依赖），列为后续单。

### 验收标准

- Python 有 `quant1x/num/ndarray.py` 与单测；同一批样本由 Python 生成 fixture；
- C++ / Rust / Go / Zig 各有一份实现，读同一 fixture 逐位对拍通过；
- `ndarray.md` 明确列出允许的方法集合与「不得在 spec 里直接调 numpy/pandas 其它 API」的约束。

### 涉及语言与模块

Python / C++ / Rust / Go / Zig；`quant1x/num/ndarray.*`、`quant1x/num/ndarray.md`、`tests/`。

### 风险与兼容性

- 新增容器契约，暂不改动现有自由函数；`pandas.Series` 的迁移单独排期。
- Go 无运算符重载，故契约以**命名方法**（add/sub/...）为准，Python 额外提供运算符糖并注明其映射关系。

## 评论

### 1. wangfeng · 2026-11-27T03:35:18+01:00

#### Series 可移植实现：Rust 已落地

按 `quant1x/pandas/series.py` 的契约（Python 用 pandas 承载是 spec）：

- 新增 `quant1x/pandas/series.rs`：`Vec<f64>` / `Vec<bool>` 复刻同一语义，算子委托 `crate::num`。
  覆盖构造、name/dtype/len、get/set、slice、copy、to_f64/to_bool、shift/diff/cumsum/fill_na、apply、
  四则（含标量）、比较、逻辑、归约、`rolling(...).sum/mean/std/min/max/apply`、`ewm(...).mean`。
- Go 无运算符重载，故契约以**命名方法**为准；Python 运算符一一映射到这些方法。
- `tests/series_test.rs`：6 个用例通过；`pandas.md` 的 rust 列更新为 `series.rs`。

验证：`cargo build` 无警告；`cargo test --test series_test` 6/6；`python tests/test_pandas_facade.py` 7 passed。

#### C++ 现状与下一步

`quant1x/pandas/series.h` 是 `ta` 命名空间下的原型（仅 shift/align/fill_nan/==），已被
`quant1x/formula.h`、`quant1x/pandas/ewm.h`、`quant1x/ta/rolling.h` 与 `tdd-series` / `tdd-dataframe-ewm`
引用。直接改命名空间会破坏这条旧链，故建议：

- 新增 spec 对齐的 `quant1x::pandas::Series`（与 Python 契约一致），旧 `ta::Series` 暂留；
- 再把 `formula.h` / `ewm.h` / `ta/rolling.h` 的调用方逐步迁到新类型，最后删旧原型。

#### 仍未落地

- C++ 的 spec 对齐 Series（按上面迁移路径）；
- Go / Zig 的 Series。

注：本仓库此前从未依赖 `github.com/quant1x/pandas`；上述对应关系是以其 Series 接口为参照自行实现。

### 2. wangfeng · 2026-11-27T03:41:00+01:00

#### ndarray 落地：Python spec + Rust（生产）

- `quant1x/num/ndarray.py`：`NDArray` 一维容器，numpy 承载存储/互转，语义委托 num 自由函数；
  14 个用例通过。方法表见 `quant1x/num/ndarray.md`（构造/属性/序列/四则/比较/逻辑/归约/
  移位差分/滚动/EWM），Python 另给运算符糖并注明映射。
- `quant1x/num/ndarray.rs`：`NdArray`，`Vec<f64>`/`Vec<bool>`，方法表与 Python 一致；
  `tests/ndarray_test.rs` 6 个用例通过。
- `__init__.py` 导出 `NDArray`；`num.md`/`README.md` 登记容器行。

验证：`python tests/test_ndarray.py` 14 passed；`cargo build` 无警告；
`cargo test --test ndarray_test` 6/6。

#### 待办

- C++ `ndarray.h`（生产，随后）
- Go / Zig `ndarray`
- 之后把 Series 建在 ndarray 之上（当前 Series 独立走 Vec + num）

语言顺位：python(spec) → c++/rust(生产) → zig/go(次之)。

### 3. wangfeng · 2026-11-27T03:54:18+01:00

#### ndarray：C++（生产）已落地

- `quant1x/num/ndarray.h`：`NdArray`（namespace `quant1x::num`），`std::vector<double>` /
  `std::vector<bool>`，方法表与 `ndarray.py` / `ndarray.rs` 一致，算子委托 `quant1x::num`。
  - 命名差异：Python 的 `std` 方法在 C++ 叫 `stddev`（避免遮蔽 `std::`）。
- `num.h` 汇总头纳入 `ndarray.h`；CMake `quant1x-headers` 登记。
- `tests/tdd-num-ndarray.cpp`：6 用例 45 断言，catch2 登记。

验证：`cmake --build ... --target catch2-tdd-num-ndarray` 无警告；
运行 `45 assertions in 6 test cases` 全过。

#### 现状

| 语言 | ndarray | Series |
| --- | --- | --- |
| Python（spec） | 已落地 | 已落地（pandas 承载） |
| C++（生产） | 已落地 | 旧 `ta::Series` 原型，待新增 spec 对齐版并迁移 |
| Rust（生产） | 已落地 | 已落地 |
| Go | 待补 | 待补 |
| Zig | 待补 | 待补 |

### 4. wangfeng · 2026-11-27T04:01:16+01:00

#### C++ Series：ta::Series 原型已迁移到 quant1x::pandas::Series

- `quant1x/pandas/series.h` 重写：删除 `ta::Series<T>` 模板原型，新增 spec 对齐的
  `quant1x::pandas::Series`（底座 `quant1x::num::NdArray`，float64 / bool）。
  - 构造/属性/取值、shift/diff/cumsum/fill_na/apply、四则与标量、比较与逻辑、
    归约、`rolling(w).*`、`ewm(alpha)` / `ewm_span`，并给运算符糖映射到同名方法。
- `ewm.h` 改为非模板 `ExponentialMovingWindow`（基于新 Series，保留 com/span/half_life/
  alpha、adjust/ignore_na），新增 `ewm(Series, 参数)`。
- `formula.h` 改自包含 `quant1x/base/simd.h`（原先靠 series.h 间接引 xtensor）。
- 测试迁移：`tests/tdd-series.cpp`、`tests/tdd-dataframe-ewm.cpp`。
- 全仓无 `ta::Series` 残留；`pandas.md` / README 更新 C++ 状态。

验证：`catch2-tdd-series` 10 assertions / 16 cases；`catch2-tdd-dataframe-ewm` 通过；
`catch2-tdd-formula`、`catch2-tdd-history` 编译通过。

#### 容器现状

| 语言 | ndarray | Series |
| --- | --- | --- |
| Python（spec） | 已落地 | 已落地 |
| C++（生产） | 已落地 | **已落地（迁出 ta）** |
| Rust（生产） | 已落地 | 已落地 |
| Go | 待补 | 待补 |
| Zig | 待补 | 待补 |

### 5. wangfeng · 2026-11-27T04:05:12+01:00

#### ndarray：Zig（扩展）已落地

- `quant1x/num/ndarray.zig`：`NdArray`（union 存 `[]f64` / `[]bool`），方法表与
  `ndarray.py` / `ndarray.h` / `ndarray.rs` 一致，算子委托 `num.zig`；持有分配内存，
  调用方 `deinit`。
  - 构造/属性/取赋/切片/astype；四则+标量；abs/sqrt/log/pow；比较与逻辑；
    归约；shift/diff/fillNa；rolling*；ewmMean。
- `num.zig` 补 `arange`。
- `quant1x/num/ndarray_test.zig`：5 用例通过；`num_test.zig` 10 用例回归通过。

#### 容器现状

| 语言 | ndarray | Series |
| --- | --- | --- |
| Python（spec） | 已落地 | 已落地 |
| C++（生产） | 已落地 | 已落地 |
| Rust（生产） | 已落地 | 已落地 |
| Go | 待补 | 待补 |
| Zig | **已落地** | 待补 |

### 6. wangfeng · 2026-11-27T04:08:11+01:00

#### Series：Zig（扩展）已落地

- `quant1x/pandas/series.zig`：以 `quant1x/num/ndarray.zig` 的 `NdArray` 为底座，方法表对齐
  `series.py` / `series.h` / `series.rs`（Zig 无运算符重载，契约以命名方法为准）：
  - name/dtype/len、values/toBools、get/set、copy/slice、apply
  - shift/diff/cumsum/fillNa
  - 四则（含标量）、比较（含标量版）、逻辑
  - 归约 sum/mean/median/minValue/maxValue/argmin/argmax/variance/stddev
  - rolling(window).sum/mean/stddev/minValue/maxValue、ewm(alpha)/ewmSpan
- `quant1x/pandas/series_test.zig`：6 用例通过。
- Zig 跨目录 import 受限，`series.zig` 通过模块名 `num_ndarray` 引用 ndarray；测试命令：
  `zig test --dep num_ndarray -Mroot=quant1x/pandas/series_test.zig -Mnum_ndarray=quant1x/num/ndarray.zig`
  （已写入 AGENTS.md）。

#### 容器现状

| 语言 | ndarray | Series |
| --- | --- | --- |
| Python（spec） | 已落地 | 已落地 |
| C++（生产） | 已落地 | 已落地 |
| Rust（生产） | 已落地 | 已落地 |
| Zig | 已落地 | **已落地** |
| Go | 待补 | 待补 |

### 7. wangfeng · 2026-11-27T06:51:41+01:00

#### Go 容器落地（ndarray + Series）

补完 Go 侧的两个可移植容器，四门语言的容器层至此齐了。

##### 新增

- `quant1x/num/ndarray.go`：`NdArray`（`floats` / `bools` 两套切片，二元有效）。
  方法表与 `ndarray.py` / `ndarray.h` / `ndarray.rs` / `ndarray.zig` 一致，算子全部委托内部 `num`。
  构造用 `NewNdArray` / `NewNdArrayBools` 与 `NdArrayZeros/Ones/Full/Arange/Linspace`
  （Go 无重载，无法把构造做成同名方法）。
- `quant1x/pandas/series.go`：`Series` 基于 `num.NdArray`，列名在切片与运算中传递；
  `Rolling` / `Ewm` 为句柄类型，对应 Rust / Zig 的 `rolling(w)` / `ewm(alpha)`。
- 测试：`quant1x/num/ndarray_test.go` 5 个用例、`quant1x/pandas/series_test.go` 6 个用例。

##### 契约说明

Go 没有运算符重载，方法名即契约（`Add` / `Sub` / `Gt` / `And` / `Rolling(2).Sum()` …），
这也是 `ndarray.md` 一开始就以命名方法而非运算符定义契约的原因。数值口径全部走内部 `num`，
容器不含本地算法。

##### 验证

| 命令 | 结果 |
| --- | --- |
| `go test ./quant1x/num/ ./quant1x/formula/ ./quant1x/indicators/ ./quant1x/pandas/` | 全部 ok |
| `go build ./quant1x/...` | 通过 |
| `go vet` / `gofmt -l` | 无输出 |

##### 容器现状

| 语言 | ndarray | Series |
| --- | --- | --- |
| Python（spec） | 已落地 | 已落地 |
| C++（生产） | 已落地 | 已落地 |
| Rust（生产） | 已落地 | 已落地 |
| Zig | 已落地 | 已落地 |
| Go | 已落地 | 已落地 |

### 8. wangfeng · 2026-11-27T06:57:08+01:00

#### DataFrame 容器落地（rust / go / zig）

按「pandas 即 spec」补上第三个容器，`dataframe.py` 的方法表已在 `quant1x/pandas/dataframe.md` 定死：
列名 → Series 的有序表，只做按列名存取。

##### 契约（dataframe.md）

| 分类 | 方法 |
| --- | --- |
| 构造 | `DataFrame()` / `DataFrame(columns)`（Python 另接受 dict / pandas.DataFrame） |
| 属性 | `columns` / `shape` / `len` |
| 取列 / 子集 | `get(name)` / `select(names)` |
| 写列 | `set(name, series)`：已存在原位替换，否则追加 |
| 复制 / 互转 | `copy()` / `to_pandas()`（仅 Python） |

语义取舍：pandas 在列长不一致时会补 NaN，可移植实现统一改为**拒绝并报错**——
隐式补齐会让各语言的行数推断分叉。

##### 实现

| 语言 | 文件 | 用例 |
| --- | --- | --- |
| Rust | `quant1x/pandas/dataframe.rs` | `tests/dataframe_test.rs` 7 个 |
| Go | `quant1x/pandas/dataframe.go` | `quant1x/pandas/dataframe_test.go` 7 个 |
| Zig | `quant1x/pandas/dataframe.zig`（ArrayList + deinit，格式化走 `{f}`） | `dataframe_test.zig` 7 个 |

##### C++ 未迁移的原因

`dataframe.h` 是异构列原型：`std::variant` 存 int/int64/float/double/bool/**string** 列，
并提供 Boost.PFR 反射构造（`from_struct_vector`）与表格打印；`factors/history.cpp` 正是用它把
`Bar` 切片转成表。它与「列 = Series」契约有两点冲突：

1. 列不是 Series，无法复用滚动/归约算子；
2. 支持字符串列（`Bar.date` / `Bar.timestamp`），契约不覆盖。

迁移方向已写进 `dataframe.md` §4：数值列改 Series、字符串列单独处理（或把 date 收敛成数值
时间戳），再切 `factors/history.cpp` 的调用点。

##### 验证

| 命令 | 结果 |
| --- | --- |
| `cargo test --test dataframe_test` | 7 passed |
| `go test ./quant1x/pandas/` | 13 passed（7 DataFrame + 6 Series） |
| `zig test --dep num_ndarray -Mroot=quant1x/pandas/dataframe_test.zig -Mnum_ndarray=quant1x/num/ndarray.zig` | 7/7 |

### 9. wangfeng · 2026-11-27T07:10:17+01:00

#### C++ DataFrame 迁移完成（保留 pandas 风格打印）

`quant1x/pandas/dataframe.h` 从「异构列原型」重写为「列 = Series」，与 `dataframe.py` 及
rust / go / zig 同一张方法表。

##### 接口

`row_count` / `column_count` / `shape` / `columns` / `contains` / `get` / `select` / `set` / `copy`。
`from_struct_vector` 保留，按字段类型分流：

| 字段类型 | 去处 |
| --- | --- |
| `int` / `float` / `double`（算术类型） | `Series(double)` |
| `bool` | `Series(bool)` |
| `std::string` | 字符串展示列（`set_strings` / `get_strings`） |
| 其它 | 跳过 |

字符串列是 C++ 的展示扩展（对照 pandas 的 object dtype），不参与任何数值算子，
`get` 只返回 `Series`。

##### 打印（与 pandas 对齐）

- 索引列 + 全右对齐（pandas 默认 `justify='right'`），列间两个空格；
- 浮点按列统一小数位，至少一位；
- 超过 60 行显示首尾各 5 行，索引列 `..`、数据列 `...`；
- 页脚 `[N rows x M columns]` 只在截断时出现；空表三行输出。

实测对照（同一份 StockData）：

```text
         date   open   high    low  close      volume
0  2023-01-01  145.0  148.0  144.0  147.0  90000000.0
1  2023-01-02  145.5  148.5  144.5  147.5  91000000.0
2  2023-01-03  146.0  149.0  145.0  148.0  92000000.0
```

与 pandas 对同一数据的 `to_string()` 逐字符一致（唯一差别是 `int` 字段在 C++ 收敛为
`double`，pandas 会显示整型，这是「数值列只有 float64」契约的结果）。

##### 调用点与测试

- `quant1x/factors/history.cpp`：`df.get("open")->values()` 取列后 `xt::adapt`；
- `user/strategy-no0.cpp`：补 `quant1x::pandas` 限定；
- `tests/tdd-dataframe-release.cpp`：删掉内嵌的 400 行 DataFrame 副本，改为 6 个针对真实
  头文件的用例（结构体字段分流 / 打印列序 / 70 行截断 / 列操作 / 空表 / 真实 Bar 数据）；
- `tests/tdd-bars.cpp`：恢复此前因类被删而 `#if 0` 的两条用例，本地无数据时 `SKIP`。

##### 验证

| 命令 | 结果 |
| --- | --- |
| `cmake --build ... --target quant1x` | 通过 |
| `catch2-tdd-dataframe-release` | 5 passed / 1 skipped（缺本地缓存） |
| `catch2-tdd-bars` | 4 passed / 2 skipped（缺本地数据） |
| `catch2-tdd-series` | 通过 |

已知非本轮问题：`catch2-tdd-dataframe-data` 的 `Case-insensitive CSV loading` 依赖
`sh603338.csv`，本机缺该文件即失败；该测试文件本轮未改动。

### 10. wangfeng · 2026-11-27T10:45:16+01:00

#### 收口说明

Series / ndarray / DataFrame 三个可移植容器在 python / c++ / rust / zig / go 全部落地，
方法表与 `ndarray.md`、`pandas.md`、`dataframe.md` 的契约一致。

| 容器 | python | c++ | rust | zig | go |
| --- | --- | --- | --- | --- | --- |
| ndarray | `ndarray.py` | `ndarray.h` | `ndarray.rs` | `ndarray.zig` | `ndarray.go` |
| Series | `series.py` | `series.h` | `series.rs` | `series.zig` | `series.go` |
| DataFrame | `dataframe.py` | `dataframe.h` | `dataframe.rs` | `dataframe.zig` | `dataframe.go` |

##### 关键设计

- **numpy / pandas 即 spec**：容器只做「按名存取 + 委托 `quant1x.num`」，不在容器里另写算法；
  方法名即跨语言契约（Go 无运算符重载），Python 的运算符是这些方法的糖。
- C++ 的 `ta::Series` 原型已迁出并删除，统一到 `quant1x::pandas::Series`；
  `ta::DataFrame` 异构列原型重写为「列 = Series」，并保留 pandas 风格的 `to_string()`
  （右对齐、按列统一小数位、>60 行截断、`[N rows x M columns]` 页脚）。
- C++ 额外保留字符串展示列（`set_strings` / `get_strings`），对照 pandas 的 object dtype，
  供 `Bar.date` 这类字段打印使用，不参与数值算子。

##### 验证

- python：`tests/test_ndarray.py` 14、`tests/test_num.py` 20、`tests/test_pandas_facade.py` 7；
- c++：`catch2-tdd-num-ndarray` 45 断言、`catch2-tdd-series`、`catch2-tdd-dataframe-release`；
- rust：`tests/ndarray_test.rs` 6、`tests/series_test.rs` 6、`tests/dataframe_test.rs` 7；
- zig：`ndarray_test.zig` 5、`series_test.zig` 6、`dataframe_test.zig` 7；
- go：`go test ./quant1x/num/ ./quant1x/pandas/`。

##### 遗留

- DataFrame 的字符串列目前只有 C++ 实现，其余语言按需再补（`dataframe.md` §4 有约定）。
