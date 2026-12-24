// Persian messages. The key is the English sentence; tests/i18n.test.ts keeps the keys complete.
export const fa: Readonly<Record<string, string>> = {
  "Unknown language for --lang: {value} (expected {list}).":
    "زبان ناشناخته برای --lang: {value} (مقدارهای مجاز: {list}).",
  "Unknown command: {name}": "دستور ناشناخته: {name}",
  "print README markup for the published badge": "نشانه‌گذاری README برای نشان منتشرشده را چاپ می‌کند",
  "print shields.io endpoint JSON for the current scan": "JSON نقطهٔ پایانی shields.io را برای اسکن فعلی چاپ می‌کند",
  "export recorded campaign progress": "پیشرفت ثبت‌شدهٔ کارزار را خروجی می‌گیرد",
  "preview a pinned migration": "پیش‌نمایش یک مهاجرت سنجاق‌شده",
  "read recorded campaign state": "وضعیت ثبت‌شدهٔ کارزار را می‌خواند",
  "replay approved checkouts": "checkoutهای تأییدشده را دوباره اجرا می‌کند",
  "check a snippet from stdin, with optional project evidence":
    "یک تکه‌کد را از stdin بررسی می‌کند، با شواهد اختیاری پروژه",
  "Missing package URL, for example pkg:npm/request@2.88.2.":
    "package URL داده نشده است، برای نمونه pkg:npm/request@2.88.2.",
  "Unknown severity for --fail-on: {value} (expected none, {list}).":
    "شدت ناشناخته برای --fail-on: {value} (مقدارهای مجاز: none، {list}).",
  "print a shell completion script": "اسکریپت تکمیل خودکار shell را چاپ می‌کند",
  "live countdown to each dated deadline": "شمارش معکوس زنده تا هر مهلت تاریخ‌دار",
  "print a dependabot.yml that groups updates for deprecated packages; does not write files":
    "یک dependabot.yml چاپ می‌کند که به‌روزرسانی بسته‌های منسوخ را گروه‌بندی می‌کند؛ فایلی نمی‌نویسد",
  "findings a change introduced or fixed; exit 1 only when it introduced some":
    "یافته‌هایی که یک تغییر اضافه یا رفع کرده؛ فقط اگر چیزی اضافه کرده باشد با کد 1 خارج می‌شود",
  "report every runtime version a repository states and whether they agree":
    "همهٔ نسخه‌های runtime اعلام‌شده در مخزن و سازگاری‌شان را گزارش می‌کند",
  "report runtime versions that disagree, per runtime; never writes a file":
    "نسخه‌های ناسازگار runtime را به تفکیک runtime گزارش می‌کند؛ هرگز فایلی نمی‌نویسد",
  "report runtime versions that disagree; --align prints a patch and writes nothing":
    "نسخه‌های ناسازگار runtime را گزارش می‌کند؛ --align یک patch چاپ می‌کند و چیزی نمی‌نویسد",
  "code version, running version and gap per service; repeat --inventory for each export":
    "نسخهٔ کد، نسخهٔ در حال اجرا و فاصلهٔ هر سرویس؛ برای هر خروجی --inventory را تکرار کنید",
  "CLE 1.0 snapshots, one JSON document per line and component; skipped rules reported on stderr":
    "snapshotهای CLE 1.0، برای هر مؤلفه یک سند JSON در یک خط؛ قواعد ردشده در stderr گزارش می‌شوند",
  "developer-portal catalog: severity counts, next end-of-life date, and report link per scanned path":
    "کاتالوگ درگاه توسعه‌دهندگان: شمار هر شدت، تاریخ پایان عمر بعدی و پیوند گزارش برای هر مسیر اسکن‌شده",
  "print patches for deterministic fixes; nothing is written": "patch اصلاح‌های قطعی را چاپ می‌کند؛ چیزی نوشته نمی‌شود",
  "apply the fixes on a local offing/fix branch and commit; never pushes":
    "اصلاح‌ها را روی شاخهٔ محلی offing/fix اعمال و commit می‌کند؛ هرگز push نمی‌کند",
  "play the fixes as a before-and-after view; nothing is written without --branch":
    "اصلاح‌ها را به صورت قبل و بعد نمایش می‌دهد؛ بدون --branch چیزی نوشته نمی‌شود",
  "also override transitive end-of-life npm packages; runs npm, pnpm or yarn and uses the network":
    "بسته‌های npm غیرمستقیمِ پایان‌عمررسیده را هم جایگزین می‌کند؛ npm، pnpm یا yarn را اجرا می‌کند و از شبکه استفاده می‌کند",
  "fix only the Kubernetes APIs removed by that cluster version":
    "فقط APIهای Kubernetes حذف‌شده در آن نسخهٔ خوشه را اصلاح می‌کند",
  "only GitHub Actions workflows: actions, workflow commands, job images":
    "فقط workflowهای GitHub Actions: اکشن‌ها، دستورهای workflow و imageهای job",
  "push the workflow fixes and open or update one pull request":
    "اصلاح‌های workflow را push می‌کند و یک pull request باز یا به‌روز می‌کند",
  "move every version pin to one LTS or supported line": "همهٔ نسخه‌های سنجاق‌شده را به یک خط LTS یا پشتیبانی‌شده می‌برد",
  "scan pinned repository inputs": "ورودی‌های سنجاق‌شدهٔ مخزن را اسکن می‌کند",
  "one workflow rescue pull request per repository": "برای هر مخزن یک pull request نجات workflow",
  "read public github/owner/repository@SHA pins across owners":
    "سنجاق‌های عمومی github/owner/repository@SHA را از چند مالک می‌خواند",
  "save private forecast evidence": "شواهد خصوصی پیش‌بینی را ذخیره می‌کند",
  "save private planning evidence": "شواهد خصوصی برنامه‌ریزی را ذخیره می‌کند",
  "what reaches end of life next, by horizon": "آنچه به‌زودی به پایان عمر می‌رسد، بر پایهٔ بازهٔ زمانی",
  "export the forecast as a calendar": "پیش‌بینی را به صورت تقویم خروجی می‌گیرد",
  "one-screen summary: the mark beside ecosystems, findings, deadlines, and data age":
    "خلاصهٔ یک‌صفحه‌ای: نشان در کنار اکوسیستم‌ها، یافته‌ها، مهلت‌ها و عمر داده",
  "read one Agent Guard v1 JSON request from stdin": "یک درخواست JSON از Agent Guard v1 را از stdin می‌خواند",
  "check the file an agent just wrote and answer in its hook protocol":
    "فایلی را که عامل تازه نوشته بررسی می‌کند و طبق پروتکل hook آن پاسخ می‌دهد",
  "supply cached lifecycle evidence at session start": "شواهد چرخهٔ عمرِ ذخیره‌شده را در آغاز نشست می‌دهد",
  "ask what to set up; apply the defaults for CI, the pre-push hook, and agents":
    "می‌پرسد چه چیزی تنظیم شود؛ پیش‌فرض‌های CI، hook پیش از push و عامل‌ها را اعمال می‌کند",
  "detect agent host and write matching config": "میزبان عامل را تشخیص می‌دهد و پیکربندی متناسب را می‌نویسد",
  "git pre-push hook; combine with --agents": "hook پیش از push در git؛ قابل ترکیب با --agents",
  "global config and pre-push hook for every repository": "پیکربندی سراسری و hook پیش از push برای همهٔ مخزن‌ها",
  "lifecycle of what a cloud or cluster export names; reads files only":
    "چرخهٔ عمر آنچه در خروجی ابر یا خوشه نام برده شده؛ فقط فایل می‌خواند",
  "trace container base images": "imageهای پایهٔ کانتینر را ردیابی می‌کند",
  "support status, end-of-life date, and evidence for a product": "وضعیت پشتیبانی، تاریخ پایان عمر و شواهد یک محصول",
  "create match/clean fixtures for a rule Ebb defines": "برای قاعده‌ای که Ebb تعریف کرده fixtureهای match/clean می‌سازد",
  "export an organization dashboard": "داشبورد سازمان را خروجی می‌گیرد",
  "migration waves from a scan; --wave prints one zero-based wave":
    "موج‌های مهاجرت از روی اسکن؛ --wave یک موج را (شمارش از صفر) چاپ می‌کند",
  "shell prompt segment such as ⏳2, read from the scan cache only":
    "تکه‌ای برای prompt مانند ⏳2، فقط از حافظهٔ نهان اسکن خوانده می‌شود",
  "what a change resolved, left, or introduced; never runs a command":
    "اینکه یک تغییر چه چیزی را رفع کرده، باقی گذاشته یا اضافه کرده؛ هرگز دستوری اجرا نمی‌کند",
  "print Renovate packageRules for replacements and runtime pins; does not edit config":
    "packageRules ابزار Renovate را برای جایگزین‌ها و سنجاق‌های runtime چاپ می‌کند؛ پیکربندی را تغییر نمی‌دهد",
  "merge saved scan reports by product and owner; reads files only":
    "گزارش‌های ذخیره‌شدهٔ اسکن را بر پایهٔ محصول و مالک ادغام می‌کند؛ فقط فایل می‌خواند",
  "check lifecycle rules for problems before CI does; exits 1 on any problem":
    "قواعد چرخهٔ عمر را پیش از CI بررسی می‌کند؛ با هر مشکلی با کد 1 خارج می‌شود",
  "run a rule against tests/fixtures/<id>/match and clean; exits 1 on a failed fixture":
    "یک قاعده را روی tests/fixtures/<id>/match و clean اجرا می‌کند؛ اگر fixture شکست بخورد با کد 1 خارج می‌شود",
  '--data-version needs a version, for example 2026.10.01, or "bundled".':
    '--data-version به یک نسخه نیاز دارد، برای نمونه 2026.10.01 یا "bundled".',
  "--kube-version needs a Kubernetes version such as 1.29.":
    "--kube-version به یک نسخهٔ Kubernetes مانند 1.29 نیاز دارد.",
  "Unknown selector: {list}. Use an ecosystem or a rule-id prefix (for example npm.package.request).":
    "انتخاب‌گر ناشناخته: {list}. از نام اکوسیستم یا پیشوند شناسهٔ قاعده استفاده کنید (برای نمونه npm.package.request).",
  "--all needs a directory of repositories and is only available for the scan command.":
    "--all به پوشه‌ای از مخزن‌ها نیاز دارد و فقط برای دستور scan در دسترس است.",
  "--all is not available with --demo.": "--all همراه --demo در دسترس نیست.",
  "--demo does not take a path argument.": "--demo آرگومان مسیر نمی‌پذیرد.",
  "--baseline and --write-status are not available with --demo.":
    "--baseline و --write-status همراه --demo در دسترس نیستند.",
  "--as-of (or --today) must be a date (YYYY-MM-DD).": "--as-of (یا --today) باید تاریخ باشد (YYYY-MM-DD).",
  "Missing finding ID.": "شناسهٔ یافته داده نشده است.",
  "--image-pull requires --image image:<ref>.": "--image-pull به --image image:<ref> نیاز دارد.",
  "Failing because a baseline suppression has expired (--on-expired fail).":
    "به دلیل انقضای یک سرکوب در خط مبنا ناموفق شد (--on-expired fail).",
  "--min-support-days must be a whole number of days (0 to 3650).":
    "--min-support-days باید شمار صحیح روز باشد (0 تا 3650).",
  "--today must be a date (YYYY-MM-DD), --baseline-warn-days a whole number from 0 to 365, and --on-expired one of {list}.":
    "--today باید تاریخ باشد (YYYY-MM-DD)، --baseline-warn-days عدد صحیح 0 تا 365 و --on-expired یکی از {list}.",
  "Finding not found: {id}": "یافته پیدا نشد: {id}",
  "print enriched CycloneDX or SPDX JSON; leaves the input unchanged":
    "JSON غنی‌شدهٔ CycloneDX یا SPDX را چاپ می‌کند؛ ورودی تغییر نمی‌کند",
  "scan an in-memory demo project that always has findings":
    "یک پروژهٔ نمایشی درون حافظه را اسکن می‌کند که همیشه یافته دارد",
  "scan as the world will look on a date; --today is an alias":
    "اسکن به گونه‌ای که وضعیت در یک تاریخ خواهد بود؛ --today نام دیگر آن است",
  "warn on lines whose support ends within n days": "دربارهٔ خط‌هایی که پشتیبانی‌شان تا n روز دیگر تمام می‌شود هشدار می‌دهد",
  "report only the Kubernetes APIs removed by that cluster version":
    "فقط APIهای Kubernetes حذف‌شده در آن نسخهٔ خوشه را گزارش می‌کند",
  "also list findings with no source usage": "یافته‌های بدون استفاده در کد را هم فهرست می‌کند",
  "browse findings and open them in $EDITOR; plain text when not a terminal":
    "مرور یافته‌ها و باز کردنشان در $EDITOR؛ بیرون از ترمینال متن ساده",
  "exit 1 when a finding is at or above the severity": "اگر یافته‌ای در آن شدت یا بالاتر باشد با کد 1 خارج می‌شود",
  "ignore paths or glob patterns during scan": "مسیرها یا الگوهای glob را هنگام اسکن نادیده می‌گیرد",
  "keep only matching findings; repeatable": "فقط یافته‌های منطبق را نگه می‌دارد؛ تکرارپذیر",
  "drop matching findings; repeatable": "یافته‌های منطبق را کنار می‌گذارد؛ تکرارپذیر",
  "bypass the scan cache and re-scan all files fresh":
    "حافظهٔ نهان اسکن را کنار می‌گذارد و همهٔ فایل‌ها را دوباره اسکن می‌کند",
  "several projects, per-project and combined counts": "چند پروژه، با شمارش هر پروژه و مجموع",
  "monorepo: report one workspace package": "monorepo: گزارش یک بستهٔ workspace",
  "group findings by CODEOWNERS owner; files with no owner are listed as unowned":
    "یافته‌ها را بر پایهٔ مالک CODEOWNERS گروه‌بندی می‌کند؛ فایل‌های بی‌مالک unowned فهرست می‌شوند",
  "scan a CycloneDX, SPDX or Syft JSON SBOM": "یک SBOM از نوع JSON در قالب CycloneDX، SPDX یا Syft را اسکن می‌کند",
  "fail when a supported deadline is within the lookahead": "اگر مهلت پشتیبانی در بازهٔ پیش‌نگری باشد ناموفق می‌شود",
  "block ended or upcoming deadlines": "مهلت‌های گذشته یا نزدیک را مسدود می‌کند",
  "apply an inherited fleet policy": "یک سیاست ناوگان به‌ارث‌رسیده را اعمال می‌کند",
  "scan a Linux container image": "یک image کانتینر لینوکس را اسکن می‌کند",
  "print a static SVG summary of findings, next end of life, and data age":
    "خلاصهٔ SVG ایستا از یافته‌ها، پایان عمر بعدی و عمر داده چاپ می‌کند",
  "month-by-month aging: files turn red as deadlines pass": "پیر شدن ماه به ماه: با گذشتن مهلت‌ها فایل‌ها سرخ می‌شوند",
  "dependencies whose declared support excludes the target runtime":
    "وابستگی‌هایی که پشتیبانی اعلامی‌شان runtime هدف را در بر نمی‌گیرد",
  "move a runtime, image or direct npm package to a version; --pr opens a pull request":
    "یک runtime، image یا بستهٔ مستقیم npm را به یک نسخه می‌برد؛ --pr یک pull request باز می‌کند",
  "check the installed release's files against its manifest and say what it cannot check offline":
    "فایل‌های نسخهٔ نصب‌شده را با مانیفست آن می‌سنجد و می‌گوید چه چیزی را آفلاین نمی‌توان بررسی کرد",
  "check a pull request receipt, the same as offing proof verify":
    "رسید pull request را بررسی می‌کند، همانند offing proof verify",
  "register a project for the digest": "یک پروژه را برای گزارش دوره‌ای ثبت می‌کند",
  "re-scan registered projects, print only what changed":
    "پروژه‌های ثبت‌شده را دوباره اسکن می‌کند و فقط تغییرها را چاپ می‌کند",
  "ranked risk board across watched projects, with trend arrows": "جدول رتبه‌بندی ریسک پروژه‌های زیر نظر، با پیکان روند",
  "year-in-review cards: fixed, introduced, net, oldest ended, top owners, next deadline":
    "کارت‌های مرور سال: رفع‌شده، اضافه‌شده، خالص، قدیمی‌ترین پایان‌یافته، مالکان برتر، مهلت بعدی",
  "Examples:": "نمونه‌ها:",
  "on unexpected failures, print the stack trace": "در خطاهای غیرمنتظره ردّ پشته را چاپ می‌کند",
  "language of messages; the default follows LANG": "زبان پیام‌ها؛ پیش‌فرض از LANG گرفته می‌شود",
  "Offing — local-first deprecation intelligence": "Offing — هوشمندی محلی‌محور برای منسوخ‌شدن‌ها",
  "Usage:": "روش استفاده:",
  "{low} to {high} hours, likely {likely}": "{low} تا {high} ساعت، به احتمال زیاد {likely}",
  "Effort: {range}": "برآورد کار: {range}",
  "because: {reasons}": "دلیل: {reasons}",
  "Next: {step}": "گام بعد: {step}",
  "Path does not exist: {path}": "مسیر وجود ندارد: {path}",
  "Pass an existing directory, or run the command from inside the repository.":
    "یک پوشهٔ موجود بدهید، یا دستور را از درون مخزن اجرا کنید.",
  "Not a directory: {path}": "پوشه نیست: {path}",
  "Pass a repository directory, not a file.": "پوشهٔ مخزن را بدهید، نه یک فایل.",
  "Cannot read path: {path}": "خواندن مسیر ممکن نیست: {path}",
  "Check permissions on that path, then retry.": "مجوزهای آن مسیر را بررسی کنید و دوباره تلاش کنید.",
  "Next: raise the limit with NODE_OPTIONS=--max-old-space-size=<megabytes>, or scan a smaller path.":
    "گام بعد: با NODE_OPTIONS=--max-old-space-size=<megabytes> سقف را بالا ببرید، یا مسیر کوچک‌تری را اسکن کنید.",
  "If this looks like a bug, open an issue with the stack trace above.":
    "اگر این یک اشکال به نظر می‌رسد، با ردّ پشتهٔ بالا یک issue باز کنید.",
  "Re-run with --debug to see the stack trace, then open an issue if it persists.":
    "با --debug دوباره اجرا کنید تا ردّ پشته را ببینید و اگر ادامه داشت issue باز کنید.",
  "Offing failed unexpectedly: {error}": "Offing به‌طور غیرمنتظره شکست خورد: {error}",
  "1 finding omitted: no source usage found (code_not_reachable).":
    "1 یافته نمایش داده نشد: استفاده‌ای در کد پیدا نشد (code_not_reachable).",
  "{count} findings omitted: no source usage found (code_not_reachable).":
    "{count} یافته نمایش داده نشد: استفاده‌ای در کد پیدا نشد (code_not_reachable).",
  "Weather: {value}": "هوا: {value}",
  "Forecast: {from} to {to}": "پیش‌بینی: {from} تا {to}",
  "Lifecycle findings: {findings}; upcoming deadlines: {upcoming}; no data: {noData}.":
    "یافته‌های چرخهٔ عمر: {findings}؛ مهلت‌های پیش رو: {upcoming}؛ بدون داده: {noData}.",
  "This folder is empty. Offing looks for manifests, lockfiles, and CI workflows.":
    "این پوشه خالی است. Offing به دنبال مانیفست‌ها، lockfileها و workflowهای CI می‌گردد.",
  "Try the demo: {url}": "نسخهٔ نمایشی را امتحان کنید: {url}",
  "Git history is not available; Offing scanned the files on disk.":
    "تاریخچهٔ Git در دسترس نیست؛ Offing فایل‌های روی دیسک را اسکن کرد.",
  "Next: offing init --agents (add agent guard instructions)":
    "گام بعد: offing init --agents (افزودن دستورهای محافظ برای عامل‌ها)",
  "Usage: offing [--as-of <YYYY-MM-DD>] [--json]": "روش استفاده: offing [--as-of <YYYY-MM-DD>] [--json]",
  "--as-of must be a date (YYYY-MM-DD).": "--as-of باید تاریخ باشد (YYYY-MM-DD).",
  "There is nothing for Autopilot to fix.": "چیزی برای اصلاح توسط Autopilot وجود ندارد.",
  "Autopilot can fix {count}; run offing autopilot . --dry-run --wave 0 to preview.":
    "Autopilot می‌تواند {count} مورد را اصلاح کند؛ برای پیش‌نمایش offing autopilot . --dry-run --wave 0 را اجرا کنید.",
  "Policy rule {rule} failed for {path} ({id}).": "{path} قاعدهٔ سیاست {rule} را رعایت نمی‌کند ({id}).",
  "Predicted date {date} ({confidence} confidence).": "تاریخ پیش‌بینی‌شده {date} (اطمینان {confidence}).",
  "Exception expired on {date}: {reason}.": "استثنا در {date} منقضی شد: {reason}.",
  today: "امروز",
  "1 day ago": "1 روز پیش",
  "{count} days ago": "{count} روز پیش",
  stale: "کهنه",
  "Data: {source} {version}, evidence reviewed through {date}": "داده: {source} {version}، شواهد تا {date} بازبینی شده",
  none: "هیچ",
  "{paths}, ... and {count} more": "{paths}، ... و {count} مورد دیگر",
  "No lifecycle risks found.": "هیچ ریسک چرخهٔ عمری پیدا نشد.",
  "Ecosystems detected: {list}": "اکوسیستم‌های شناسایی‌شده: {list}",
  "Files read: {list}": "فایل‌های خوانده‌شده: {list}",
  "Data version: {version}": "نسخهٔ داده: {version}",
  "Unsupported files: {list}": "فایل‌های پشتیبانی‌نشده: {list}",
  "Coverage is partial: only the first {count} entries were checked.": "پوشش ناقص است: فقط {count} مورد نخست بررسی شد.",
  "Next: run `offing scan --demo` to see what a finding looks like.":
    "گام بعد: `offing scan --demo` را اجرا کنید تا ببینید یک یافته چه شکلی است.",
  "Next: after a scan reports findings, run `offing explain <finding-id>` for details.":
    "گام بعد: وقتی اسکن یافته‌ای گزارش کرد، برای جزئیات `offing explain <finding-id>` را اجرا کنید.",
  "No lifecycle risks found. Offing checked this repository and it looks healthy.":
    "هیچ ریسک چرخهٔ عمری پیدا نشد. Offing این مخزن را بررسی کرد و سالم به نظر می‌رسد.",
  "Next: run `offing init --personal` to check every repository before you push.":
    "گام بعد: `offing init --personal` را اجرا کنید تا هر مخزن پیش از push بررسی شود.",
  "Found 1 lifecycle risk. The most urgent:": "1 ریسک چرخهٔ عمر پیدا شد. فوری‌ترین:",
  "Found {count} lifecycle risks. The most urgent:": "{count} ریسک چرخهٔ عمر پیدا شد. فوری‌ترین‌ها:",
  "…and {count} more below.": "…و {count} مورد دیگر در پایین.",
  "Impact: {level} ({usages} usages across {files} files)": "اثر: {level} ({usages} استفاده در {files} فایل)",
  "found in {packages}": "پیداشده در {packages}",
  "Affected packages: {count}": "بسته‌های متأثر: {count}",
  "Package {name} ({count})": "بستهٔ {name} ({count})",
  "Confidence: {value}": "اطمینان: {value}",
  "Path: {value}": "مسیر وابستگی: {value}",
  "Replacement: {value}": "جایگزین: {value}",
  "Deadline: {value}": "مهلت: {value}",
  "Advisories: {value}": "هشدارهای امنیتی: {value}",
  "Usage: {value}": "استفاده: {value}",
  "Source: {url}": "منبع: {url}",
  "Repository: {path}": "مخزن: {path}",
  "Image: {target}": "image: {target}",
  Runtime: "Runtime",
  "Components checked: {count} ({unknown} without lifecycle data; use JSON for details)":
    "مؤلفه‌های بررسی‌شده: {count} ({unknown} بدون دادهٔ چرخهٔ عمر؛ برای جزئیات از JSON استفاده کنید)",
  "Use --show-all to list them.": "برای فهرست کردنشان از --show-all استفاده کنید.",
  "Findings: {count}": "یافته‌ها: {count}",
  "Unclassified: 1 pinned reference (use JSON output for details)":
    "دسته‌بندی‌نشده: 1 ارجاع سنجاق‌شده (برای جزئیات خروجی JSON را ببینید)",
  "Unclassified: {count} pinned references (use JSON output for details)":
    "دسته‌بندی‌نشده: {count} ارجاع سنجاق‌شده (برای جزئیات خروجی JSON را ببینید)",
  "{count} expiring": "{count} در آستانهٔ انقضا",
  "{count} expiring within {days} days": "{count} مورد تا {days} روز دیگر منقضی می‌شود",
  "Baseline: 1 finding suppressed, {expiring}, {expired} expired.":
    "خط مبنا: 1 یافته سرکوب شده، {expiring}، {expired} منقضی‌شده.",
  "Baseline: {count} findings suppressed, {expiring}, {expired} expired.":
    "خط مبنا: {count} یافته سرکوب شده، {expiring}، {expired} منقضی‌شده.",
  "Offing scan": "اسکن Offing",
  "Only: {list}": "فقط: {list}",
  "Excluded: {list}": "کنارگذاشته: {list}",
  "No lifecycle findings for the observed image components.": "برای مؤلفه‌های دیده‌شدهٔ image یافتهٔ چرخهٔ عمری وجود ندارد.",
  "Note: {text}": "توجه: {text}",
  "Offing check": "بررسی Offing",
  "Status: {value}": "وضعیت: {value}",
  'Warning: The lifecycle data is {days} days old (stale after 30), so this answer may miss recent changes. Run "offing data update".':
    'هشدار: دادهٔ چرخهٔ عمر {days} روزه است (پس از 30 روز کهنه محسوب می‌شود)، بنابراین این پاسخ ممکن است تغییرهای اخیر را نداشته باشد. "offing data update" را اجرا کنید.',
  "Event: {value}": "رویداد: {value}",
  "Affected versions: {value}": "نسخه‌های متأثر: {value}",
  "ID: {value}": "شناسه: {value}",
  "Rule: {value}": "قاعده: {value}",
  "Location: {value}": "مکان: {value}",
  "Affected usages:": "استفاده‌های متأثر:",
  "Sources:": "منابع:",
};
