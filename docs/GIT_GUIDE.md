# Git Guide - 开发和协作指南

> Git 作为唯一可信的开发记录和回溯机制

---

## 核心原则

1. **谁写代码，谁 commit** - 每个开发者对自己的代码负责
2. **Commit 即记录** - 每个 commit 都是一次可追溯的决策
3. **Tag 即里程碑** - 用 tag 标记重要节点
4. **频繁 Pull** - 最小化冲突
5. **Code Review 必须** - 所有 commit 需要 review

---

## 标准工作流

### 1. 完成任务

开发者完成代码。

### 2. 自检

```bash
/self-check          # 自动 lint + typecheck
/deslop             # 移除 AI slop（可选）
```

### 3. 自己 Commit

```bash
/dev commit
```

**强制要求**: 所有 commit 必须用 `/dev commit` 而不是 `git commit`。

**原因**:
- 自动推断 scope（通过 `dev_config`）
- 自动运行 pre-commit 检查（`dev_check`）
- 生成 reasoning 文档（`.git/claude/commits/<hash>/reasoning.md`）
- 符合 Conventional Commits 规范

### 4. Code Review

**提交后立即通知 code-reviewer**:

```
SendMessage({
  type: "message",
  recipient: "code-reviewer",
  content: "请 review 我的最新 commit: <hash>

Task: [任务描述]
变更: [主要变更]
",
  summary: "请求 code review"
})
```

### 5. Review 反馈

**如果通过**:
- code-reviewer 批准
- team-lead 标记 task completed

**如果有问题**:
- code-reviewer 列出问题
- 开发者**自己修复 + 新 commit**（不要 amend）
- 再次 review

### 6. 冲突解决

**如果遇到 git 冲突**:

```bash
# 拉取最新代码
git pull --rebase

# 解决冲突（编辑冲突文件）

# 继续 rebase
git add .
git rebase --continue

# 推送
git push
```

---

## Commit Message 规范

### 格式

```
<type>(<scope>): <subject>

<body>

<footer>
```

### Type 选择

| Type | 何时用 |
|------|--------|
| `feat` | 新功能 |
| `fix` | Bug 修复 |
| `refactor` | 重构（不改变功能） |
| `perf` | 性能优化 |
| `test` | 测试 |
| `docs` | 文档 |
| `style` | 格式化 |
| `chore` | 构建/工具 |

### Scope（自动推断）

- `backend`: Rust 后端代码
- `frontend`: Svelte 前端代码
- `api`: API 契约
- `docs`: 文档
- `infra`: 基础设施

### 好的 Commit 示例

```
feat(backend): add Tantivy full-text search indexer

Implements:
- Create Tantivy schema for session content
- Index JSONL files with BM25 scoring
- Provide search command with < 200ms response time

Performance:
- Index 234 sessions in 7.2s
- Search query: 180ms avg

Closes: #2
```

### 不好的 Commit（避免）

```
update

changed some files
```

---

## Branch 策略

### 主要分支: `main`

**原则**: 单主干开发（Trunk-based Development）

- ✅ 所有开发优先在 `main` 上进行
- ✅ 每个 commit 都应该是可构建的
- ✅ 用 feature flags 控制未完成功能

### Feature Branches（可选）

对于大型功能（> 3 天），可以短期分支：

```bash
# 创建 feature branch
git checkout -b feature/session-browser

# 开发...
/dev commit

# 完成后合并
git checkout main
git merge feature/session-browser --no-ff
git tag phase-4-complete
```

**规则**:
- Feature branch 生命周期 < 3 天
- 每天至少 rebase main 一次
- 合并前必须通过所有测试 + code review

---

## Tag 策略

### 里程碑 Tag

用 tag 标记重要节点：

```bash
# Phase 完成
git tag -a phase-1-complete -m "Phase 1: Project Scaffolding Complete"
git tag -a phase-2-complete -m "Phase 2: Rust Backend Complete"

# 版本发布
git tag -a v0.1.0 -m "Alpha Release: Core Features"
git tag -a v0.2.0 -m "Beta Release: UI Polish"
```

### Tag 命名规范

| 前缀 | 用途 | 示例 |
|------|------|------|
| `phase-N-*` | Phase 完成标记 | `phase-1-complete` |
| `v0.x.0-*` | 设计文档版本 | `v0.1.0-api` |
| `v0.x.0` | 软件版本 | `v0.1.0`, `v0.2.0` |
| `milestone-*` | 其他里程碑 | `milestone-api-stable` |

---

## 冲突处理

### 预防冲突

1. **频繁 pull**: 每开始新任务前 `git pull`
2. **小 commits**: 不要积累大量变更
3. **沟通**: 修改共享文件前告诉队友

### 共享文件协调

**高冲突文件**:
- `docs/API_CONTRACT.md`
- `docs/DESIGN_SYSTEM.md`
- `src/lib/types/backend.ts`

**修改前广播**:
```
SendMessage({
  type: "broadcast",
  content: "我要修改 API_CONTRACT.md，大家先 pull 避免冲突",
  summary: "即将修改共享文件"
})
```

### 冲突解决示例

**场景**: 两人同时修改 API Contract

**backend-dev** commit:
```bash
/dev commit
# feat(api): add match_positions to SearchResult
```

**frontend-dev** commit（冲突）:
```bash
/dev commit
# error: failed to push, updates were rejected
```

