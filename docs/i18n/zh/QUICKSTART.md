---
title: "快速开始"
description: "五个可直接复制粘贴的步骤，从首次扫描到在 CI 中建立基线。你需要 Node.js 22 或更高版本，以及一个待扫描的仓库。所有命令都在本地运行，不会上传任何内容。"
source_sha256: 545aa7aca71dbe5aebecfbf502ae06272ca1e9a48abcd674ba0eef17fb59a8cc
---

# 快速开始

五个可直接复制粘贴的步骤，从首次扫描到在 CI 中建立基线。你需要 Node.js 22 或更高版本，以及一个待扫描的仓库。所有命令都在本地运行，不会上传任何内容。

> [!NOTE]
> 扫描在本地运行，不会上传任何内容。在扫描开始之前，`npx` 可能会下载 Offing 及其依赖。

## 1. 无需配置即可运行 Offing

在你要扫描的目录中：

```bash
npx --yes @velella/offing
```

无需任何子命令。Offing 扫描当前目录，并打印最重要的发现和即将到来的生命周期截止日期。安装完成后，它读取仓库文件（例如清单文件、锁文件、工作流和源文件），以及本地的 Ebb 生命周期数据。首次运行绝不会弹出提示、写入文件或使用网络。如果 Git 历史不可用，它仍会扫描磁盘上的文件。如需包含发现项 ID、替代方案和证据的完整报告，请运行 `npx --yes @velella/offing scan .`。使用 `npx --yes @velella/offing --json` 可获得不带下一步提示的结构化预测。

如果第一波 Autopilot 有经过确认的离线 codemod，预测结果会在末尾给出它们的数量。运行 `npx --yes @velella/offing autopilot . --dry-run --wave 0` 可查看哪些发现项有确定性的修改可用。该预览使用当前文件，不会应用补丁或运行测试。如果这一波没有离线修复，预测结果会说明 Autopilot 没有可修复的内容，并省略预览命令。

不带子命令的调用需要 Offing 0.1.2 或更高版本。发布之前想试用它，请使用 Offing 的检出目录。

### 试用演示

在 [Offing](https://github.com/velella-sh/offing) 的检出目录中运行：

```bash
npm ci
npm run example --silent -- demo --as-of 2026-10-25
```

示例运行器将演示项目复制到一个临时目录，并在其中不带子命令地运行 Offing。固定的日期使输出可复现：

```text
Weather: clear
Forecast: 2026-10-25 to 2027-10-25
Lifecycle findings: 5; upcoming deadlines: 0; no data: 0.
  HIGH Unsupported actions/checkout runtime (.github/workflows/ci.yml:9)
  MEDIUM Node.js 18 is end-of-life (package.json:5)
  MEDIUM Node.js 19 is end-of-life (package.json:5)
Git history is not available; Offing scanned the files on disk.

Next: offing forecast
Next: offing init --hooks
Next: offing init --agents (add agent guard instructions)
```

### 首次下载大小

在搭载 Node.js 22.23.1 和 npm 10.9.8 的 macOS arm64 上，清空缓存后用 `npx` 安装已发布的 `@velella/offing@0.1.1`，在 12 个软件包 tarball（含依赖）中共下载了 **5,208,351 个压缩字节**（约 5.21 MB）。该数字不含注册表元数据和协议开销；确切大小可能因平台和依赖版本而异。要在 Offing 检出目录中重新测量，请运行 `npm run benchmark:first-run -- --npx-size`。

### 首次预测耗时

一次托管环境的发布演练，将来自提交 `b2597c58488f` 的候选包 `velella-offing-0.1.1.tgz` 安装后，针对 Koa、Sample Project 和 Bubble Tea 的固定快照运行。18 个样本中的每一个都使用全新的 npm 缓存。候选包来自本地 tarball，因此 tarball 下载时间段衡量的是它的注册表依赖。报告还记录了 npm 的完整安装阶段（包含下载），以及从安装结束到首次预测的时间。[候选版本计时证据](https://github.com/velella-sh/offing/actions/runs/47486225925)

| 托管运行器 | Node.js 22.23.5 | Node.js 24.22.3 |
| --- | ---: | ---: |
| Linux x64 | 1.827–3.242 s | 2.473–3.047 s |
| macOS arm64 | 4.417–5.481 s | 4.145–5.283 s |
| Windows x64 | 6.079–7.797 s | 7.131–8.078 s |

本次演练中全部 18 个样本都在 10 秒预算之内。当某个样本超出预算时，同一门禁会保留其计时数据，此前一次在 Node.js 22 上的 Windows 运行就是如此。[更早的计时证据](https://github.com/velella-sh/offing/actions/runs/46086052323)

每周基准测试从 npm 安装一个精确的已发布版本，因此它的 tarball 下载时间段也包含 Offing 本身。已发布的 `@velella/offing@0.1.1` 在五组运行器上完成了安装，但其不带子命令的调用没有打印任何预测结果。macOS Node.js 24 作业被取消。已发布版本的首次预测时间预算仍未得到验证。[已发布 0.1.1 的计时证据](https://github.com/velella-sh/offing/actions/runs/46466927361) · [每周 First minute 运行记录](https://github.com/velella-sh/offing/actions/workflows/first-minute.yml)

## 2. 在添加某个依赖之前先检查它

```bash
npx @velella/ebb check pkg:npm/request@2.88.2
```

这个问题由 [Ebb](https://velella.sh/ebb/) 回答：该命令打印生命周期问题、替代方案和证据。当软件包已弃用或更糟（`--fail-on`）时，它以 `1` 退出，否则以 `0` 退出。`no-data` 表示 Ebb 没有针对该包的规则，并不表示它是安全的。

## 3. 阅读一条发现项的证据

从完整扫描结果中挑选一条受支持的发现项。要在配置 CI 之前查看它的来源和迁移背景、
做一次本地修改并验证结果，请按照
[验证一次本地修改](../../RECEIPTS.md#verify-one-local-edit)操作。该流程使用已安装的
CLI，并将证据保存在你的检出目录之外。如果扫描结果中没有你能处理的受支持
发现项，就到此为止。

## 4. 将检查添加到 CI

创建 `.github/workflows/offing.yml`：

```yaml
name: Offing

on:
  pull_request:

permissions:
  contents: read

jobs:
  scan:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v7
      - uses: velella-sh/offing@v0.1.1
        with:
          fail-on-severity: high
```

该 action 会为拉取请求添加注解，可将 SARIF 上传到代码扫描，并在发现项达到或高于所选严重级别时让作业失败。输入参数、权限和产物见 [GitHub Action 指南](../../GITHUB_ACTION.md)。

## 5. 添加基线

接受你已经知道的发现项，之后只报告新出现的回归：

```bash
npx @velella/offing baseline .
npx @velella/offing scan . --baseline .offing-baseline.json
```

提交 `.offing-baseline.json`。action 通过 `baseline: .offing-baseline.json` 读取同一个文件。

## 下一步

- [在每种渠道安装 Offing](../../INSTALL.md)
- 通过 Agent Skill 或[本地 MCP 服务器](../../MCP.md)[与智能体配合使用](../../AGENT_SKILLS.md)
- [生命周期规则](../../RULES.md)和[证据政策](../../../CONTRIBUTING.md#evidence-policy)
- [参与贡献](../../../CONTRIBUTING.md)
