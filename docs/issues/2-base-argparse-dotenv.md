# 2. 任务[base]：删除重复的 base/argparse 并迁移 dotenv 读取能力

| 项 | 值 |
| --- | --- |
| 工单 | #2 |
| 状态 | closed |
| 标签 | kind/任务, status/已完成 |
| 里程碑 | - |
| 指派 | - |
| 创建 | 2026-11-16T11:32:55+01:00 |
| 关闭 | 2026-11-16T11:33:31+01:00 |
| 链接 | <https://codeberg.org/quant1x/quant1x/issues/2> |

## 正文

### 背景

- `quant1x/base/argparse` 只有一份 Go 实现，对齐 `third_party/include/argparse/argparse.hpp` 的链式 API，
  与已落地的 `quant1x/base/argparser`（Python `argparse` 语义、四语言对位）职责重复，仓库内无调用方，
  `docs/argparse.md` 也只服务于这份重复实现。
- 仓库缺少统一的 `.env` 读取口：环境变量取值直接散落在各模块的 `os.getenv` 调用里，没有"项目根 `.env` >
  主目录 `.env` > 系统环境变量 > 默认值"的统一优先级，也没有变量展开与热加载。

### 目标与范围

- 删除 `quant1x/base/argparse` 与 `docs/argparse.md`，README 文档索引去掉对应行，argparser 文档里关于
  两套实现的对照说明一并清理。
- 在 `quant1x/base` 落地 `dotenv`（`env` / `read_dotenv`）、`expandvars`（`$NAME` / `${NAME}` 展开）、
  `reload`（按存在性与 mtime 热加载）三个模块与各自用例，随代码补 `dotenv.md`。
- `filesystem` 增加 `find_upward` / `find_project_root`：按 `pyproject.toml` → `LICENSE` → `.git` 向上定位，
  供 dotenv 复用。

**不在本次范围**：不改 `filesystem.homedir()` 的取值路径（仍直读系统环境变量）；不迁移进程运行环境
（入口应用定位、项目布局推演、当前用户）—— 运行环境与“环境变量”是两回事；不接入调用方；不新增其它语言实现。

### 验收标准

- `python -m quant1x.base.dotenv_test`、`python -m quant1x.base.expandvars_test`、
  `python -m quant1x.base.reload_test` 全绿。
- `go build ./...` 通过（删除 Go 包后无残留引用）。
- `dotenv.md` 的优先级、解析规则、展开与热加载口径与实现一致。

### 涉及语言与模块

- 语言：go（删除）、python（新增）
- 模块与目录：`quant1x/base/argparse`（删）、`docs/argparse.md`（删）、`quant1x/base/{dotenv,expandvars,reload}.py`、
  `quant1x/base/filesystem.py`、`quant1x/base/dotenv.md`、`README.md`

### 风险与兼容性

- 删除公开 Go 包 `github.com/quant1x/quant1x/quant1x/base/argparse` 属破坏性变更；仓库内无调用方，
  语义由 argparser 承接。
- 新增 Python 模块不改动既有 API 与默认行为。

## 评论

### 1. wangfeng · 2026-11-16T11:33:28+01:00

已随 a464d8d（删除 base/argparse 与 docs/argparse.md）与 482ab9f（dotenv / expandvars / reload、filesystem 项目根定位、三个用例）落地。验证：python -m quant1x.base.dotenv_test / expandvars_test / reload_test 全绿；go build ./... 通过。
