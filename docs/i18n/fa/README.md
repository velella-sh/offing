---
title: Offing
description: اسکنر محلی‌محور پایان پشتیبانی و منسوخ‌شدن برای مخزن شما.
source_sha256: 353cb144550cac4db9adbce21757b6b28cbc9857a8ce316d005a803fdec6b016
---

<p align="center"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/velella-sh/offing/main/.github/assets/mark-night.svg"><img src="https://raw.githubusercontent.com/velella-sh/offing/main/.github/assets/mark-day.svg" width="96" height="96" alt="Offing"></picture></p>
<h1 align="center">Offing</h1>
<p align="center"><strong>ببینید چه چیزی در راه است. پیش از رسیدنش آن را درست کنید.</strong><br>اسکنر محلی‌محور پایان پشتیبانی و منسوخ‌شدن برای مخزن شما.</p>

<p align="center"><a href="https://github.com/velella-sh/offing/actions/workflows/ci.yml"><img alt="CI" src="https://img.shields.io/github/actions/workflow/status/velella-sh/offing/ci.yml?branch=main&label=CI&logo=github&logoColor=white&labelColor=1F1F28&color=6A5590&style=flat"></a>
  <a href="https://github.com/velella-sh/offing/actions/workflows/ci.yml"><img alt="پوشش تست" src="https://img.shields.io/endpoint?url=https%3A%2F%2Fraw.githubusercontent.com%2Fvelella-sh%2Foffing%2Fbadges%2Fcoverage.json&labelColor=1F1F28&style=flat"></a>
  <a href="https://www.npmjs.com/package/@velella/offing"><img alt="npm" src="https://img.shields.io/npm/v/@velella/offing?logo=npm&logoColor=white&labelColor=1F1F28&color=6A5590&style=flat"></a>
  <a href="https://github.com/velella-sh/offing/blob/main/LICENSE"><img alt="مجوز: Apache-2.0" src="https://img.shields.io/github/license/velella-sh/offing?labelColor=1F1F28&color=6A5590&style=flat"></a>
  <!-- <a href="https://github.com/velella-sh/offing/actions/workflows/ci.yml"><img alt="Offing" src="https://raw.githubusercontent.com/velella-sh/offing/badges/offing-badge.svg"></a> -->
  <a href="https://securityscorecards.dev/viewer/?uri=github.com/velella-sh/offing"><img alt="OpenSSF Scorecard" src="https://img.shields.io/ossf-scorecard/github.com/velella-sh/offing?label=openssf%20scorecard&labelColor=1F1F28&color=6A5590&style=flat"></a>
  <a href="https://github.com/velella-sh/ebb"><img alt="داده‌های EOL از Ebb" src="https://raw.githubusercontent.com/velella-sh/offing/main/brand/badges/eol-data-by-ebb.svg"></a>
  <!-- <a href="https://skills.sh/velella-sh/offing/offing"><img alt="skills.sh" src="https://skills.sh/b/velella-sh/offing"></a></p> -->

**سه کار:** آنچه رو به پایان است را پیدا کنید، درستش کنید، و جلوی منسوخ‌های تازه را بگیرید.

| کار | اجرا |
| --- | --- |
| پیدا کردن آنچه به پایان پشتیبانی می‌رسد | `npx @velella/offing scan .` |
| پیش‌نمایش اصلاح، بدون نوشتن چیزی | `npx @velella/offing fix . --dry-run` |
| متوقف کردن بستهٔ منسوخ پیش از نصب | `npx @velella/offing guard npm install <package>` |

<p align="center"><img src="https://raw.githubusercontent.com/velella-sh/offing/main/docs/assets/demos/hero.gif" width="900" alt="ضبط ترمینال: npx @velella/offing scan . بستهٔ منسوخ request و یک بازهٔ Node.js به پایان عمر رسیده را با فایل، خط، جایگزین و منابع گزارش می‌کند، سپس offing fix . --dry-run پیش‌نمایش پچ را نشان می‌دهد"></p>

<p align="center"><a href="https://github.com/velella-sh/offing#readme">English</a> · <a href="https://velella.sh/offing/i18n/zh/">中文</a> · <a href="https://velella.sh/offing/i18n/ja/">日本語</a> · <a href="https://velella.sh/offing/i18n/es/">Español</a> · <a href="https://velella.sh/offing/i18n/pt/">Português</a> · <a href="https://velella.sh/offing/i18n/fa/">فارسی</a></p>

