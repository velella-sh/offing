---
title: "クイックスタート"
description: "最初のスキャンから CI のベースラインまで、コピー＆ペーストで進める 5 ステップ。Node.js 22 以降とスキャン対象のリポジトリが必要です。すべてのコマンドはローカルで実行され、何もアップロードされません。"
source_sha256: 545aa7aca71dbe5aebecfbf502ae06272ca1e9a48abcd674ba0eef17fb59a8cc
---

# クイックスタート

最初のスキャンから CI のベースラインまで、コピー＆ペーストで進める 5 ステップです。Node.js 22 以降とスキャン対象のリポジトリが必要です。すべてのコマンドはローカルで実行され、何もアップロードされません。

> [!NOTE]
> スキャンはローカルで実行され、何もアップロードしません。`npx` はスキャンの開始前に Offing とその依存関係をダウンロードする場合があります。

## 1. 設定なしで Offing を実行する

スキャンしたいディレクトリで次を実行します:

```bash
npx --yes @velella/offing
```

サブコマンドは不要です。Offing はカレントディレクトリをスキャンし、主な検出結果と今後のライフサイクル期限を表示します。インストール後は、マニフェスト、ロックファイル、ワークフロー、ソースファイルなどのリポジトリ内のファイルと、ローカルの Ebb ライフサイクルデータを読み取ります。初回の実行では、入力を求めることも、ファイルを書き込むことも、ネットワークを使うこともありません。Git の履歴が利用できない場合でも、ディスク上のファイルはスキャンします。検出 ID、代替手段、根拠を含む完全なレポートを表示するには、`npx --yes @velella/offing scan .` を実行してください。次の手順のヒントを含まない構造化された予測が必要な場合は、`npx --yes @velella/offing --json` を使います。

Autopilot の最初のウェーブに確認済みのオフライン codemod がある場合、予測の末尾にその件数が表示されます。`npx --yes @velella/offing autopilot . --dry-run --wave 0` を実行すると、決定的な編集を適用できる検出結果を確認できます。このプレビューは現在のファイルを使い、パッチの適用もテストの実行も行いません。ウェーブにオフライン修正がない場合、予測は Autopilot で修正できるものがないことを伝え、プレビューコマンドを省略します。

サブコマンドなしの実行には Offing 0.1.2 以降が必要です。リリース前に試すには、Offing のチェックアウトを使ってください。

### デモを試す

[Offing](https://github.com/velella-sh/offing) のチェックアウトで次を実行します:

```bash
npm ci
npm run example --silent -- demo --as-of 2026-10-25
```

サンプルランナーはデモを一時ディレクトリにコピーし、そこでサブコマンドなしで Offing を実行します。日付を固定しているため、出力は再現可能です:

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

### 初回ダウンロードのサイズ

macOS arm64、Node.js 22.23.1、npm 10.9.8 の環境で、キャッシュが空の状態から公開版 `@velella/offing@0.1.1` を `npx` でインストールすると、依存関係を含む 12 個のパッケージ tarball で **圧縮後 5,208,351 バイト**（約 5.21 MB）がダウンロードされました。これにはレジストリのメタデータとプロトコルのオーバーヘッドは含まれません。正確なサイズはプラットフォームや依存関係のバージョンによって異なる場合があります。Offing のチェックアウトから再計測するには、`npm run benchmark:first-run -- --npx-size` を実行してください。

### 最初の予測が出るまでの時間

ホストされた環境でのリリースのドライランでは、コミット `b2597c58488f` から作成した候補版 `velella-offing-0.1.1.tgz` をインストールし、固定した Koa、Sample Project、Bubble Tea のスナップショットに対して実行しました。18 回のサンプルはそれぞれ新しい npm キャッシュを使いました。候補版はローカルの tarball から取得したため、tarball のダウンロード時間はレジストリから取得する依存関係を計測しています。レポートには、ダウンロードを含む npm のインストール全体の時間と、インストール完了から最初の予測までの時間も記録されています。[候補版の計測記録](https://github.com/velella-sh/offing/actions/runs/47486225925)

| ホストランナー | Node.js 22.23.5 | Node.js 24.22.3 |
| --- | ---: | ---: |
| Linux x64 | 1.827–3.242 s | 2.473–3.047 s |
| macOS arm64 | 4.417–5.481 s | 4.145–5.283 s |
| Windows x64 | 6.079–7.797 s | 7.131–8.078 s |

このドライランでは、18 回のサンプルすべてが 10 秒の許容時間内に収まりました。同じゲートは、サンプルが許容時間を超えた場合も計測時間を保持します。以前の Windows の Node.js 22 での実行がその例です。[以前の計測記録](https://github.com/velella-sh/offing/actions/runs/46086052323)

週次ベンチマークは npm から正確なバージョンを指定して公開版をインストールするため、tarball のダウンロード時間には Offing 自体も含まれます。公開版の `@velella/offing@0.1.1` は 5 組のランナーでインストールされましたが、サブコマンドなしの実行では予測が出力されませんでした。macOS の Node.js 24 ジョブはキャンセルされました。公開版の最初の予測に関する許容時間は未検証のままです。[公開版 0.1.1 の計測記録](https://github.com/velella-sh/offing/actions/runs/46466927361) · [週次の First minute の実行](https://github.com/velella-sh/offing/actions/workflows/first-minute.yml)

## 2. 依存関係を追加する前に確認する

```bash
npx @velella/ebb check pkg:npm/request@2.88.2
```

これには [Ebb](https://velella.sh/ebb/) が答えます。このコマンドは、ライフサイクル上の問題、代替手段、根拠を表示します。パッケージが非推奨以上（`--fail-on`）の場合は `1`、それ以外は `0` で終了します。`no-data` は、そのパッケージに対するルールが Ebb にないという意味で、安全であるという意味ではありません。

## 3. 検出結果 1 件の根拠を読む

完全なスキャン結果から、対応対象の検出結果を 1 件選びます。CI を設定する前に、
出典と移行の背景を確認し、ローカルで編集して結果を検証するには、
[ローカルでの編集を 1 件検証する](../../RECEIPTS.md#verify-one-local-edit)の手順に従ってください。
この手順はインストール済みの CLI を使い、証跡をチェックアウトの外に保存します。
対処できる対応対象の検出結果がなければ、そこで終了してください。

## 4. チェックを CI に追加する

`.github/workflows/offing.yml` を作成します:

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

このアクションはプルリクエストに注釈を付け、SARIF をコードスキャンにアップロードでき、指定した重大度以上の検出結果があるとジョブを失敗させます。入力、権限、成果物については [GitHub Action ガイド](../../GITHUB_ACTION.md)を参照してください。

## 5. ベースラインを追加する

すでに把握している検出結果を受け入れ、以降は新しいリグレッションだけを報告するようにします:

```bash
npx @velella/offing baseline .
npx @velella/offing scan . --baseline .offing-baseline.json
```

`.offing-baseline.json` をコミットしてください。アクションは `baseline: .offing-baseline.json` で同じファイルを読み取ります。

## 次のステップ

- [各チャネルから Offing をインストールする](../../INSTALL.md)
- Agent Skill または[ローカル MCP サーバー](../../MCP.md)を通じて[エージェントと使う](../../AGENT_SKILLS.md)
- [ライフサイクルルール](../../RULES.md)と[根拠に関するポリシー](../../../CONTRIBUTING.md#evidence-policy)
- [コントリビュートする](../../../CONTRIBUTING.md)
