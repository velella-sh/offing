---
title: Offing
description: 面向代码仓库的本地优先生命周期终止（EOL）与弃用扫描器。
source_sha256: 353cb144550cac4db9adbce21757b6b28cbc9857a8ce316d005a803fdec6b016
---

<p align="center"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/velella-sh/offing/main/.github/assets/mark-night.svg"><img src="https://raw.githubusercontent.com/velella-sh/offing/main/.github/assets/mark-day.svg" width="96" height="96" alt="Offing"></picture></p>
<h1 align="center">Offing</h1>
<p align="center"><strong>看清即将到来的变化，在它落地之前修好。</strong><br>面向代码仓库的本地优先生命周期终止（EOL）与弃用扫描器。</p>

<p align="center"><a href="https://github.com/velella-sh/offing/actions/workflows/ci.yml"><img alt="CI" src="https://img.shields.io/github/actions/workflow/status/velella-sh/offing/ci.yml?branch=main&label=CI&logo=github&logoColor=white&labelColor=1F1F28&color=6A5590&style=flat"></a>
  <a href="https://github.com/velella-sh/offing/actions/workflows/ci.yml"><img alt="覆盖率" src="https://img.shields.io/endpoint?url=https%3A%2F%2Fraw.githubusercontent.com%2Fvelella-sh%2Foffing%2Fbadges%2Fcoverage.json&labelColor=1F1F28&style=flat"></a>
  <a href="https://www.npmjs.com/package/@velella/offing"><img alt="npm" src="https://img.shields.io/npm/v/@velella/offing?logo=npm&logoColor=white&labelColor=1F1F28&color=6A5590&style=flat"></a>
  <a href="https://github.com/velella-sh/offing/blob/main/LICENSE"><img alt="许可证：Apache-2.0" src="https://img.shields.io/github/license/velella-sh/offing?labelColor=1F1F28&color=6A5590&style=flat"></a>
  <!-- <a href="https://github.com/velella-sh/offing/actions/workflows/ci.yml"><img alt="Offing" src="https://raw.githubusercontent.com/velella-sh/offing/badges/offing-badge.svg"></a> -->
  <a href="https://securityscorecards.dev/viewer/?uri=github.com/velella-sh/offing"><img alt="OpenSSF Scorecard" src="https://img.shields.io/ossf-scorecard/github.com/velella-sh/offing?label=openssf%20scorecard&labelColor=1F1F28&color=6A5590&style=flat"></a>
  <a href="https://github.com/velella-sh/ebb"><img alt="EOL 数据由 Ebb 提供" src="https://raw.githubusercontent.com/velella-sh/offing/main/brand/badges/eol-data-by-ebb.svg"></a>
  <!-- <a href="https://skills.sh/velella-sh/offing/offing"><img alt="skills.sh" src="https://skills.sh/b/velella-sh/offing"></a></p> -->

**三件事：**找出即将终止支持的内容、修复它，并阻止新的弃用项进入。

| 任务 | 运行 |
| --- | --- |
| 查找即将到达支持终止的内容 | `npx @velella/offing scan .` |
| 预览修复，不写入任何文件 | `npx @velella/offing fix . --dry-run` |
| 在安装前拦截已弃用的包 | `npx @velella/offing guard npm install <package>` |

<p align="center"><img src="https://raw.githubusercontent.com/velella-sh/offing/main/docs/assets/demos/hero.gif" width="900" alt="终端录屏：npx @velella/offing scan . 报告已弃用的 request 包和一个已终止支持的 Node.js 版本范围，并给出文件、行号、替代方案和来源，随后 offing fix . --dry-run 预览补丁"></p>

<p align="center"><a href="https://github.com/velella-sh/offing#readme">English</a> · <a href="https://velella.sh/offing/i18n/zh/">中文</a> · <a href="https://velella.sh/offing/i18n/ja/">日本語</a> · <a href="https://velella.sh/offing/i18n/es/">Español</a> · <a href="https://velella.sh/offing/i18n/pt/">Português</a> · <a href="https://velella.sh/offing/i18n/fa/">فارسی</a></p>

**漏洞扫描器告诉你今天有什么可以被利用。Offing 告诉你接下来什么会停止工作。**

运行时、软件包和 GitHub Actions 都会收到生命周期终止日期和弃用通知。没有人去读这些通知，所以第一个信号往往是截止日那天 CI 变红。Offing 读取你的仓库，找出每一个面临期限的依赖，并指向确切的文件和行，同时给出日期、来源和替代方案。

- **本地优先。** 它扫描你本地检出的代码。你的代码不会离开你的机器。
- **凭证据，不靠猜测。** 每条发现都注明来源，并说明匹配的置信度。
- **同样面向智能体。** 编程智能体可以在添加某个包之前先检查它，从而不再在 `request` 退役的那一年还推荐它。

## 立即试用

需要 Node.js 22 或更高版本，以及一个 Git 检出目录。无需安装、无需账号、无需配置。