**اسکنرهای آسیب‌پذیری می‌گویند امروز چه چیزی قابل بهره‌برداری است. Offing می‌گوید چه چیزی قرار است بعداً از کار بیفتد.**

برای رانتایم‌ها، بسته‌ها و GitHub Actions تاریخ پایان عمر و اطلاعیهٔ منسوخ‌شدن اعلام می‌شود. کسی آن اطلاعیه‌ها را نمی‌خواند، پس اولین نشانه، قرمز شدن اجرای CI در روز مهلت است. Offing مخزن شما را می‌خواند، همهٔ وابستگی‌های دارای مهلت را پیدا می‌کند و دقیقاً به فایل و خط، همراه با تاریخ، منبع و جایگزین اشاره می‌کند.

- **محلی‌محور.** checkout شما را اسکن می‌کند. کدتان از ماشین شما بیرون نمی‌رود.
- **شواهد، نه حدس.** هر یافته منبعش را ذکر می‌کند و می‌گوید تطبیق چقدر قطعی است.
- **برای ایجنت‌ها هم ساخته شده.** ایجنت کدنویس می‌تواند بسته را پیش از افزودن بررسی کند، تا در همان سالی که <bdi>`request`</bdi> کنار رفت دیگر آن را پیشنهاد ندهد.

## همین حالا امتحان کنید

به Node.js نسخهٔ ۲۲ یا جدیدتر و یک checkout از Git نیاز دارد. بدون نصب، بدون حساب کاربری، بدون پیکربندی.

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

سپس بدون نوشتن هیچ چیزی پیش‌نمایش اصلاح را ببینید: <bdi>`npx --yes @velella/offing fix . --dry-run`</bdi>. نمای تقویمی می‌خواهید؟ <bdi>`npx --yes @velella/offing forecast .`</bdi> آنچه در دوازده ماه آینده پایان می‌یابد را ماه به ماه فهرست می‌کند.

## کجا به کار می‌آید

