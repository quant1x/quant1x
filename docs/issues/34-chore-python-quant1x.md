# 34. chore[python]：将 quant1x 的最低 Python 版本提升到 3.12

| 项 | 值 |
| --- | --- |
| 工单 | #34 |
| 状态 | closed |
| 标签 | kind/任务, status/已完成 |
| 里程碑 | - |
| 指派 | - |
| 创建 | 2026-11-19T03:29:44+01:00 |
| 关闭 | 2026-11-19T03:30:06+01:00 |
| 链接 | <https://codeberg.org/quant1x/quant1x/issues/34> |

## 正文

### 背景

`quant1x` 当前声明 `requires-python = ">=3.8"`，但依赖中的 `numpy~=2.3.0`、`scikit-learn~=1.8.0`、`mlxtend~=0.25` 实际都要求 Python >=3.11，3.8 基线已不可安装。README 的版本徽章与运行环境表已是 3.12+，清单与文档需要对齐。

### 目标与范围

- `pyproject.toml`：`requires-python` 提升到 `>=3.12`，classifiers 删除 3.8 / 3.9 / 3.10 / 3.11。
- `CONTRIBUTING.md` §2.1 与 `BUILDING.md` §1 的 Python 版本基线同步为 3.12+。
- 不改代码逻辑、依赖版本与发布版本号。

### 验收

- `pyproject.toml` 可被 TOML 解析，`requires-python` 与 classifiers 一致。
- 三处文档（README / CONTRIBUTING / BUILDING）对 Python 下限的表述一致，均为 3.12+。

### 涉及语言

python

### 风险

仅版本元数据与文档；现有代码在 3.12 下运行，无需语法迁移。

## 评论

### 1. wangfeng · 2026-11-19T03:30:02+01:00

已完成：pyproject.toml 的 requires-python 改为 >=3.12，classifiers 删除 3.8 / 3.9 / 3.10 / 3.11；CONTRIBUTING.md §2.1 与 BUILDING.md §1 同步为 3.12+。README 原已是 Python 3.12+，无需改动。TOML 解析通过，三处表述一致。