```bash
npx --yes @velella/offing scan .
```

```text
Found 5 lifecycle risks. The most urgent:
  HIGH Unsupported actions/checkout runtime (.github/workflows/ci.yml:9)
  MEDIUM Node.js 18 is end-of-life (package.json:5)
  MEDIUM Node.js 19 is end-of-life (package.json:5)
  …and 2 more below.

HIGH request is deprecated
package.json:8
Confidence: range
request is declared in dependencies as 2.88.2. The package is fully deprecated
and no new changes are expected.
Replacement: Native fetch or a maintained HTTP client
Deadline: 2020-02-11
Advisories: GHSA-p8p7-x288-28g6
Usage: src/client.js:1 — import request
Usage: src/client.js:4 — call request.get
Source: https://www.npmjs.com/package/request
```

然后在不写入任何内容的情况下预览修复：`npx --yes @velella/offing fix . --dry-run`。想要日历视图？`npx --yes @velella/offing forecast .` 会按月列出未来十二个月内到期的内容。

## 适用场景

| 你想要                               | 运行                                                                                                                                                                                                  |
| ------------------------------------ | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 查看本仓库中有什么即将到期           | `npx @velella/offing scan .`                                                                                                                                                                          |
| 查看未来十二个月内有什么到期         | `npx @velella/offing forecast .`                                                                                                                                                                      |
| 在添加某个依赖之前先检查它           | `npx @velella/ebb check pkg:npm/request@2.88.2`                                                                                                                                                    |
| 在推送之前拦住已弃用的代码           | `npx @velella/offing init --hooks --dry-run` 预览 Git 钩子                                                                                                                                            |
| 为每个拉取请求设置门禁               | 下面的 [GitHub Action](https://velella.sh/offing/GITHUB_ACTION/)                                                                                                                                      |
| 让你的编程智能体保持可靠             | `npx skills add velella-sh/offing`（[Agent Skill](https://velella.sh/offing/AGENT_SKILLS/)）或[本地 MCP 服务器](https://velella.sh/offing/MCP/)（另有 [`llms.txt`](https://velella.sh/offing/llms.txt)） |

将它添加到 CI：

```yaml
- uses: actions/checkout@v7
- uses: velella-sh/offing@v0.1.5
```

它会在拉取请求上评论一次，之后每次推送时更新这条评论。

## 它读取什么

Node.js 和 npm、Python、Go、Rust、GitHub Actions 等等。它读取的每个文件以及报告的内容见[生态系统](https://velella.sh/offing/ECOSYSTEMS/)，每个生态的支持深度见[兼容性矩阵](https://velella.sh/offing/COMPATIBILITY/#ecosystem-coverage)。

生命周期数据来自开放数据集 [Ebb](https://github.com/velella-sh/ebb)，数据经过签名和版本管理，因此扫描结果可复现。本版本内置 Ebb 数据版本 `0.3.1`（[发行说明](https://github.com/velella-sh/ebb/releases/tag/v0.3.1)）。

## 演示

录制自已发布的 CLI。智能体和机器人的录屏是回放：没有任何模型或智能体宿主在运行。

<details>
<summary>拦截软件包安装</summary>

<img src="https://raw.githubusercontent.com/velella-sh/offing/main/docs/demos/guard.gif" width="900" alt="终端录屏：offing guard 拒绝安装已弃用的 request 包，并指出替代方案">

</details>

<details>
<summary>预测一组仓库（Fleet）</summary>

<img src="https://raw.githubusercontent.com/velella-sh/offing/main/docs/demos/fleet.gif" width="900" alt="终端录屏：offing forecast 读取已保存的 20 个仓库的 Fleet 快照，并按所有者归组 Node.js 18 的截止日期">

</details>

<details>
<summary>发现运行时漂移</summary>

[对照生产环境](../../DRIFT.md#production-drift)：`offing drift . --inventory lambda.json`

<img src="https://raw.githubusercontent.com/velella-sh/offing/main/docs/demos/drift.gif" width="900" alt="终端录屏：offing drift 列出一个仓库中所有 Node.js 和 Python 的版本固定项，并显示它们选中了版本 18 和 22">

</details>

<details>
<summary>追踪容器镜像谱系</summary>

<img src="https://raw.githubusercontent.com/velella-sh/offing/main/docs/demos/lineage.gif" width="900" alt="终端录屏：offing lineage 追踪每个容器镜像的基础镜像，并标记已终止支持的镜像">

</details>

<details>
<summary>抢救 GitHub Actions 工作流</summary>

<img src="https://raw.githubusercontent.com/velella-sh/offing/main/docs/demos/actions-rescue.gif" width="900" alt="终端录屏：offing fix --actions --dry-run 预览新的 action 版本、新的作业镜像以及 set-output 的替代写法">

</details>

<details>
<summary>每周迁移机器人（录制回放）</summary>

<img src="https://raw.githubusercontent.com/velella-sh/offing/main/docs/demos/eol-bot.gif" width="900" alt="终端录屏：一段录制的 autopilot 回放在没有模型的情况下迁移示例项目并运行其测试">

</details>

<details>
<summary>组织仪表板</summary>

<img src="https://raw.githubusercontent.com/velella-sh/offing/main/docs/demos/org-dashboard.gif" width="900" alt="终端录屏：offing org-dashboard 从录制的示例 Fleet 数据中导出仪表板数据">

</details>

<details>
<summary>按需升级</summary>

<img src="https://raw.githubusercontent.com/velella-sh/offing/main/docs/demos/upgrade-on-demand.gif" width="900" alt="终端录屏：offing upgrade nodejs 24 --dry-run 预览将被更改的版本固定项">

</details>

<details>
<summary>Claude Code 智能体钩子回放</summary>

<img src="https://raw.githubusercontent.com/velella-sh/offing/main/docs/demos/agents-fresh-claude-code.gif" width="900" alt="终端录屏：回放的 Claude Code 钩子载荷报告 jade 并返回修复命令">

</details>

<details>
<summary>Codex 智能体钩子回放</summary>

<img src="https://raw.githubusercontent.com/velella-sh/offing/main/docs/demos/agents-fresh-codex.gif" width="900" alt="终端录屏：回放的 Codex 钩子载荷报告 jade 并返回修复命令">

</details>

<details>
<summary>Cursor 智能体钩子回放</summary>

<img src="https://raw.githubusercontent.com/velella-sh/offing/main/docs/demos/agents-fresh-cursor.gif" width="900" alt="终端录屏：回放的 Cursor 钩子载荷报告 jade 并返回修复命令">

</details>

## 它真的有效吗？

- [Offing 对 60 个固定版本仓库中的 50 个完成了测量，并且在全部 45 个 GitHub Actions 修复器用例中，工作流验证始终保持绿色。](https://velella.sh/offing/fix-evals/)[原始运行报告](https://github.com/velella-sh/offing/blob/main/benchmarks/fix-evals/results/2026-11-28/report.json)。
- [《State of EOL 2027》研究分析了 1,000 个固定版本公共 GitHub 仓库中的 1,000 个，在 1,000 次成功扫描中，有 383 个至少包含一个已过生命周期终止日期的运行时。](https://velella.sh/offing/reports/state-of-eol-2027/#lifecycle-findings)

它与你已经在用的工具有何不同：[Renovate](https://velella.sh/offing/compare/renovate/)、[Dependabot](https://velella.sh/offing/compare/dependabot/)、[endoflife.date](https://velella.sh/offing/compare/endoflife-date/)、[HeroDevs](https://velella.sh/offing/compare/herodevs/) 和 [xeol](https://velella.sh/offing/compare/xeol/)。测量数据见[对比总览](https://velella.sh/offing/compare/)。

## 进一步了解

- [快速开始](https://velella.sh/offing/i18n/zh/QUICKSTART/)：首次扫描、基线，以及在已经存在发现项的仓库上采用 Offing。
- [演示](https://velella.sh/offing/DEMO/)：依赖守卫、修复预览、基线和预测的录屏。
- [使用指南](https://velella.sh/offing/USAGE/)和 [CLI 参考](https://velella.sh/offing/CLI/)。
- 用于跨多个仓库升级的 [Autopilot](https://velella.sh/offing/launch/let-autopilot-do-the-upgrade/)、[Fleet](https://velella.sh/offing/FLEET/) 和 [Campaigns](https://velella.sh/offing/CAMPAIGNS/)。
- [路线图](https://velella.sh/offing/ROADMAP/)、[架构](https://velella.sh/offing/ARCHITECTURE/)和[验证](https://velella.sh/offing/VALIDATION/)。

如果 Offing 在某个问题破坏你的构建之前发现了它，点一个 star 能帮助其他人找到它。[提问与问题反馈](https://github.com/velella-sh/offing/issues) · [安全](https://github.com/velella-sh/offing/blob/main/SECURITY.md) · [参与贡献](https://github.com/velella-sh/offing/blob/main/CONTRIBUTING.md)

## 许可证与品牌

Offing 源代码依据 [Apache License 2.0](https://github.com/velella-sh/offing/blob/main/LICENSE) 授权。它读取的生命周期数据来自 [Ebb](https://github.com/velella-sh/ebb)（`@velella/ebb`）：代码依据 [MIT License](https://github.com/velella-sh/ebb/blob/main/LICENSE) 授权，数据集依据 [CC BY 4.0](https://github.com/velella-sh/ebb/blob/main/LICENSE-DATA) 授权，署名信息见 [`ATTRIBUTION.md`](https://github.com/velella-sh/ebb/blob/main/ATTRIBUTION.md)。Offing 的名称、徽标以及 [`brand/`](https://github.com/velella-sh/offing/tree/main/brand) 中的文件是专有品牌资产，适用单独的[品牌资产条款](https://github.com/velella-sh/offing/blob/main/brand/LICENSE.md)。
