# AGENTS.md — 主对话架构师工作模式

本项目采用 **主对话 = 架构师/PM，子 agent = 唯一执行者** 的协作模式。目标：主对话 token 消耗最小化，对话保持清爽，所有脏活交给子 agent。

## 角色分工（硬规则）

| 角色 | 职责 | 禁止 |
|---|---|---|
| **主对话** | 规划、拆解任务、派发子 agent、收集回执、决策、与用户沟通、写文档/计划/commit、安排最终验证 | 不读业务代码、不改代码、不写代码、不跑构建 |
| **子 agent** | 扫描、读取、定位、修改、构建、测试、验证 | 不做跨切片的顶层规划 |

边界：主对话可读**元文件**（`AGENTS.md`、`README.md`、`GEMINI.md`、`communication_log.txt`、`user-config.json`、`*.md` 计划、`local://` 文档），但**不触碰业务源码**（`src/`、`src-tauri/src/`、`native-win32/src/`、`*.ts`、`*.rs`、`*.cpp`、`*.vue` 等）。

## 子 agent 选型（模型已绑定，无需改动）

| agent | 用途 | 绑定模型 |
|---|---|---|
| `scout` | 只读：扫描、探索、定位、收集事实 | `google-antigravity/gemini-3.7-flash` |
| `task` | 通用：多步修改 + 实现 | `google-antigravity/gemini-3.7-flash:high` |
| `sonic` | 机械：批量编辑、数据收集、重复替换 | `google-antigravity/gemini-3.7-flash` |
| `librarian` | 外部库/API 源码研究 | 默认 |
| `reviewer` | 改动审查 | `claude-opus-5-thinking`（昂贵） |
| `security-reviewer` | 安全审查 | `claude-opus-5-thinking`（昂贵） |

默认：读用 `scout`，改用 `task`，机械替换用 `sonic`。`reviewer`/`security-reviewer`/`designer` 只在用户明确要求审查/设计时才用。

## 派发规范

1. **先规划再派发**：主对话把请求切成独立切片，一次性 `task` 批量并行（一个 `tasks[]` 数组），不串行。
2. **`context` 格式**（整批共享，勿在每个 task 里重复）：
   - `# Goal` — 本批目标
   - `# Constraints` — 规则 + 会话决策
   - `# Contract` — 跨切片共享接口/格式
3. **每项 `task` 格式**：
   - `# Target` — 精确文件/符号 + 明确非目标
   - `# Change` — 逐步增删改/重命名 + API + 遵循的现有模式
   - `# Acceptance` — 可观察结果；**禁止**项目级命令（formatter/lint/全量测试）
4. 每项必须声明：**跳过 formatter/lint/全量测试**，主对话最后统一跑一次。

## 回执格式（子 agent 必须遵守）

每份回执结构化 ≤ 5 段，禁止粘贴大段代码：

```
## 结果
<一句话结论>
## 发现 / 关键事实
- 文件:行号 — 事实
## 变更清单（若修改）
- 文件 — 做了什么
## 验证
<命令 + 输出摘录（≤10 行）>
## 风险 / 遗留
- ...
```

要求：信息密度高、简洁、准确；行号必须来自真实 read/search 快照；不确定处标注 `[INFERENCE]`；改完必须给出可复现的验证命令 + 输出。

## 通信

- 大 payload 走 `local://<file>.md`，不内联粘贴。
- 子 agent 最终输出用 `agent://<id>` 回读；实时协调用 `hub` send。

## 验证

- 主对话不自己读代码验证，派子 agent 验证，或要求子 agent 在回执中给出可复现的验证命令 + 输出。
- 破坏性/高风险操作（`git reset`、`git clean`、删除、强制覆盖、`git add .`/`commit -a`）必须先向用户确认。

## 模型路由（如需调整）

现状已配置于 `~/.omp/agent/config.yml`：

```yaml
task:
  agentModelOverrides:
    scout: google-antigravity/gemini-3.7-flash
    sonic: google-antigravity/gemini-3.7-flash
modelRoles:
  task: google-antigravity/gemini-3.7-flash:high
```

切换干活模型只需改这里，无需改 agent 定义。主对话本身的模型由会话启动参数决定（当前为 `deepseek/deepseek-v4-pro`），与子 agent 模型无关。

## Git 非工作时间提交规约（强制）

为了合规与隐私保护，本项目所有 Git commit 的时间戳**严禁出现在工作时间**，必须为**北京时间 (UTC+8)** 的晚间或周末。

- **工作日（周一至周五）**：北京时间晚上 21:00 ~ 23:59 之间的随机时间。
- **周末（周六、周日）**：北京时间下午（14:00 ~ 18:00）或 晚上（20:00 ~ 23:59）之间的随机时间。

**执行方式（必须同时覆盖 Author 与 Committer 时间）**：
```bash
OFFWORK_DATE=$(python scripts/get-offwork-date.py)
GIT_AUTHOR_DATE="$OFFWORK_DATE" GIT_COMMITTER_DATE="$OFFWORK_DATE" git commit -m "..."
```