| می‌خواهید | اجرا کنید |
| --- | --- |
| ببینید چه چیزی در این مخزن رو به پایان است | <bdi>`npx @velella/offing scan .`</bdi> |
| ببینید چه چیزی در دوازده ماه آینده پایان می‌یابد | <bdi>`npx @velella/offing forecast .`</bdi> |
| یک وابستگی را پیش از افزودن بررسی کنید | <bdi>`npx @velella/ebb check pkg:npm/request@2.88.2`</bdi> |
| جلوی push شدن کد منسوخ را بگیرید | <bdi>`npx @velella/offing init --hooks --dry-run`</bdi> پیش‌نمایش هوک Git را نشان می‌دهد |
| هر pull request را کنترل کنید | [GitHub Action](https://velella.sh/offing/GITHUB_ACTION/) در ادامه |
| ایجنت کدنویس خود را از خطا دور نگه دارید | <bdi>`npx skills add velella-sh/offing`</bdi> ([Agent Skill](https://velella.sh/offing/AGENT_SKILLS/)) یا [سرور MCP محلی](https://velella.sh/offing/MCP/) (همچنین [<bdi>`llms.txt`</bdi>](https://velella.sh/offing/llms.txt)) |

آن را به CI اضافه کنید:

```yaml
- uses: actions/checkout@v7
- uses: velella-sh/offing@v0.1.5
```

یک بار روی pull request کامنت می‌گذارد و با هر push همان کامنت را به‌روز می‌کند.

## چه چیزهایی را می‌خواند

Node.js و npm، Python، Go، Rust، GitHub Actions و موارد دیگر. برای دیدن همهٔ فایل‌هایی که می‌خواند و آنچه گزارش می‌کند [اکوسیستم‌ها](https://velella.sh/offing/ECOSYSTEMS/) را ببینید و برای عمق پوشش هر کدام [ماتریس سازگاری](https://velella.sh/offing/COMPATIBILITY/#ecosystem-coverage) را.

دادهٔ چرخهٔ عمر از [Ebb](https://github.com/velella-sh/ebb)، یک مجموعه‌دادهٔ باز، می‌آید و امضاشده و نسخه‌بندی‌شده است تا اسکن تکرارپذیر باشد. این انتشار نسخهٔ دادهٔ <bdi>`0.3.1`</bdi> از Ebb را همراه دارد ([یادداشت‌های انتشار](https://github.com/velella-sh/ebb/releases/tag/v0.3.1)).

## دموها

از CLI منتشرشده ضبط شده‌اند. ضبط‌های ایجنت و بات بازپخش‌اند: هیچ مدل یا میزبان ایجنتی در حال اجرا نیست.

<details>
<summary>محافظت از نصب بسته</summary>

<img src="https://raw.githubusercontent.com/velella-sh/offing/main/docs/demos/guard.gif" width="900" alt="ضبط ترمینال: offing guard از نصب بستهٔ منسوخ request خودداری می‌کند و جایگزین را نام می‌برد">

</details>

<details>
<summary>پیش‌بینی برای Fleet مخازن</summary>

<img src="https://raw.githubusercontent.com/velella-sh/offing/main/docs/demos/fleet.gif" width="900" alt="ضبط ترمینال: offing forecast یک ضبط ذخیره‌شدهٔ Fleet از ۲۰ مخزن را می‌خواند و مهلت‌های Node.js 18 را بر اساس مالک گروه‌بندی می‌کند">

</details>

<details>
<summary>یافتن انحراف رانتایم</summary>

[در برابر محیط production](../../DRIFT.md#production-drift): <bdi>`offing drift . --inventory lambda.json`</bdi>

<img src="https://raw.githubusercontent.com/velella-sh/offing/main/docs/demos/drift.gif" width="900" alt="ضبط ترمینال: offing drift همهٔ پین‌های Node.js و Python یک مخزن را فهرست می‌کند و نشان می‌دهد که نسخه‌های 18 و 22 را انتخاب می‌کنند">

</details>

<details>
<summary>ردیابی تبار ایمیج کانتینر</summary>

<img src="https://raw.githubusercontent.com/velella-sh/offing/main/docs/demos/lineage.gif" width="900" alt="ضبط ترمینال: offing lineage پایهٔ هر ایمیج کانتینر را ردیابی می‌کند و موارد به پایان عمر رسیده را علامت می‌زند">

</details>

<details>
<summary>نجات workflowهای GitHub Actions</summary>

<img src="https://raw.githubusercontent.com/velella-sh/offing/main/docs/demos/actions-rescue.gif" width="900" alt="ضبط ترمینال: offing fix --actions --dry-run پیش‌نمایش نسخه‌های جدید اکشن، ایمیج job جدید و جایگزین set-output را نشان می‌دهد">

</details>

<details>
<summary>بات مهاجرت هفتگی (بازپخش ضبط‌شده)</summary>

<img src="https://raw.githubusercontent.com/velella-sh/offing/main/docs/demos/eol-bot.gif" width="900" alt="ضبط ترمینال: یک بازپخش ضبط‌شدهٔ autopilot پروژهٔ نمونه‌ای را مهاجرت می‌دهد و تست‌هایش را اجرا می‌کند، بدون مدل">

</details>

<details>
<summary>داشبورد سازمان</summary>

<img src="https://raw.githubusercontent.com/velella-sh/offing/main/docs/demos/org-dashboard.gif" width="900" alt="ضبط ترمینال: offing org-dashboard دادهٔ داشبورد را از یک ضبط نمونهٔ Fleet خروجی می‌گیرد">

</details>

<details>
<summary>ارتقا در صورت درخواست</summary>

<img src="https://raw.githubusercontent.com/velella-sh/offing/main/docs/demos/upgrade-on-demand.gif" width="900" alt="ضبط ترمینال: offing upgrade nodejs 24 --dry-run پیش‌نمایش پین‌های نسخهٔ تغییریافته را نشان می‌دهد">

</details>

<details>
<summary>بازپخش هوک ایجنت برای Claude Code</summary>

<img src="https://raw.githubusercontent.com/velella-sh/offing/main/docs/demos/agents-fresh-claude-code.gif" width="900" alt="ضبط ترمینال: یک payload بازپخش‌شدهٔ هوک Claude Code بستهٔ jade را گزارش می‌کند و دستور اصلاح برمی‌گرداند">

</details>

<details>
<summary>بازپخش هوک ایجنت برای Codex</summary>

<img src="https://raw.githubusercontent.com/velella-sh/offing/main/docs/demos/agents-fresh-codex.gif" width="900" alt="ضبط ترمینال: یک payload بازپخش‌شدهٔ هوک Codex بستهٔ jade را گزارش می‌کند و دستور اصلاح برمی‌گرداند">

</details>

<details>
<summary>بازپخش هوک ایجنت برای Cursor</summary>

<img src="https://raw.githubusercontent.com/velella-sh/offing/main/docs/demos/agents-fresh-cursor.gif" width="900" alt="ضبط ترمینال: یک payload بازپخش‌شدهٔ هوک Cursor بستهٔ jade را گزارش می‌کند و دستور اصلاح برمی‌گرداند">

</details>

## واقعاً کار می‌کند؟

- [Offing ۵۰ مخزن از ۶۰ مخزن پین‌شده را اندازه‌گیری کرد و اعتبارسنجی workflow در هر ۴۵ مورد اصلاح‌گر GitHub Actions سبز ماند.](https://velella.sh/offing/fix-evals/) [گزارش خام اجرا](https://github.com/velella-sh/offing/blob/main/benchmarks/fix-evals/results/2026-11-28/report.json).
- [مطالعهٔ State of EOL 2027 تعداد 1,000 از 1,000 مخزن عمومی پین‌شدهٔ GitHub را تحلیل کرد و در 383 مورد از 1,000 اسکن موفق دست‌کم یک رانتایم پس از پایان عمر یافت.](https://velella.sh/offing/reports/state-of-eol-2027/#lifecycle-findings)

تفاوتش با ابزارهایی که همین حالا اجرا می‌کنید: [Renovate](https://velella.sh/offing/compare/renovate/)، [Dependabot](https://velella.sh/offing/compare/dependabot/)، [endoflife.date](https://velella.sh/offing/compare/endoflife-date/)، [HeroDevs](https://velella.sh/offing/compare/herodevs/) و [xeol](https://velella.sh/offing/compare/xeol/). اندازه‌گیری‌ها در [مرور مقایسه‌ها](https://velella.sh/offing/compare/) آمده است.

## بیشتر بدانید

- [شروع سریع](https://velella.sh/offing/i18n/fa/QUICKSTART/): اولین اسکن، baselineها و به‌کارگیری Offing روی مخزنی که از قبل یافته دارد.
- [دموها](https://velella.sh/offing/DEMO/): ضبط‌هایی از محافظ وابستگی، پیش‌نمایش اصلاح، baselineها و پیش‌بینی‌ها.
- [راهنمای استفاده](https://velella.sh/offing/USAGE/) و [مرجع CLI](https://velella.sh/offing/CLI/).
- [Autopilot](https://velella.sh/offing/launch/let-autopilot-do-the-upgrade/)، [Fleet](https://velella.sh/offing/FLEET/) و [Campaigns](https://velella.sh/offing/CAMPAIGNS/) برای ارتقا در مخازن متعدد.
- [نقشهٔ راه](https://velella.sh/offing/ROADMAP/)، [معماری](https://velella.sh/offing/ARCHITECTURE/) و [اعتبارسنجی](https://velella.sh/offing/VALIDATION/).

اگر Offing چیزی را پیش از شکستن بیلدتان گرفت، یک ستاره به دیگران کمک می‌کند آن را پیدا کنند. [سؤال‌ها و issueها](https://github.com/velella-sh/offing/issues) · [امنیت](https://github.com/velella-sh/offing/blob/main/SECURITY.md) · [مشارکت](https://github.com/velella-sh/offing/blob/main/CONTRIBUTING.md)

## مجوز و برند

کد منبع Offing تحت مجوز [Apache License 2.0](https://github.com/velella-sh/offing/blob/main/LICENSE) است. دادهٔ چرخهٔ عمری که می‌خواند از [Ebb](https://github.com/velella-sh/ebb) (<bdi>`@velella/ebb`</bdi>) می‌آید: کد تحت [MIT License](https://github.com/velella-sh/ebb/blob/main/LICENSE)، مجموعه‌داده تحت [CC BY 4.0](https://github.com/velella-sh/ebb/blob/main/LICENSE-DATA) و ذکر منبع در [<bdi>`ATTRIBUTION.md`</bdi>](https://github.com/velella-sh/ebb/blob/main/ATTRIBUTION.md). نام، لوگو و فایل‌های Offing در [<bdi>`brand/`</bdi>](https://github.com/velella-sh/offing/tree/main/brand) دارایی‌های برند اختصاصی‌اند و [شرایط دارایی برند](https://github.com/velella-sh/offing/blob/main/brand/LICENSE.md) جداگانه شامل آن‌ها می‌شود.
