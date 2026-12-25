---
title: Offing
description: リポジトリ向けのローカルファーストなサポート終了・非推奨スキャナー。
source_sha256: 353cb144550cac4db9adbce21757b6b28cbc9857a8ce316d005a803fdec6b016
---

<p align="center"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/velella-sh/offing/main/.github/assets/mark-night.svg"><img src="https://raw.githubusercontent.com/velella-sh/offing/main/.github/assets/mark-day.svg" width="96" height="96" alt="Offing"></picture></p>
<h1 align="center">Offing</h1>
<p align="center"><strong>これから起こることを把握し、影響が出る前に直す。</strong><br>リポジトリ向けのローカルファーストなサポート終了・非推奨スキャナー。</p>

<p align="center"><a href="https://github.com/velella-sh/offing/actions/workflows/ci.yml"><img alt="CI" src="https://img.shields.io/github/actions/workflow/status/velella-sh/offing/ci.yml?branch=main&label=CI&logo=github&logoColor=white&labelColor=1F1F28&color=6A5590&style=flat"></a>
  <a href="https://github.com/velella-sh/offing/actions/workflows/ci.yml"><img alt="カバレッジ" src="https://img.shields.io/endpoint?url=https%3A%2F%2Fraw.githubusercontent.com%2Fvelella-sh%2Foffing%2Fbadges%2Fcoverage.json&labelColor=1F1F28&style=flat"></a>
  <a href="https://www.npmjs.com/package/@velella/offing"><img alt="npm" src="https://img.shields.io/npm/v/@velella/offing?logo=npm&logoColor=white&labelColor=1F1F28&color=6A5590&style=flat"></a>
  <a href="https://github.com/velella-sh/offing/blob/main/LICENSE"><img alt="ライセンス: Apache-2.0" src="https://img.shields.io/github/license/velella-sh/offing?labelColor=1F1F28&color=6A5590&style=flat"></a>
  <!-- <a href="https://github.com/velella-sh/offing/actions/workflows/ci.yml"><img alt="Offing" src="https://raw.githubusercontent.com/velella-sh/offing/badges/offing-badge.svg"></a> -->
  <a href="https://securityscorecards.dev/viewer/?uri=github.com/velella-sh/offing"><img alt="OpenSSF Scorecard" src="https://img.shields.io/ossf-scorecard/github.com/velella-sh/offing?label=openssf%20scorecard&labelColor=1F1F28&color=6A5590&style=flat"></a>
  <a href="https://github.com/velella-sh/ebb"><img alt="Ebb による EOL データ" src="https://raw.githubusercontent.com/velella-sh/offing/main/brand/badges/eol-data-by-ebb.svg"></a>
  <!-- <a href="https://skills.sh/velella-sh/offing/offing"><img alt="skills.sh" src="https://skills.sh/b/velella-sh/offing"></a></p> -->

**3 つの仕事:** 終了するものを見つけ、直し、新たな非推奨の混入を防ぎます。

| 仕事 | 実行 |
| --- | --- |
| サポート終了を迎えるものを見つける | `npx @velella/offing scan .` |
| 修正をプレビュー（何も書き込まない） | `npx @velella/offing fix . --dry-run` |
| 非推奨パッケージをインストール前に止める | `npx @velella/offing guard npm install <package>` |

<p align="center"><img src="https://raw.githubusercontent.com/velella-sh/offing/main/docs/assets/demos/hero.gif" width="900" alt="ターミナルの録画: npx @velella/offing scan . が非推奨の request パッケージとサポート終了した Node.js の範囲を、ファイル・行・代替手段・出典とともに報告し、続いて offing fix . --dry-run がパッチをプレビューする"></p>

<p align="center"><a href="https://github.com/velella-sh/offing#readme">English</a> · <a href="https://velella.sh/offing/i18n/zh/">中文</a> · <a href="https://velella.sh/offing/i18n/ja/">日本語</a> · <a href="https://velella.sh/offing/i18n/es/">Español</a> · <a href="https://velella.sh/offing/i18n/pt/">Português</a> · <a href="https://velella.sh/offing/i18n/fa/">فارسی</a></p>

**脆弱性スキャナーは、今日悪用できるものを教えてくれます。Offing は、次に動かなくなるものを教えます。**

ランタイム、パッケージ、GitHub Actions には、サポート終了日や非推奨の通知があります。そうした通知は誰も読まないため、最初の兆候は期限当日に赤くなる CI の実行です。Offing はリポジトリを読み取り、期限が迫っている依存関係をすべて見つけ出し、該当するファイルと行を、日付・出典・代替手段とともに示します。

- **ローカルファースト。** チェックアウトしたコードをスキャンします。コードがマシンの外に出ることはありません。
- **推測ではなく根拠。** すべての検出結果に出典と、一致の確度が示されます。
- **エージェントにも対応。** コーディングエージェントはパッケージを追加する前に確認できるので、提供が終了したその年に `request` を勧めてしまうことがなくなります。

