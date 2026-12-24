// Chinese (Simplified) messages. The key is the English sentence; tests/i18n.test.ts keeps the keys complete.
export const zh: Readonly<Record<string, string>> = {
  "Unknown language for --lang: {value} (expected {list}).": "--lang 的语言无法识别：{value}（应为 {list}）。",
  "Unknown command: {name}": "未知命令：{name}",
  "print README markup for the published badge": "打印已发布徽章的 README 标记",
  "print shields.io endpoint JSON for the current scan": "打印当前扫描结果的 shields.io endpoint JSON",
  "export recorded campaign progress": "导出已记录的专项进度",
  "preview a pinned migration": "预览一次固定版本的迁移",
  "read recorded campaign state": "读取已记录的专项状态",
  "replay approved checkouts": "重放已批准的检出",
  "check a snippet from stdin, with optional project evidence": "检查来自标准输入的代码片段，可附带项目证据",
  "Missing package URL, for example pkg:npm/request@2.88.2.": "缺少 package URL，例如 pkg:npm/request@2.88.2。",
  "Unknown severity for --fail-on: {value} (expected none, {list}).":
    "--fail-on 的严重级别无法识别：{value}（应为 none、{list}）。",
  "print a shell completion script": "打印 shell 补全脚本",
  "live countdown to each dated deadline": "各个带日期的截止期限的实时倒计时",
  "print a dependabot.yml that groups updates for deprecated packages; does not write files":
    "打印为已弃用软件包分组更新的 dependabot.yml；不写入文件",
  "findings a change introduced or fixed; exit 1 only when it introduced some":
    "某次变更引入或修复的发现项；仅当引入了新项时以 1 退出",
  "report every runtime version a repository states and whether they agree": "报告仓库声明的每个运行时版本及其是否一致",
  "report runtime versions that disagree, per runtime; never writes a file": "按运行时报告不一致的版本；从不写入文件",
  "report runtime versions that disagree; --align prints a patch and writes nothing":
    "报告不一致的运行时版本；--align 打印补丁且不写入任何内容",
  "code version, running version and gap per service; repeat --inventory for each export":
    "各服务的代码版本、运行版本及差距；每个导出文件重复一次 --inventory",
  "CLE 1.0 snapshots, one JSON document per line and component; skipped rules reported on stderr":
    "CLE 1.0 快照，每个组件一个 JSON 文档，各占一行；跳过的规则输出到 stderr",
  "developer-portal catalog: severity counts, next end-of-life date, and report link per scanned path":
    "开发者门户目录：按扫描路径给出严重级别计数、下一个生命周期终止日期和报告链接",
  "print patches for deterministic fixes; nothing is written": "打印确定性修复的补丁；不写入任何内容",
  "apply the fixes on a local offing/fix branch and commit; never pushes":
    "在本地 offing/fix 分支上应用修复并提交；从不推送",
  "play the fixes as a before-and-after view; nothing is written without --branch":
    "以修复前后对比的方式演示修复；不带 --branch 时不写入任何内容",
  "also override transitive end-of-life npm packages; runs npm, pnpm or yarn and uses the network":
    "同时覆盖已终止支持的 npm 传递依赖；会运行 npm、pnpm 或 yarn 并使用网络",
  "fix only the Kubernetes APIs removed by that cluster version": "仅修复在该集群版本中移除的 Kubernetes API",
  "only GitHub Actions workflows: actions, workflow commands, job images":
    "仅限 GitHub Actions 工作流：action、工作流命令、作业镜像",
  "push the workflow fixes and open or update one pull request": "推送工作流修复并创建或更新一个拉取请求",
  "move every version pin to one LTS or supported line": "将所有版本固定项迁移到同一条 LTS 或受支持的版本线",
  "scan pinned repository inputs": "扫描固定版本的仓库输入",
  "one workflow rescue pull request per repository": "每个仓库一个工作流抢修拉取请求",
  "read public github/owner/repository@SHA pins across owners": "跨所有者读取公开的 github/owner/repository@SHA 固定项",
  "save private forecast evidence": "保存私有的预测证据",
  "save private planning evidence": "保存私有的规划证据",
  "what reaches end of life next, by horizon": "按时间范围列出接下来即将终止支持的项目",
  "export the forecast as a calendar": "将预测导出为日历",
  "one-screen summary: the mark beside ecosystems, findings, deadlines, and data age":
    "单屏摘要：标志旁显示生态系统、发现项、截止期限和数据时效",
  "read one Agent Guard v1 JSON request from stdin": "从标准输入读取一个 Agent Guard v1 JSON 请求",
  "check the file an agent just wrote and answer in its hook protocol": "检查代理刚写入的文件，并按其钩子协议应答",
  "supply cached lifecycle evidence at session start": "在会话开始时提供缓存的生命周期证据",
  "ask what to set up; apply the defaults for CI, the pre-push hook, and agents":
    "询问要配置什么；为 CI、pre-push 钩子和代理应用默认值",
  "detect agent host and write matching config": "检测代理宿主并写入匹配的配置",
  "git pre-push hook; combine with --agents": "git pre-push 钩子；可与 --agents 组合",
  "global config and pre-push hook for every repository": "全局配置以及适用于所有仓库的 pre-push 钩子",
  "lifecycle of what a cloud or cluster export names; reads files only": "云或集群导出中列出项目的生命周期；只读取文件",
  "trace container base images": "追踪容器基础镜像",
  "support status, end-of-life date, and evidence for a product": "某产品的支持状态、生命周期终止日期及依据",
  "create match/clean fixtures for a rule Ebb defines": "为 Ebb 定义的规则创建 match/clean 测试样例",
  "export an organization dashboard": "导出组织仪表板",
  "migration waves from a scan; --wave prints one zero-based wave":
    "根据扫描结果划分迁移批次；--wave 打印从零编号的某一批",
  "shell prompt segment such as ⏳2, read from the scan cache only": "shell 提示符片段（如 ⏳2），仅从扫描缓存读取",
  "what a change resolved, left, or introduced; never runs a command": "某次变更解决、保留或引入了什么；从不运行命令",
  "print Renovate packageRules for replacements and runtime pins; does not edit config":
    "打印针对替代项和运行时固定项的 Renovate packageRules；不修改配置",
  "merge saved scan reports by product and owner; reads files only": "按产品和所有者合并已保存的扫描报告；只读取文件",
  "check lifecycle rules for problems before CI does; exits 1 on any problem":
    "在 CI 之前检查生命周期规则的问题；发现任何问题时以 1 退出",
  "run a rule against tests/fixtures/<id>/match and clean; exits 1 on a failed fixture":
    "对 tests/fixtures/<id>/match 和 clean 运行规则；样例失败时以 1 退出",
  '--data-version needs a version, for example 2026.10.01, or "bundled".':
    '--data-version 需要一个版本号，例如 2026.10.01，或 "bundled"。',
  "--kube-version needs a Kubernetes version such as 1.29.": "--kube-version 需要一个 Kubernetes 版本号，例如 1.29。",
  "Unknown selector: {list}. Use an ecosystem or a rule-id prefix (for example npm.package.request).":
    "无法识别的选择器：{list}。请使用生态系统名或规则 ID 前缀（例如 npm.package.request）。",
  "--all needs a directory of repositories and is only available for the scan command.":
    "--all 需要一个包含仓库的目录，且仅适用于 scan 命令。",
  "--all is not available with --demo.": "--all 不能与 --demo 一起使用。",
  "--demo does not take a path argument.": "--demo 不接受路径参数。",
  "--baseline and --write-status are not available with --demo.":
    "--baseline 和 --write-status 不能与 --demo 一起使用。",
  "--as-of (or --today) must be a date (YYYY-MM-DD).": "--as-of（或 --today）必须是日期（YYYY-MM-DD）。",
  "Missing finding ID.": "缺少发现项 ID。",
  "--image-pull requires --image image:<ref>.": "--image-pull 需要同时指定 --image image:<ref>。",
  "Failing because a baseline suppression has expired (--on-expired fail).":
    "因基线抑制项已过期而失败（--on-expired fail）。",
  "--min-support-days must be a whole number of days (0 to 3650).": "--min-support-days 必须是整数天数（0 到 3650）。",
  "--today must be a date (YYYY-MM-DD), --baseline-warn-days a whole number from 0 to 365, and --on-expired one of {list}.":
    "--today 必须是日期（YYYY-MM-DD），--baseline-warn-days 必须是 0 到 365 的整数，--on-expired 必须是以下之一：{list}。",
  "Finding not found: {id}": "未找到发现项：{id}",
  "print enriched CycloneDX or SPDX JSON; leaves the input unchanged":
    "打印补充了信息的 CycloneDX 或 SPDX JSON；输入保持不变",
  "scan an in-memory demo project that always has findings": "扫描内存中的演示项目，它总会产生发现项",
  "scan as the world will look on a date; --today is an alias": "按某一日期时的状况扫描；--today 是其别名",
  "warn on lines whose support ends within n days": "对支持将在 n 天内结束的版本线发出警告",
  "report only the Kubernetes APIs removed by that cluster version": "仅报告在该集群版本中移除的 Kubernetes API",
  "also list findings with no source usage": "同时列出没有源码使用的发现项",
  "browse findings and open them in $EDITOR; plain text when not a terminal":
    "浏览发现项并在 $EDITOR 中打开；非终端时输出纯文本",
  "exit 1 when a finding is at or above the severity": "当存在达到或超过该严重级别的发现项时以 1 退出",
  "ignore paths or glob patterns during scan": "扫描时忽略路径或 glob 模式",
  "keep only matching findings; repeatable": "仅保留匹配的发现项；可重复",
  "drop matching findings; repeatable": "丢弃匹配的发现项；可重复",
  "bypass the scan cache and re-scan all files fresh": "绕过扫描缓存，重新扫描所有文件",
  "several projects, per-project and combined counts": "多个项目，给出各项目及合计数量",
  "monorepo: report one workspace package": "monorepo：报告单个工作区软件包",
  "group findings by CODEOWNERS owner; files with no owner are listed as unowned":
    "按 CODEOWNERS 所有者分组发现项；无所有者的文件列为 unowned",
  "scan a CycloneDX, SPDX or Syft JSON SBOM": "扫描 CycloneDX、SPDX 或 Syft 的 JSON SBOM",
  "fail when a supported deadline is within the lookahead": "当受支持的截止期限落在前瞻范围内时失败",
  "block ended or upcoming deadlines": "阻止已到期或即将到期的项目",
  "apply an inherited fleet policy": "应用继承的机群策略",
  "scan a Linux container image": "扫描 Linux 容器镜像",
  "print a static SVG summary of findings, next end of life, and data age":
    "打印静态 SVG 摘要：发现项、下一个生命周期终止和数据时效",
  "month-by-month aging: files turn red as deadlines pass": "逐月老化视图：截止期限过去时文件变红",
  "dependencies whose declared support excludes the target runtime": "声明的支持范围不包含目标运行时的依赖项",
  "move a runtime, image or direct npm package to a version; --pr opens a pull request":
    "将运行时、镜像或直接 npm 依赖迁移到某版本；--pr 创建拉取请求",
  "check the installed release's files against its manifest and say what it cannot check offline":
    "对照清单检查已安装版本的文件，并说明哪些内容无法离线检查",
  "check a pull request receipt, the same as offing proof verify": "检查拉取请求回执，等同于 offing proof verify",
  "register a project for the digest": "为摘要注册一个项目",
  "re-scan registered projects, print only what changed": "重新扫描已注册项目，仅打印变化部分",
  "ranked risk board across watched projects, with trend arrows": "跨受监视项目的风险排行榜，带趋势箭头",
  "year-in-review cards: fixed, introduced, net, oldest ended, top owners, next deadline":
    "年度回顾卡片：已修复、已引入、净变化、最早到期、主要所有者、下一个截止期限",
  "Examples:": "示例：",
  "on unexpected failures, print the stack trace": "发生意外故障时打印堆栈跟踪",
  "language of messages; the default follows LANG": "消息语言；默认跟随 LANG",
  "Offing — local-first deprecation intelligence": "Offing — 本地优先的弃用情报",
  "Usage:": "用法：",
  "{low} to {high} hours, likely {likely}": "{low} 到 {high} 小时，最可能为 {likely}",
  "Effort: {range}": "工作量：{range}",
  "because: {reasons}": "依据：{reasons}",
  "Next: {step}": "下一步：{step}",
  "Path does not exist: {path}": "路径不存在：{path}",
  "Pass an existing directory, or run the command from inside the repository.":
    "请传入一个已存在的目录，或在仓库内运行该命令。",
  "Not a directory: {path}": "不是目录：{path}",
  "Pass a repository directory, not a file.": "请传入仓库目录，而不是文件。",
  "Cannot read path: {path}": "无法读取路径：{path}",
  "Check permissions on that path, then retry.": "请检查该路径的权限后重试。",
  "Next: raise the limit with NODE_OPTIONS=--max-old-space-size=<megabytes>, or scan a smaller path.":
    "下一步：通过 NODE_OPTIONS=--max-old-space-size=<megabytes> 提高上限，或扫描更小的路径。",
  "If this looks like a bug, open an issue with the stack trace above.":
    "如果这像是一个缺陷，请附上以上堆栈跟踪提交 issue。",
  "Re-run with --debug to see the stack trace, then open an issue if it persists.":
    "加上 --debug 重新运行以查看堆栈跟踪，若问题仍存在请提交 issue。",
  "Offing failed unexpectedly: {error}": "Offing 意外失败：{error}",
  "1 finding omitted: no source usage found (code_not_reachable).":
    "省略了 1 个发现项：未找到源码使用（code_not_reachable）。",
  "{count} findings omitted: no source usage found (code_not_reachable).":
    "省略了 {count} 个发现项：未找到源码使用（code_not_reachable）。",
  "Weather: {value}": "天气：{value}",
  "Forecast: {from} to {to}": "预测范围：{from} 至 {to}",
  "Lifecycle findings: {findings}; upcoming deadlines: {upcoming}; no data: {noData}.":
    "生命周期发现项：{findings}；即将到来的截止期限：{upcoming}；无数据：{noData}。",
  "This folder is empty. Offing looks for manifests, lockfiles, and CI workflows.":
    "此文件夹为空。Offing 会查找清单文件、锁文件和 CI 工作流。",
  "Try the demo: {url}": "试用演示：{url}",
  "Git history is not available; Offing scanned the files on disk.": "没有 Git 历史记录；Offing 扫描了磁盘上的文件。",
  "Next: offing init --agents (add agent guard instructions)": "下一步：offing init --agents（添加代理防护说明）",
  "Usage: offing [--as-of <YYYY-MM-DD>] [--json]": "用法：offing [--as-of <YYYY-MM-DD>] [--json]",
  "--as-of must be a date (YYYY-MM-DD).": "--as-of 必须是日期（YYYY-MM-DD）。",
  "There is nothing for Autopilot to fix.": "没有可供 Autopilot 修复的内容。",
  "Autopilot can fix {count}; run offing autopilot . --dry-run --wave 0 to preview.":
    "Autopilot 可以修复 {count} 项；运行 offing autopilot . --dry-run --wave 0 预览。",
  "Policy rule {rule} failed for {path} ({id}).": "策略规则 {rule} 在 {path} 处未通过（{id}）。",
  "Predicted date {date} ({confidence} confidence).": "预计日期 {date}（置信度 {confidence}）。",
  "Exception expired on {date}: {reason}.": "例外已于 {date} 过期：{reason}。",
  today: "今天",
  "1 day ago": "1 天前",
  "{count} days ago": "{count} 天前",
  stale: "已过时",
  "Data: {source} {version}, evidence reviewed through {date}": "数据：{source} {version}，依据审核截至 {date}",
  none: "无",
  "{paths}, ... and {count} more": "{paths}，……另有 {count} 个",
  "No lifecycle risks found.": "未发现生命周期风险。",
  "Ecosystems detected: {list}": "检测到的生态系统：{list}",
  "Files read: {list}": "读取的文件：{list}",
  "Data version: {version}": "数据版本：{version}",
  "Unsupported files: {list}": "不支持的文件：{list}",
  "Coverage is partial: only the first {count} entries were checked.": "覆盖不完整：仅检查了前 {count} 个条目。",
  "Next: run `offing scan --demo` to see what a finding looks like.":
    "下一步：运行 `offing scan --demo` 查看发现项的样子。",
  "Next: after a scan reports findings, run `offing explain <finding-id>` for details.":
    "下一步：扫描报告发现项后，运行 `offing explain <finding-id>` 查看详情。",
  "No lifecycle risks found. Offing checked this repository and it looks healthy.":
    "未发现生命周期风险。Offing 检查了此仓库，状况良好。",
  "Next: run `offing init --personal` to check every repository before you push.":
    "下一步：运行 `offing init --personal`，在推送前检查每个仓库。",
  "Found 1 lifecycle risk. The most urgent:": "发现 1 个生命周期风险。最紧急的：",
  "Found {count} lifecycle risks. The most urgent:": "发现 {count} 个生命周期风险。最紧急的：",
  "…and {count} more below.": "……下面还有 {count} 个。",
  "Impact: {level} ({usages} usages across {files} files)": "影响：{level}（{files} 个文件中有 {usages} 处使用）",
  "found in {packages}": "见于 {packages}",
  "Affected packages: {count}": "受影响的软件包：{count}",
  "Package {name} ({count})": "软件包 {name}（{count}）",
  "Confidence: {value}": "置信度：{value}",
  "Path: {value}": "依赖路径：{value}",
  "Replacement: {value}": "替代项：{value}",
  "Deadline: {value}": "截止期限：{value}",
  "Advisories: {value}": "安全公告：{value}",
  "Usage: {value}": "使用处：{value}",
  "Source: {url}": "来源：{url}",
  "Repository: {path}": "仓库：{path}",
  "Image: {target}": "镜像：{target}",
  Runtime: "运行时",
  "Components checked: {count} ({unknown} without lifecycle data; use JSON for details)":
    "已检查组件：{count}（{unknown} 个没有生命周期数据；详情请使用 JSON）",
  "Use --show-all to list them.": "使用 --show-all 列出它们。",
  "Findings: {count}": "发现项：{count}",
  "Unclassified: 1 pinned reference (use JSON output for details)": "未分类：1 个固定版本引用（详情请使用 JSON 输出）",
  "Unclassified: {count} pinned references (use JSON output for details)":
    "未分类：{count} 个固定版本引用（详情请使用 JSON 输出）",
  "{count} expiring": "{count} 个即将过期",
  "{count} expiring within {days} days": "{count} 个将在 {days} 天内过期",
  "Baseline: 1 finding suppressed, {expiring}, {expired} expired.":
    "基线：已抑制 1 个发现项，{expiring}，{expired} 个已过期。",
  "Baseline: {count} findings suppressed, {expiring}, {expired} expired.":
    "基线：已抑制 {count} 个发现项，{expiring}，{expired} 个已过期。",
  "Offing scan": "Offing 扫描",
  "Only: {list}": "仅限：{list}",
  "Excluded: {list}": "排除：{list}",
  "No lifecycle findings for the observed image components.": "观察到的镜像组件没有生命周期发现项。",
  "Note: {text}": "注意：{text}",
  "Offing check": "Offing 检查",
  "Status: {value}": "状态：{value}",
  'Warning: The lifecycle data is {days} days old (stale after 30), so this answer may miss recent changes. Run "offing data update".':
    '警告：生命周期数据已有 {days} 天（超过 30 天即视为过时），因此该结果可能遗漏近期变化。请运行 "offing data update"。',
  "Event: {value}": "事件：{value}",
  "Affected versions: {value}": "受影响版本：{value}",
  "ID: {value}": "ID：{value}",
  "Rule: {value}": "规则：{value}",
  "Location: {value}": "位置：{value}",
  "Affected usages:": "受影响的使用处：",
  "Sources:": "来源：",
};
