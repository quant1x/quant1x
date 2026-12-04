# 33. fix[python]：对齐 scikit-learn 与 mlxtend 的版本约束

| 项 | 值 |
| --- | --- |
| 工单 | #33 |
| 状态 | closed |
| 标签 | kind/任务, status/已完成 |
| 里程碑 | - |
| 指派 | - |
| 创建 | 2026-11-19T03:27:28+01:00 |
| 关闭 | 2026-11-19T03:28:01+01:00 |
| 链接 | <https://codeberg.org/quant1x/quant1x/issues/33> |

## 正文

### 背景

安装 `quant1x==0.8.16` 时 pip 报依赖冲突：

- `quant1x` 声明 `scikit-learn~=1.7.1`（>=1.7.1,<1.8）
- `mlxtend~=0.25` 解析到 0.25.0，要求 `scikit-learn>=1.8.0`

两者无法同时满足，安装失败。

### 目标与范围

- 将 `pyproject.toml` 的 `scikit-learn` 约束提升到 `~=1.8.0`，与 `mlxtend 0.25.0` 对齐。
- 不调整其它依赖的语义，不改代码逻辑与版本号。

### 验收

- 在 Python 3.13 下，`scikit-learn~=1.8.0` 与 `mlxtend~=0.25` 及现有 numpy / pandas / scipy / matplotlib / joblib 约束可同时解析。
- `quant1x/learn` 中现有的 sklearn 调用（SGDRegressor、StandardScaler、KMeans）不受影响。

### 涉及语言

python

### 风险

scikit-learn 1.8 要求 Python >=3.11，与 `numpy~=2.3.0` 的既有要求一致；仅影响 Python 安装依赖。

## 评论

### 1. wangfeng · 2026-11-19T03:27:58+01:00

已把 pyproject.toml 的 scikit-learn 约束从 ~=1.7.1 提升到 ~=1.8.0，与 mlxtend 0.25.0 的 >=1.8.0 对齐。pip 试算（Python 3.13）可同时解析：scikit-learn 1.8.0、mlxtend 0.25.0、numpy 2.3.5、pandas 2.3.3、scipy 1.16.3、matplotlib 3.10.9、joblib 1.5.3。
