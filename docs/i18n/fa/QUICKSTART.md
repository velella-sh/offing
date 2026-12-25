---
title: "شروع سریع"
description: "پنج مرحلهٔ کپی و اجرا، از اولین اسکن تا baseline در CI. به Node.js نسخهٔ ۲۲ یا جدیدتر و یک مخزن برای اسکن نیاز دارید. همهٔ دستورها محلی اجرا می‌شوند و چیزی آپلود نمی‌شود."
source_sha256: 545aa7aca71dbe5aebecfbf502ae06272ca1e9a48abcd674ba0eef17fb59a8cc
---

# شروع سریع

پنج مرحلهٔ کپی و اجرا، از اولین اسکن تا baseline در CI. به Node.js نسخهٔ ۲۲ یا جدیدتر و یک مخزن برای اسکن نیاز دارید. همهٔ دستورها محلی اجرا می‌شوند و چیزی آپلود نمی‌شود.

> [!NOTE]
> اسکن‌ها محلی اجرا می‌شوند و چیزی آپلود نمی‌کنند. ممکن است <bdi>`npx`</bdi> پیش از شروع اسکن، Offing و وابستگی‌هایش را دانلود کند.

## ۱. اجرای Offing بدون پیکربندی

در پوشه‌ای که می‌خواهید اسکن شود، اجرا کنید:

```bash
npx --yes @velella/offing
```

به زیردستور نیازی نیست. Offing پوشهٔ جاری را اسکن می‌کند و مهم‌ترین یافته‌ها و مهلت‌های پیش روی چرخهٔ عمر را چاپ می‌کند. پس از نصب، فایل‌های مخزن مانند manifestها، lockfileها، workflowها و فایل‌های منبع، به‌همراه دادهٔ محلی چرخهٔ عمر Ebb را می‌خواند. اجرای اول هرگز سؤالی نمی‌پرسد، فایلی نمی‌نویسد و از شبکه استفاده نمی‌کند. اگر تاریخچهٔ Git در دسترس نباشد، باز هم فایل‌های روی دیسک را اسکن می‌کند. برای گزارش کامل با شناسهٔ یافته‌ها، جایگزین‌ها و شواهد، <bdi>`npx --yes @velella/offing scan .`</bdi> را اجرا کنید. برای پیش‌بینی ساختاریافته بدون راهنمای قدم بعدی از <bdi>`npx --yes @velella/offing --json`</bdi> استفاده کنید.

اگر موج اول Autopilot codemodهای آفلاین تأییدشده داشته باشد، پیش‌بینی با تعداد آن‌ها پایان می‌یابد. برای دیدن اینکه کدام یافته‌ها ویرایش قطعی در دسترس دارند، <bdi>`npx --yes @velella/offing autopilot . --dry-run --wave 0`</bdi> را اجرا کنید. پیش‌نمایش از فایل‌های فعلی استفاده می‌کند و نه پچی اعمال می‌کند و نه تستی اجرا می‌کند. اگر این موج اصلاح آفلاینی نداشته باشد، پیش‌بینی می‌گوید چیزی برای اصلاح توسط Autopilot وجود ندارد و دستور پیش‌نمایش را نشان نمی‌دهد.

اجرای بدون زیردستور به Offing نسخهٔ 0.1.2 یا جدیدتر نیاز دارد. برای امتحان آن پیش از انتشار از یک checkout از Offing استفاده کنید.

### امتحان دمو