## 今すぐ試す

Node.js 22 以降と Git のチェックアウトが必要です。インストール、アカウント、設定はいずれも不要です。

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

次に、何も書き込まずに修正をプレビューします: `npx --yes @velella/offing fix . --dry-run`。カレンダー形式で見たい場合は、`npx --yes @velella/offing forecast .` で今後 12 か月に終了するものを月ごとに一覧表示できます。

## 使いどころ

| やりたいこと | 実行するもの |
| --- | --- |
| このリポジトリで終了しようとしているものを確認する | `npx @velella/offing scan .` |
| 今後 12 か月に終了するものを確認する | `npx @velella/offing forecast .` |
| 依存関係を追加する前に 1 件だけ確認する | `npx @velella/ebb check pkg:npm/request@2.88.2` |
| 非推奨のコードがプッシュされる前に止める | `npx @velella/offing init --hooks --dry-run` で Git フックをプレビュー |
| すべてのプルリクエストをゲートする | 下記の [GitHub Action](https://velella.sh/offing/GITHUB_ACTION/) |
| コーディングエージェントに正しい情報を使わせる | `npx skills add velella-sh/offing`（[Agent Skill](https://velella.sh/offing/AGENT_SKILLS/)）または[ローカル MCP サーバー](https://velella.sh/offing/MCP/)（[`llms.txt`](https://velella.sh/offing/llms.txt) もあります） |

CI に追加するには:

```yaml
- uses: actions/checkout@v7
- uses: velella-sh/offing@v0.1.5
```

プルリクエストにコメントを 1 件投稿し、プッシュのたびにそのコメントを更新します。

## 読み取る対象

Node.js と npm、Python、Go、Rust、GitHub Actions などに対応しています。読み取るすべてのファイルと報告内容は [Ecosystems](https://velella.sh/offing/ECOSYSTEMS/) を、それぞれの対応の深さは[互換性マトリクス](https://velella.sh/offing/COMPATIBILITY/#ecosystem-coverage)を参照してください。

ライフサイクルデータはオープンなデータセットである [Ebb](https://github.com/velella-sh/ebb) から取得しています。署名とバージョン管理がされているため、スキャンは再現可能です。このリリースには Ebb データのバージョン `0.3.1` が同梱されています（[リリースノート](https://github.com/velella-sh/ebb/releases/tag/v0.3.1)）。

## デモ

公開済みの CLI から録画しています。エージェントとボットの録画はリプレイで、モデルもエージェントホストも動作していません。

<details>
<summary>パッケージのインストールをガードする</summary>

<img src="https://raw.githubusercontent.com/velella-sh/offing/main/docs/demos/guard.gif" width="900" alt="ターミナルの録画: offing guard が非推奨の request パッケージのインストールを拒否し、代替手段を示す">

</details>

<details>
<summary>Fleet のリポジトリ群を予測する</summary>

<img src="https://raw.githubusercontent.com/velella-sh/offing/main/docs/demos/fleet.gif" width="900" alt="ターミナルの録画: offing forecast が保存済みの 20 リポジトリの Fleet キャプチャを読み取り、Node.js 18 の期限をオーナーごとにまとめる">

</details>

<details>
<summary>ランタイムのずれを見つける</summary>

[本番環境との比較](../../DRIFT.md#production-drift): `offing drift . --inventory lambda.json`

<img src="https://raw.githubusercontent.com/velella-sh/offing/main/docs/demos/drift.gif" width="900" alt="ターミナルの録画: offing drift がリポジトリ内の Node.js と Python の固定バージョンをすべて一覧表示し、リリース 18 と 22 が選択されていることを示す">

</details>

<details>
<summary>コンテナイメージの系譜をたどる</summary>

<img src="https://raw.githubusercontent.com/velella-sh/offing/main/docs/demos/lineage.gif" width="900" alt="ターミナルの録画: offing lineage が各コンテナイメージのベースをたどり、サポート終了したものに印を付ける">

</details>

<details>
<summary>GitHub Actions ワークフローを救済する</summary>

<img src="https://raw.githubusercontent.com/velella-sh/offing/main/docs/demos/actions-rescue.gif" width="900" alt="ターミナルの録画: offing fix --actions --dry-run が新しいアクションのバージョン、新しいジョブイメージ、set-output の代替をプレビューする">

</details>

<details>
<summary>週次の移行ボット（録画のリプレイ）</summary>

<img src="https://raw.githubusercontent.com/velella-sh/offing/main/docs/demos/eol-bot.gif" width="900" alt="ターミナルの録画: 録画された autopilot のリプレイが、モデルなしでサンプルプロジェクトを移行してテストを実行する">

</details>

<details>
<summary>組織ダッシュボード</summary>

<img src="https://raw.githubusercontent.com/velella-sh/offing/main/docs/demos/org-dashboard.gif" width="900" alt="ターミナルの録画: offing org-dashboard がサンプルの Fleet 記録からダッシュボードデータをエクスポートする">

</details>

<details>
<summary>オンデマンドでアップグレードする</summary>

<img src="https://raw.githubusercontent.com/velella-sh/offing/main/docs/demos/upgrade-on-demand.gif" width="900" alt="ターミナルの録画: offing upgrade nodejs 24 --dry-run が変更されるバージョン固定をプレビューする">

</details>

<details>
<summary>Claude Code 向けエージェントフックのリプレイ</summary>

<img src="https://raw.githubusercontent.com/velella-sh/offing/main/docs/demos/agents-fresh-claude-code.gif" width="900" alt="ターミナルの録画: リプレイされた Claude Code のフックペイロードが jade を報告し、修正コマンドを返す">

</details>

<details>
<summary>Codex 向けエージェントフックのリプレイ</summary>

<img src="https://raw.githubusercontent.com/velella-sh/offing/main/docs/demos/agents-fresh-codex.gif" width="900" alt="ターミナルの録画: リプレイされた Codex のフックペイロードが jade を報告し、修正コマンドを返す">

</details>

<details>
<summary>Cursor 向けエージェントフックのリプレイ</summary>

<img src="https://raw.githubusercontent.com/velella-sh/offing/main/docs/demos/agents-fresh-cursor.gif" width="900" alt="ターミナルの録画: リプレイされた Cursor のフックペイロードが jade を報告し、修正コマンドを返す">

</details>

## 実際に効果はあるのか

- [Offing は固定した 60 件のリポジトリのうち 50 件を計測し、GitHub Actions の修正ケース 45 件すべてでワークフローの検証が成功のままでした。](https://velella.sh/offing/fix-evals/) [生の実行レポート](https://github.com/velella-sh/offing/blob/main/benchmarks/fix-evals/results/2026-11-28/report.json)。
- [State of EOL 2027 調査では、固定した公開 GitHub リポジトリ 1,000 件中 1,000 件を分析し、成功した 1,000 件のスキャンのうち 383 件で、サポート終了を過ぎたランタイムが少なくとも 1 つ見つかりました。](https://velella.sh/offing/reports/state-of-eol-2027/#lifecycle-findings)

すでに使っているツールとの違い: [Renovate](https://velella.sh/offing/compare/renovate/)、[Dependabot](https://velella.sh/offing/compare/dependabot/)、[endoflife.date](https://velella.sh/offing/compare/endoflife-date/)、[HeroDevs](https://velella.sh/offing/compare/herodevs/)、[xeol](https://velella.sh/offing/compare/xeol/)。計測結果は[比較の概要](https://velella.sh/offing/compare/)にあります。

## さらに詳しく

- [クイックスタート](https://velella.sh/offing/i18n/ja/QUICKSTART/): 最初のスキャン、ベースライン、すでに検出結果があるリポジトリへの Offing の導入。
- [デモ](https://velella.sh/offing/DEMO/): 依存関係のガード、修正のプレビュー、ベースライン、予測の録画。
- [利用ガイド](https://velella.sh/offing/USAGE/)と [CLI リファレンス](https://velella.sh/offing/CLI/)。
- 多数のリポジトリにまたがるアップグレード向けの [Autopilot](https://velella.sh/offing/launch/let-autopilot-do-the-upgrade/)、[Fleet](https://velella.sh/offing/FLEET/)、[Campaigns](https://velella.sh/offing/CAMPAIGNS/)。
- [ロードマップ](https://velella.sh/offing/ROADMAP/)、[アーキテクチャ](https://velella.sh/offing/ARCHITECTURE/)、[検証](https://velella.sh/offing/VALIDATION/)。

Offing がビルドを壊す前に何かを見つけてくれたら、スターを付けていただくとほかの人が見つけやすくなります。[質問と Issue](https://github.com/velella-sh/offing/issues) · [セキュリティ](https://github.com/velella-sh/offing/blob/main/SECURITY.md) · [コントリビューション](https://github.com/velella-sh/offing/blob/main/CONTRIBUTING.md)

## ライセンスとブランド

Offing のソースコードは [Apache License 2.0](https://github.com/velella-sh/offing/blob/main/LICENSE) の下でライセンスされています。読み取るライフサイクルデータは [Ebb](https://github.com/velella-sh/ebb)（`@velella/ebb`）に由来します。コードは [MIT License](https://github.com/velella-sh/ebb/blob/main/LICENSE)、データセットは [CC BY 4.0](https://github.com/velella-sh/ebb/blob/main/LICENSE-DATA)、帰属表示は [`ATTRIBUTION.md`](https://github.com/velella-sh/ebb/blob/main/ATTRIBUTION.md) にあります。Offing の名称、ロゴ、[`brand/`](https://github.com/velella-sh/offing/tree/main/brand) 内のファイルは独自のブランド資産であり、別途定める[ブランド資産の利用条件](https://github.com/velella-sh/offing/blob/main/brand/LICENSE.md)が適用されます。
