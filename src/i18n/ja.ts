// Japanese messages. The key is the English sentence; tests/i18n.test.ts keeps the keys complete.
export const ja: Readonly<Record<string, string>> = {
  "Unknown language for --lang: {value} (expected {list}).":
    "--lang の言語が不明です: {value}（指定できるのは {list}）。",
  "Unknown command: {name}": "不明なコマンドです: {name}",
  "print README markup for the published badge": "公開済みバッジの README 用マークアップを出力する",
  "print shields.io endpoint JSON for the current scan": "現在のスキャン結果の shields.io endpoint JSON を出力する",
  "export recorded campaign progress": "記録済みキャンペーンの進捗をエクスポートする",
  "preview a pinned migration": "固定された移行をプレビューする",
  "read recorded campaign state": "記録済みキャンペーンの状態を読み取る",
  "replay approved checkouts": "承認済みチェックアウトを再実行する",
  "check a snippet from stdin, with optional project evidence":
    "標準入力のスニペットを検査する（プロジェクトの根拠を任意で指定）",
  "Missing package URL, for example pkg:npm/request@2.88.2.": "package URL がありません。例: pkg:npm/request@2.88.2",
  "Unknown severity for --fail-on: {value} (expected none, {list}).":
    "--fail-on の重大度が不明です: {value}（指定できるのは none, {list}）。",
  "print a shell completion script": "シェル補完スクリプトを出力する",
  "live countdown to each dated deadline": "日付のある各期限へのリアルタイムカウントダウン",
  "print a dependabot.yml that groups updates for deprecated packages; does not write files":
    "非推奨パッケージの更新をまとめる dependabot.yml を出力する（ファイルは書き込まない）",
  "findings a change introduced or fixed; exit 1 only when it introduced some":
    "変更で追加または解消された検出結果。追加があった場合のみ終了コード 1",
  "report every runtime version a repository states and whether they agree":
    "リポジトリが指定する全ランタイムバージョンと、それらが一致するかを報告する",
  "report runtime versions that disagree, per runtime; never writes a file":
    "一致しないランタイムバージョンをランタイムごとに報告する（ファイルは書き込まない）",
  "report runtime versions that disagree; --align prints a patch and writes nothing":
    "一致しないランタイムバージョンを報告する。--align はパッチを出力し、何も書き込まない",
  "code version, running version and gap per service; repeat --inventory for each export":
    "サービスごとのコード上のバージョン、稼働バージョン、差分。エクスポートごとに --inventory を繰り返す",
  "CLE 1.0 snapshots, one JSON document per line and component; skipped rules reported on stderr":
    "CLE 1.0 スナップショット（コンポーネントごとに 1 つの JSON 文書を 1 行で出力）。除外したルールは stderr に出力",
  "developer-portal catalog: severity counts, next end-of-life date, and report link per scanned path":
    "開発者ポータル用カタログ: スキャンパスごとの重大度別件数、次のサポート終了日、レポートへのリンク",
  "print patches for deterministic fixes; nothing is written": "決定的な修正のパッチを出力する（何も書き込まない）",
  "apply the fixes on a local offing/fix branch and commit; never pushes":
    "ローカルの offing/fix ブランチに修正を適用してコミットする（プッシュはしない）",
  "play the fixes as a before-and-after view; nothing is written without --branch":
    "修正を前後比較として再生する。--branch がなければ何も書き込まない",
  "also override transitive end-of-life npm packages; runs npm, pnpm or yarn and uses the network":
    "サポート終了した推移的 npm パッケージも上書きする。npm、pnpm、yarn を実行しネットワークを使う",
  "fix only the Kubernetes APIs removed by that cluster version":
    "そのクラスタバージョンで削除される Kubernetes API のみを修正する",
  "only GitHub Actions workflows: actions, workflow commands, job images":
    "GitHub Actions ワークフローのみ: アクション、ワークフローコマンド、ジョブイメージ",
  "push the workflow fixes and open or update one pull request":
    "ワークフローの修正をプッシュし、プルリクエストを 1 件作成または更新する",
  "move every version pin to one LTS or supported line":
    "すべてのバージョン固定を 1 つの LTS またはサポート中の系列に移す",
  "scan pinned repository inputs": "固定されたリポジトリ入力をスキャンする",
  "one workflow rescue pull request per repository": "リポジトリごとにワークフロー救済プルリクエストを 1 件作成する",
  "read public github/owner/repository@SHA pins across owners":
    "複数の所有者にわたり公開の github/owner/repository@SHA 固定を読み取る",
  "save private forecast evidence": "非公開の予測根拠を保存する",
  "save private planning evidence": "非公開の計画根拠を保存する",
  "what reaches end of life next, by horizon": "次にサポートが終了するものを期間別に表示する",
  "export the forecast as a calendar": "予測をカレンダーとしてエクスポートする",
  "one-screen summary: the mark beside ecosystems, findings, deadlines, and data age":
    "1 画面の要約: マークの横にエコシステム、検出結果、期限、データの経過日数",
  "read one Agent Guard v1 JSON request from stdin": "標準入力から Agent Guard v1 の JSON リクエストを 1 件読み取る",
  "check the file an agent just wrote and answer in its hook protocol":
    "エージェントが書き込んだファイルを検査し、そのフックプロトコルで応答する",
  "supply cached lifecycle evidence at session start": "セッション開始時にキャッシュ済みのライフサイクル根拠を渡す",
  "ask what to set up; apply the defaults for CI, the pre-push hook, and agents":
    "何を設定するか確認し、CI、pre-push フック、エージェントの既定値を適用する",
  "detect agent host and write matching config": "エージェントホストを検出し、対応する設定を書き込む",
  "git pre-push hook; combine with --agents": "git の pre-push フック。--agents と併用可能",
  "global config and pre-push hook for every repository": "全リポジトリ向けのグローバル設定と pre-push フック",
  "lifecycle of what a cloud or cluster export names; reads files only":
    "クラウドやクラスタのエクスポートに含まれる項目のライフサイクル（ファイルを読むだけ）",
  "trace container base images": "コンテナのベースイメージをたどる",
  "support status, end-of-life date, and evidence for a product": "製品のサポート状況、サポート終了日、根拠",
  "create match/clean fixtures for a rule Ebb defines": "Ebb が定義するルール用の match/clean フィクスチャを作成する",
  "export an organization dashboard": "組織ダッシュボードをエクスポートする",
  "migration waves from a scan; --wave prints one zero-based wave":
    "スキャン結果から移行ウェーブを作成する。--wave は 0 始まりの 1 ウェーブを出力",
  "shell prompt segment such as ⏳2, read from the scan cache only":
    "⏳2 のようなシェルプロンプト用表示（スキャンキャッシュからのみ読み取る）",
  "what a change resolved, left, or introduced; never runs a command":
    "変更が何を解決し、残し、追加したかを示す（コマンドは実行しない）",
  "print Renovate packageRules for replacements and runtime pins; does not edit config":
    "置き換えとランタイム固定用の Renovate packageRules を出力する（設定は編集しない）",
  "merge saved scan reports by product and owner; reads files only":
    "保存済みスキャンレポートを製品と所有者ごとに統合する（ファイルを読むだけ）",
  "check lifecycle rules for problems before CI does; exits 1 on any problem":
    "CI より先にライフサイクルルールの問題を検査する。問題があれば終了コード 1",
  "run a rule against tests/fixtures/<id>/match and clean; exits 1 on a failed fixture":
    "tests/fixtures/<id>/match と clean に対してルールを実行する。失敗すれば終了コード 1",
  '--data-version needs a version, for example 2026.10.01, or "bundled".':
    '--data-version にはバージョンが必要です。例: 2026.10.01 または "bundled"',
  "--kube-version needs a Kubernetes version such as 1.29.":
    "--kube-version には 1.29 のような Kubernetes バージョンが必要です。",
  "Unknown selector: {list}. Use an ecosystem or a rule-id prefix (for example npm.package.request).":
    "不明なセレクタです: {list}。エコシステム名かルール ID の接頭辞を指定してください（例: npm.package.request）。",
  "--all needs a directory of repositories and is only available for the scan command.":
    "--all にはリポジトリを含むディレクトリが必要で、scan コマンドでのみ使えます。",
  "--all is not available with --demo.": "--all は --demo と併用できません。",
  "--demo does not take a path argument.": "--demo はパス引数を取りません。",
  "--baseline and --write-status are not available with --demo.":
    "--baseline と --write-status は --demo と併用できません。",
  "--as-of (or --today) must be a date (YYYY-MM-DD).":
    "--as-of（または --today）は日付（YYYY-MM-DD）である必要があります。",
  "Missing finding ID.": "検出結果の ID がありません。",
  "--image-pull requires --image image:<ref>.": "--image-pull には --image image:<ref> が必要です。",
  "Failing because a baseline suppression has expired (--on-expired fail).":
    "期限切れのベースライン抑制があるため失敗しました（--on-expired fail）。",
  "--min-support-days must be a whole number of days (0 to 3650).":
    "--min-support-days は整数の日数（0〜3650）である必要があります。",
  "--today must be a date (YYYY-MM-DD), --baseline-warn-days a whole number from 0 to 365, and --on-expired one of {list}.":
    "--today は日付（YYYY-MM-DD）、--baseline-warn-days は 0〜365 の整数、--on-expired は {list} のいずれかである必要があります。",
  "Finding not found: {id}": "検出結果が見つかりません: {id}",
  "print enriched CycloneDX or SPDX JSON; leaves the input unchanged":
    "情報を付加した CycloneDX または SPDX の JSON を出力する（入力は変更しない）",
  "scan an in-memory demo project that always has findings":
    "必ず検出結果が出るメモリ上のデモプロジェクトをスキャンする",
  "scan as the world will look on a date; --today is an alias": "指定日時点の状態としてスキャンする。--today は別名",
  "warn on lines whose support ends within n days": "サポートが n 日以内に終了する系列を警告する",
  "report only the Kubernetes APIs removed by that cluster version":
    "そのクラスタバージョンで削除される Kubernetes API のみを報告する",
  "also list findings with no source usage": "ソースで使用されていない検出結果も一覧に含める",
  "browse findings and open them in $EDITOR; plain text when not a terminal":
    "検出結果を閲覧して $EDITOR で開く。端末でなければプレーンテキスト",
  "exit 1 when a finding is at or above the severity": "指定の重大度以上の検出結果があれば終了コード 1",
  "ignore paths or glob patterns during scan": "スキャン時にパスや glob パターンを無視する",
  "keep only matching findings; repeatable": "一致する検出結果だけを残す（繰り返し指定可）",
  "drop matching findings; repeatable": "一致する検出結果を除外する（繰り返し指定可）",
  "bypass the scan cache and re-scan all files fresh": "スキャンキャッシュを使わず全ファイルを再スキャンする",
  "several projects, per-project and combined counts": "複数プロジェクト。プロジェクト別と合計の件数",
  "monorepo: report one workspace package": "monorepo: ワークスペースパッケージを 1 つ報告する",
  "group findings by CODEOWNERS owner; files with no owner are listed as unowned":
    "CODEOWNERS の所有者ごとに検出結果をまとめる。所有者のないファイルは unowned",
  "scan a CycloneDX, SPDX or Syft JSON SBOM": "CycloneDX、SPDX、Syft の JSON SBOM をスキャンする",
  "fail when a supported deadline is within the lookahead": "サポート期限が先読み期間内にある場合は失敗する",
  "block ended or upcoming deadlines": "終了済みまたは間近の期限をブロックする",
  "apply an inherited fleet policy": "継承したフリートポリシーを適用する",
  "scan a Linux container image": "Linux コンテナイメージをスキャンする",
  "print a static SVG summary of findings, next end of life, and data age":
    "検出結果、次のサポート終了、データの経過日数をまとめた静的 SVG を出力する",
  "month-by-month aging: files turn red as deadlines pass": "月ごとの経年表示: 期限が過ぎるとファイルが赤くなる",
  "dependencies whose declared support excludes the target runtime":
    "宣言されたサポート範囲が対象ランタイムを含まない依存関係",
  "move a runtime, image or direct npm package to a version; --pr opens a pull request":
    "ランタイム、イメージ、直接の npm パッケージを指定バージョンへ移行する。--pr はプルリクエストを作成",
  "check the installed release's files against its manifest and say what it cannot check offline":
    "インストール済みリリースのファイルをマニフェストと照合し、オフラインで確認できない項目を示す",
  "check a pull request receipt, the same as offing proof verify":
    "プルリクエストのレシートを検査する（offing proof verify と同じ）",
  "register a project for the digest": "ダイジェスト用にプロジェクトを登録する",
  "re-scan registered projects, print only what changed":
    "登録済みプロジェクトを再スキャンし、変化した点だけを出力する",
  "ranked risk board across watched projects, with trend arrows":
    "監視中プロジェクト全体のリスク順位表（傾向の矢印付き）",
  "year-in-review cards: fixed, introduced, net, oldest ended, top owners, next deadline":
    "年間まとめカード: 解消、追加、差し引き、最も古い終了、主な所有者、次の期限",
  "Examples:": "例:",
  "on unexpected failures, print the stack trace": "予期しない失敗時にスタックトレースを出力する",
  "language of messages; the default follows LANG": "メッセージの言語。既定は LANG に従う",
  "Offing — local-first deprecation intelligence": "Offing — ローカル優先の非推奨インテリジェンス",
  "Usage:": "使い方:",
  "{low} to {high} hours, likely {likely}": "{low}〜{high} 時間（最も可能性が高いのは {likely}）",
  "Effort: {range}": "工数: {range}",
  "because: {reasons}": "理由: {reasons}",
  "Next: {step}": "次の手順: {step}",
  "Path does not exist: {path}": "パスが存在しません: {path}",
  "Pass an existing directory, or run the command from inside the repository.":
    "既存のディレクトリを指定するか、リポジトリ内でコマンドを実行してください。",
  "Not a directory: {path}": "ディレクトリではありません: {path}",
  "Pass a repository directory, not a file.": "ファイルではなくリポジトリのディレクトリを指定してください。",
  "Cannot read path: {path}": "パスを読み取れません: {path}",
  "Check permissions on that path, then retry.": "そのパスの権限を確認してから再実行してください。",
  "Next: raise the limit with NODE_OPTIONS=--max-old-space-size=<megabytes>, or scan a smaller path.":
    "次の手順: NODE_OPTIONS=--max-old-space-size=<megabytes> で上限を上げるか、より小さいパスをスキャンしてください。",
  "If this looks like a bug, open an issue with the stack trace above.":
    "不具合と思われる場合は、上のスタックトレースを添えて issue を作成してください。",
  "Re-run with --debug to see the stack trace, then open an issue if it persists.":
    "--debug を付けて再実行するとスタックトレースを確認できます。解消しなければ issue を作成してください。",
  "Offing failed unexpectedly: {error}": "Offing が予期せず失敗しました: {error}",
  "1 finding omitted: no source usage found (code_not_reachable).":
    "検出結果 1 件を省略しました: ソースでの使用が見つかりません（code_not_reachable）。",
  "{count} findings omitted: no source usage found (code_not_reachable).":
    "検出結果 {count} 件を省略しました: ソースでの使用が見つかりません（code_not_reachable）。",
  "Weather: {value}": "天気: {value}",
  "Forecast: {from} to {to}": "予測期間: {from} 〜 {to}",
  "Lifecycle findings: {findings}; upcoming deadlines: {upcoming}; no data: {noData}.":
    "ライフサイクル検出結果: {findings}、今後の期限: {upcoming}、データなし: {noData}。",
  "This folder is empty. Offing looks for manifests, lockfiles, and CI workflows.":
    "このフォルダは空です。Offing はマニフェスト、ロックファイル、CI ワークフローを探します。",
  "Try the demo: {url}": "デモを試す: {url}",
  "Git history is not available; Offing scanned the files on disk.":
    "Git の履歴がないため、Offing はディスク上のファイルをスキャンしました。",
  "Next: offing init --agents (add agent guard instructions)":
    "次の手順: offing init --agents（エージェント向けガード指示を追加）",
  "Usage: offing [--as-of <YYYY-MM-DD>] [--json]": "使い方: offing [--as-of <YYYY-MM-DD>] [--json]",
  "--as-of must be a date (YYYY-MM-DD).": "--as-of は日付（YYYY-MM-DD）である必要があります。",
  "There is nothing for Autopilot to fix.": "Autopilot が修正できる項目はありません。",
  "Autopilot can fix {count}; run offing autopilot . --dry-run --wave 0 to preview.":
    "Autopilot は {count} 件を修正できます。offing autopilot . --dry-run --wave 0 でプレビューしてください。",
  "Policy rule {rule} failed for {path} ({id}).": "ポリシールール {rule} が {path} で不合格です（{id}）。",
  "Predicted date {date} ({confidence} confidence).": "予測日 {date}（確度 {confidence}）。",
  "Exception expired on {date}: {reason}.": "例外は {date} に期限切れになりました: {reason}。",
  today: "今日",
  "1 day ago": "1 日前",
  "{count} days ago": "{count} 日前",
  stale: "古いデータ",
  "Data: {source} {version}, evidence reviewed through {date}": "データ: {source} {version}、根拠の確認は {date} まで",
  none: "なし",
  "{paths}, ... and {count} more": "{paths}、ほか {count} 件",
  "No lifecycle risks found.": "ライフサイクル上のリスクは見つかりませんでした。",
  "Ecosystems detected: {list}": "検出したエコシステム: {list}",
  "Files read: {list}": "読み取ったファイル: {list}",
  "Data version: {version}": "データバージョン: {version}",
  "Unsupported files: {list}": "未対応のファイル: {list}",
  "Coverage is partial: only the first {count} entries were checked.":
    "確認は一部のみです: 最初の {count} 件だけを調べました。",
  "Next: run `offing scan --demo` to see what a finding looks like.":
    "次の手順: `offing scan --demo` を実行して検出結果の例を確認してください。",
  "Next: after a scan reports findings, run `offing explain <finding-id>` for details.":
    "次の手順: スキャンで検出結果が出たら `offing explain <finding-id>` で詳細を確認してください。",
  "No lifecycle risks found. Offing checked this repository and it looks healthy.":
    "ライフサイクル上のリスクは見つかりませんでした。このリポジトリは健全です。",
  "Next: run `offing init --personal` to check every repository before you push.":
    "次の手順: `offing init --personal` を実行すると、プッシュ前にすべてのリポジトリを検査できます。",
  "Found 1 lifecycle risk. The most urgent:": "ライフサイクル上のリスクが 1 件見つかりました。最も緊急なもの:",
  "Found {count} lifecycle risks. The most urgent:":
    "ライフサイクル上のリスクが {count} 件見つかりました。最も緊急なもの:",
  "…and {count} more below.": "…ほか {count} 件は下に表示します。",
  "Impact: {level} ({usages} usages across {files} files)": "影響: {level}（{files} ファイルで {usages} 箇所使用）",
  "found in {packages}": "{packages} で検出",
  "Affected packages: {count}": "影響を受けるパッケージ: {count}",
  "Package {name} ({count})": "パッケージ {name}（{count}）",
  "Confidence: {value}": "確度: {value}",
  "Path: {value}": "依存経路: {value}",
  "Replacement: {value}": "置き換え先: {value}",
  "Deadline: {value}": "期限: {value}",
  "Advisories: {value}": "アドバイザリ: {value}",
  "Usage: {value}": "使用箇所: {value}",
  "Source: {url}": "出典: {url}",
  "Repository: {path}": "リポジトリ: {path}",
  "Image: {target}": "イメージ: {target}",
  Runtime: "ランタイム",
  "Components checked: {count} ({unknown} without lifecycle data; use JSON for details)":
    "確認したコンポーネント: {count}（ライフサイクルデータなし {unknown} 件。詳細は JSON を参照）",
  "Use --show-all to list them.": "--show-all で一覧表示できます。",
  "Findings: {count}": "検出結果: {count}",
  "Unclassified: 1 pinned reference (use JSON output for details)":
    "未分類: 固定された参照 1 件（詳細は JSON 出力を参照）",
  "Unclassified: {count} pinned references (use JSON output for details)":
    "未分類: 固定された参照 {count} 件（詳細は JSON 出力を参照）",
  "{count} expiring": "期限切れ間近 {count} 件",
  "{count} expiring within {days} days": "{days} 日以内に期限切れ {count} 件",
  "Baseline: 1 finding suppressed, {expiring}, {expired} expired.":
    "ベースライン: 検出結果 1 件を抑制、{expiring}、期限切れ {expired} 件。",
  "Baseline: {count} findings suppressed, {expiring}, {expired} expired.":
    "ベースライン: 検出結果 {count} 件を抑制、{expiring}、期限切れ {expired} 件。",
  "Offing scan": "Offing スキャン",
  "Only: {list}": "対象のみ: {list}",
  "Excluded: {list}": "除外: {list}",
  "No lifecycle findings for the observed image components.":
    "確認できたイメージコンポーネントにライフサイクル上の検出結果はありません。",
  "Note: {text}": "注: {text}",
  "Offing check": "Offing チェック",
  "Status: {value}": "状態: {value}",
  'Warning: The lifecycle data is {days} days old (stale after 30), so this answer may miss recent changes. Run "offing data update".':
    '警告: ライフサイクルデータは {days} 日前のものです（30 日を超えると古い扱い）。最近の変更が反映されていない可能性があります。"offing data update" を実行してください。',
  "Event: {value}": "イベント: {value}",
  "Affected versions: {value}": "影響を受けるバージョン: {value}",
  "ID: {value}": "ID: {value}",
  "Rule: {value}": "ルール: {value}",
  "Location: {value}": "場所: {value}",
  "Affected usages:": "影響を受ける使用箇所:",
  "Sources:": "出典:",
};