از یک checkout از [Offing](https://github.com/velella-sh/offing) اجرا کنید:

```bash
npm ci
npm run example --silent -- demo --as-of 2026-10-25
```

اجراکنندهٔ نمونه، دمو را در یک پوشهٔ موقت کپی می‌کند و Offing را آنجا بدون زیردستور اجرا می‌کند. تاریخ ثابت خروجی را تکرارپذیر می‌کند:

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

### حجم دانلود بار اول

روی macOS arm64 با Node.js 22.23.1 و npm 10.9.8، نصب <bdi>`npx`</bdi> با کش خالی از بستهٔ منتشرشدهٔ <bdi>`@velella/offing@0.1.1`</bdi> در مجموع **5,208,351 بایت فشرده** (حدود 5.21 MB) در ۱۲ tarball بسته، شامل وابستگی‌ها، دانلود کرد. این عدد فرادادهٔ registry و سربار پروتکل را در بر نمی‌گیرد؛ اندازهٔ دقیق ممکن است با پلتفرم و نسخهٔ وابستگی‌ها فرق کند. برای اندازه‌گیری دوباره از checkout پروژهٔ Offing، <bdi>`npm run benchmark:first-run -- --npx-size`</bdi> را اجرا کنید.

### زمان تا اولین پیش‌بینی

یک اجرای آزمایشی انتشار روی runnerهای میزبانی‌شده، نسخهٔ نامزد <bdi>`velella-offing-0.1.1.tgz`</bdi> از کامیت <bdi>`b2597c58488f`</bdi> را روی snapshotهای پین‌شدهٔ Koa، Sample Project و Bubble Tea نصب کرد. هر یک از ۱۸ نمونه از یک کش تازهٔ npm استفاده کرد. نسخهٔ نامزد از یک tarball محلی آمده بود، پس بازهٔ دانلود tarball وابستگی‌های آن از registry را اندازه می‌گیرد. گزارش همچنین کل مرحلهٔ نصب npm را که شامل دانلودهاست و زمان از پایان نصب تا اولین پیش‌بینی را ثبت می‌کند. [شواهد زمان‌بندی نسخهٔ نامزد](https://github.com/velella-sh/offing/actions/runs/47486225925)

| runner میزبانی‌شده | Node.js 22.23.5 | Node.js 24.22.3 |
| --- | ---: | ---: |
| Linux x64 | 1.827–3.242 s | 2.473–3.047 s |
| macOS arm64 | 4.417–5.481 s | 4.145–5.283 s |
| Windows x64 | 6.079–7.797 s | 7.131–8.078 s |

هر ۱۸ نمونه در این اجرای آزمایشی در بودجهٔ 10 ثانیه‌ای ماندند. همین کنترل وقتی نمونه‌ای از بودجه بیرون بزند هم زمان‌ها را نگه می‌دارد، همان‌طور که در اجرای قبلی Windows روی Node.js 22 رخ داد. [شواهد زمان‌بندی قبلی](https://github.com/velella-sh/offing/actions/runs/46086052323)

بنچمارک هفتگی یک نسخهٔ منتشرشدهٔ دقیق را از npm نصب می‌کند، پس بازهٔ دانلود tarball آن خود Offing را هم پوشش می‌دهد. نسخهٔ منتشرشدهٔ <bdi>`@velella/offing@0.1.1`</bdi> روی پنج جفت runner نصب شد، اما اجرای بدون زیردستورش هیچ پیش‌بینی‌ای چاپ نکرد. job مربوط به Node.js 24 روی macOS لغو شد. بودجهٔ اولین پیش‌بینی برای نسخهٔ منتشرشده هنوز تأیید نشده است. [شواهد زمان‌بندی نسخهٔ منتشرشدهٔ 0.1.1](https://github.com/velella-sh/offing/actions/runs/46466927361) · [اجراهای هفتگی First minute](https://github.com/velella-sh/offing/actions/workflows/first-minute.yml)

## ۲. بررسی یک وابستگی پیش از افزودن

```bash
npx @velella/ebb check pkg:npm/request@2.88.2
```

پاسخ این پرسش را [Ebb](https://velella.sh/ebb/) می‌دهد: این دستور مشکل چرخهٔ عمر، جایگزین و شواهد را چاپ می‌کند. وقتی بسته منسوخ یا بدتر باشد (<bdi>`--fail-on`</bdi>) با کد <bdi>`1`</bdi> و در غیر این صورت با <bdi>`0`</bdi> خارج می‌شود. <bdi>`no-data`</bdi> یعنی Ebb قاعده‌ای برای این بسته ندارد، نه اینکه امن است.

## ۳. خواندن شواهد یک یافته

از اسکن کامل یک یافتهٔ پشتیبانی‌شده انتخاب کنید. برای مرور منبع و زمینهٔ مهاجرت آن، انجام یک ویرایش محلی و تأیید نتیجه پیش از راه‌اندازی CI، [تأیید یک ویرایش محلی](../../RECEIPTS.md#verify-one-local-edit) را دنبال کنید. این دستورالعمل از CLI نصب‌شده استفاده می‌کند و شواهدش را بیرون از checkout شما نگه می‌دارد. اگر اسکن هیچ یافتهٔ پشتیبانی‌شده‌ای ندارد که بتوانید به آن رسیدگی کنید، همین‌جا متوقف شوید.

## ۴. افزودن بررسی به CI

فایل <bdi>`.github/workflows/offing.yml`</bdi> را بسازید:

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

این اکشن pull request را annotate می‌کند، می‌تواند SARIF را در code scanning آپلود کند و با یافته‌ای در شدت انتخابی یا بالاتر job را fail می‌کند. برای ورودی‌ها، مجوزها و artifactها [راهنمای GitHub Action](../../GITHUB_ACTION.md) را ببینید.

## ۵. افزودن baseline

یافته‌هایی را که از قبل می‌شناسید بپذیرید و سپس فقط پس‌رفت‌های جدید را گزارش کنید:

```bash
npx @velella/offing baseline .
npx @velella/offing scan . --baseline .offing-baseline.json
```

<bdi>`.offing-baseline.json`</bdi> را کامیت کنید. اکشن با <bdi>`baseline: .offing-baseline.json`</bdi> همین فایل را می‌خواند.

## قدم بعدی

- [نصب Offing از همهٔ کانال‌ها](../../INSTALL.md)
- [استفاده با ایجنت](../../AGENT_SKILLS.md) از طریق Agent Skill یا [سرور MCP محلی](../../MCP.md)
- [قواعد چرخهٔ عمر](../../RULES.md) و [سیاست شواهد](../../../CONTRIBUTING.md#evidence-policy)
- [مشارکت](../../../CONTRIBUTING.md)
