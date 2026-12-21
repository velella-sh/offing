---
title: "Is Laravel end of life? — versions, dates, sources"
description: "Laravel has releases that are out of support. Laravel 11 is no longer supported as of 2026-03-12."
permalink: "/eol/composer-laravel-framework.html"
canonical_url: "https://velella.sh/offing/eol/composer-laravel-framework.html"
---

# Is Laravel end of life?

**Laravel has releases that are out of support.** Laravel 11 is no longer supported as of 2026-03-12. This page lists 6 reviewed lifecycle rules for `pkg:composer/laravel/framework`, with the status, date, and source for each.

Check a version:

```bash
offing check pkg:composer/laravel/framework
```

[All product answers](index.html)

| Rule | Status | Date | Affected versions | Sources |
| --- | --- | --- | --- | --- |
| [Laravel 11 is no longer supported](../rules/php.package.laravel.framework-11.end-of-support.html) | End of support | 2026-03-12 | `vers:composer/>=11.0.0\|<12.0.0` | [Laravel support policy](https://laravel.com/docs/releases#support-policy), [Laravel 12 upgrade guide](https://laravel.com/docs/12.x/upgrade), [Laravel 13 upgrade guide](https://laravel.com/docs/13.x/upgrade) |
| [Laravel 10 is no longer supported](../rules/php.package.laravel.framework-10.end-of-support.html) | End of support | 2025-02-04 | `vers:composer/>=10.0.0\|<11.0.0` | [Laravel support policy](https://laravel.com/docs/releases#support-policy), [Laravel 11 upgrade guide](https://laravel.com/docs/11.x/upgrade), [Laravel 12 upgrade guide](https://laravel.com/docs/12.x/upgrade), [Laravel 13 upgrade guide](https://laravel.com/docs/13.x/upgrade) |
| [laravel/framework 8 upstream security support ended](../rules/php.framework.laravel.laravel.framework.8.support.html) | End of support | 2023-01-24 | `vers:composer/>=8.0.0\|<9.0.0-0` | [Laravel 8 security support table](https://raw.githubusercontent.com/laravel/docs/8.x/releases.md), [Laravel 8.83.0 Composer manifest](https://raw.githubusercontent.com/laravel/framework/v8.83.0/composer.json) |
| [Laravel 12 bug-fix support ended](../rules/php.package.laravel.framework-12.end-of-active-support.html) | End of active support | 2026-08-13 | `vers:composer/>=12.0.0\|<13.0.0-0` | [Laravel support policy](https://laravel.com/docs/13.x/releases#support-policy) |
| [Laravel 13 security support ends](../rules/php.package.laravel.framework-13.end-of-support.html) | Scheduled end of life | 2028-03-17 | `vers:composer/>=13.0.0\|<14.0.0-0` | [Laravel support policy](https://laravel.com/docs/13.x/releases#support-policy) |
| [Laravel 12 security support ends](../rules/php.package.laravel.framework-12.end-of-support.html) | Scheduled end of life | 2027-02-24 | `vers:composer/>=12.0.0\|<13.0.0-0` | [Laravel support policy](https://laravel.com/docs/13.x/releases#support-policy) |

## Data

This page is generated from the lifecycle registry (`registry/`), not written by hand. Regenerate it with `npm run build:answer-pages`. Each row links to the rule page and the authoritative source for that version.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@type": "FAQPage",
  "@id": "https://velella.sh/offing/eol/composer-laravel-framework.html#faq",
  "url": "https://velella.sh/offing/eol/composer-laravel-framework.html",
  "mainEntity": [
    {
      "@type": "Question",
      "name": "Is Laravel end of life?",
      "acceptedAnswer": {
        "@type": "Answer",
        "text": "Laravel has releases that are out of support. Laravel 11 is no longer supported as of 2026-03-12. This page lists 6 reviewed lifecycle rules for pkg:composer/laravel/framework, with the status, date, and source for each."
      }
    },
    {
      "@type": "Question",
      "name": "How do I check Laravel?",
      "acceptedAnswer": {
        "@type": "Answer",
        "text": "Run offing check pkg:composer/laravel/framework."
      }
    },
    {
      "@type": "Question",
      "name": "Where do the Laravel dates come from?",
      "acceptedAnswer": {
        "@type": "Answer",
        "text": "Each row links to a reviewed Offing rule and the authoritative sources for that version. The page is generated from the lifecycle registry."
      }
    }
  ]
}
</script>
