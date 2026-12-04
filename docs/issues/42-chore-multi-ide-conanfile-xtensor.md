# 42. chore[multi]：清理 IDE 静态检查告警（conanfile / xtensor 配方 / 第三方声明）

| 项 | 值 |
| --- | --- |
| 工单 | #42 |
| 状态 | closed |
| 标签 | status/已完成 |
| 里程碑 | - |
| 指派 | - |
| 创建 | 2026-11-27T23:22:30+01:00 |
| 关闭 | 2026-11-27T23:22:42+01:00 |
| 链接 | <https://codeberg.org/quant1x/quant1x/issues/42> |

## 正文

### 背景

编辑器的静态检查在三个文件上报错/告警，成因是 conan 基类的类型声明与生成文档的排版，属假阳性与格式问题，但留着会掩盖真实问题：

- 根 `conanfile.py`：Pylance 31 处 `reportOptionalCall` / `reportOptionalSubscript`
- `third_party/recipes/xtensor/conanfile.py`：Pylance 23 处（`reportOptionalCall` / `reportOptionalSubscript` / `reportAttributeAccessIssue` / `reportArgumentType` / `reportCallIssue`）+ Ruff `I001`、`RUF012` ×2
- `THIRD-PARTY-NOTICES.md`：markdownlint `MD036`（Rust 闭包 27 个许可证分组标题用整行加粗当标题）

### 目标与范围

- 三处告警清零，且不改变任何运行期行为
- `ConanFile` 把 `requires` / `tool_requires` / `info` / `conan_data` 声明为类属性 `None`、配方里的 `options` 是 dict 而运行期是 `Options` 对象，这些差异用类型声明收窄，不用 `# type: ignore` 硬压
- 第三方声明的分组标题改由生成器输出真标题（`###`），不在仓库里加 lint 抑制注释
- 不在本仓改动 `panshi` 生成器本身（已在上游 `foundations` 完成）

### 验收

- `pyright`：根 `conanfile.py`、`third_party/recipes/xtensor/conanfile.py` 均 0 error
- `ruff check`：两个 conanfile 均通过
- `python -m panshi.tool.license.audit rust` 重跑幂等（diff 不增长、退出码 0）；`THIRD-PARTY-NOTICES.md` 诊断只剩既有的 `MD034`
- 运行期：两个配方类均可正常加载，`name` / `version` / `options` / `default_options` 取值与改前一致

### 涉及语言

python（conan 配方）、multi（合规文档）

### 风险

低：仅类型注解、导入顺序与文档标题层级调整，`cast` / `ClassVar` / `if TYPE_CHECKING` 均不影响运行期。

## 评论

### 1. wangfeng · 2026-11-27T23:22:39+01:00

已落地并推送（`0.9.x`）：

- `5b3a3c9` chore[python]：conanfile.py 收窄 requires / options 的静态类型
- `1f533a2` chore[multi]：Rust 依赖闭包组标题改用三级标题
- `f5544fd` chore[cpp]：xtensor 本地配方消除 Pylance / Ruff 告警

验证：`pyright` 对两个 conanfile 均 0 error；`ruff check` 通过；`python -m panshi.tool.license.audit rust` 重跑幂等（diff 不增长、退出码 0）；两个配方类加载后 `name` / `version` / `options` / `default_options` 取值与改前一致。

### 2. wangfeng · 2026-11-28T05:07:16+01:00

续：全仓 error 级诊断清零，补两笔（`0.9.x`，已推送）：

- `63fe0ed` chore[cpp]：csv2 测试包配方收窄 requires / cpp 的静态类型
- `fd557c0` fix[java]：DistributedIdTest 改用 Java 8 可用的 orElseThrow 形态

说明：`third_party/recipes/csv2/test_package/conanfile.py` 与根配方同类，属 `ConanFile` 基类把
`requires` / `cpp` 声明为 `None` 的假阳性，用 `if TYPE_CHECKING` 收窄；`tests/distributed/id/DistributedIdTest.java`
则是真问题——`Optional.orElseThrow()` 无参版本自 Java 10 才有，本项目 `java.version=8`，原写法按 Java 8
合规性不成立，改为带 Supplier 的形态并给出失败信息。

验证：`pyright` 与 `ruff check` 对改动文件均通过；`mvnw -B test-compile` 通过；
`mvnw -B -Dtest=DistributedIdTest test` → Tests run: 5, Failures: 0, Errors: 0；工作区 `read_lints` error 级 0 条。