**frontend-dev 解决**:
```bash
# 拉取最新
git pull --rebase

# 冲突文件：docs/API_CONTRACT.md
# 手动合并：保留两个人的变更

# 继续
git add docs/API_CONTRACT.md
git rebase --continue

# 推送
git push
```

**通知**:
```
SendMessage({
  type: "message",
  recipient: "backend-dev",
  content: "解决了 API_CONTRACT.md 的冲突，保留了你的 match_positions 和我的 cursor 说明。",
  summary: "冲突已解决"
})
```

---

## Code Review 门禁

### 何时可以 Push

**必须满足**:
1. `/self-check` 通过
2. code-reviewer 批准（或 team-lead 批准）
3. 冲突已解决
4. 测试通过（如有）

### 如果 Review 未通过

**不要 force push 覆盖！**

正确做法：
```bash
# 修复问题

# 新的 commit（不是 amend）
/dev commit
# fix(backend): address code review issues

# 通知 reviewer
SendMessage({
  type: "message",
  recipient: "code-reviewer",
  content: "已修复 Issue #1, #3, #4，请再次 review",
  summary: "Review 问题已修复"
})
```

---

## 回溯机制

### 按时间回溯

```bash
# 查看某天的所有 commit
git log --since="2026-02-07" --until="2026-02-08" --oneline

# 查看某个时间段的设计变更
git log --since="2026-02-07" --grep="design\|docs" --oneline
```

### 按 Phase 回溯

```bash
# 查看 Phase 1 的所有 commit
git log phase-1-complete --oneline

# 查看 Phase 1 到 Phase 2 之间的变更
git log phase-1-complete..phase-2-complete --oneline
```

### 按文件回溯

```bash
# 查看某个文件的完整历史
git log -p docs/API_CONTRACT.md

# 查看某个文件在某个时间点的内容
git show phase-1-complete:docs/API_CONTRACT.md
```

### 按决策回溯

```bash
# 查找特定决策的 commit
git log --grep="ADR-002" --oneline
git log --grep="Tantivy" --oneline

# 查看决策时的完整上下文
git show <commit-hash>
```

### 查看 Reasoning 文档

每个 commit 的详细决策过程：

```bash
# 查看最近 commit 的 reasoning
ls -la .git/claude/commits/

# 读取特定 commit 的 reasoning
cat .git/claude/commits/<commit-hash>/reasoning.md
```

---

## 灾难恢复

### 恢复到某个 Phase

```bash
# 回到 Phase 1 完成时的状态
git checkout phase-1-complete

# 创建新分支从这里开始
git checkout -b recovery-branch

# 或者硬重置（危险！）
git reset --hard phase-1-complete
```

### 撤销错误的 commit

```bash
# 撤销最后一个 commit（保留代码变更）
git reset --soft HEAD~1

# 撤销最后一个 commit（丢弃代码变更）
git reset --hard HEAD~1

# 创建反向 commit（推荐）
git revert HEAD
```

### 恢复已删除的文件

```bash
# 查找删除的文件
git log --diff-filter=D --summary

# 恢复文件
git checkout <commit-hash>~1 -- <file-path>
```

---

## 权限和规则

### 所有成员可以

- ✅ Commit 到 main
- ✅ 创建 feature branch
- ✅ Merge feature branch（经 code review）
- ✅ 解决冲突

### 只有 team-lead 可以

- ✅ Force push（谨慎）
- ✅ 删除 branch（清理）
- ✅ 打 tag（里程碑）
- ✅ 修改 Git 历史（rebase, squash）

### 禁止所有人

- ❌ Force push 到 main
- ❌ 跳过 code review 直接 merge
- ❌ Commit 未通过 `/self-check` 的代码
- ❌ 删除他人的代码不沟通

---

## 最佳实践

### DO

- ✅ 每个功能完成后立即 commit
- ✅ Commit message 写清楚"为什么"
- ✅ 用 `/dev commit` 而不是 `git commit`
- ✅ 定期打 tag 标记里程碑
- ✅ 设计变更单独 commit
- ✅ Commit 前运行 `/self-check`
- ✅ 频繁 pull，最小化冲突

### DON'T

- ❌ 不要积累大量变更后一次 commit
- ❌ 不要用无意义的 commit message（如 "update"）
- ❌ 不要直接 `git commit`（会跳过检查）
- ❌ 不要 force push 到 main 分支
- ❌ 不要在 commit 中包含敏感信息
- ❌ 不要修改共享文件不沟通

---

## Quick Reference

```bash
# 标准流程
/self-check → /dev commit → SendMessage to code-reviewer

# 创建 PR
/dev pr

# 查看历史
git log --oneline --graph --all

# 查看某个 Phase 的变更
git log phase-1-complete..phase-2-complete

# 查看设计决策历史
git log --grep="ADR\|design" --oneline

# 冲突解决
git pull --rebase → 解决冲突 → git rebase --continue → git push

# 回滚
git revert <commit-hash>  # 创建反向 commit（推荐）
git reset --soft HEAD~1   # 撤销 commit 保留代码（本地）

# 统计 commit 数量
git rev-list --count HEAD

# 查看作者贡献
git shortlog -s -n
```

---

**Remember**:
- Git 是唯一可信的历史记录，commit 即文档
- 你的代码，你的 commit
- Code reviewer 是帮手，不是阻碍
- 冲突是正常的，沟通解决
