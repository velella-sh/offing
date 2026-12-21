---
title: "illuminate/notifications 8 upstream security support ended — dates, impact, migration"
description: "Laravel 8 upstream security support has ended for this package."
layout: doc
permalink: "/rules/php.framework.laravel.illuminate.notifications.8.support.html"
canonical_url: "https://velella.sh/offing/rules/php.framework.laravel.illuminate.notifications.8.support.html"
image: "/assets/og/php.framework.laravel.illuminate.notifications.8.support.svg"
review_date: "2026-12-20"
last_modified_at: "2026-12-20"
json_twin: "/rules/php.framework.laravel.illuminate.notifications.8.support.json"
---

# illuminate/notifications 8 upstream security support ended

**End of support** as of 2023-01-24. Source: [Laravel 8 security support table](https://raw.githubusercontent.com/laravel/docs/8.x/releases.md).

Check a version:

```bash
offing check pkg:composer/illuminate/notifications
```

Laravel 8 upstream security support has ended for this package.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of support |
| Severity | high |
| Ecosystem | `php` |
| Component | `pkg:composer/illuminate/notifications` |
| Affected versions | `vers:composer/>=8.0.0\|<9.0.0-0` |
| Date from the source | 2023-01-24 |
| Evidence last seen | 2026-12-20 |
| Reviewed | 2026-12-20 by ebb-gates@28, drafted by the `framework-laravel` importer |
| Review due | 2027-03-20 (90 days after the last review) |
| Rule ID | `php.framework.laravel.illuminate.notifications.8.support` |

## Sources

- [Laravel 8 security support table](https://raw.githubusercontent.com/laravel/docs/8.x/releases.md) (accessed 2026-12-20)
- [Laravel 8.83.0 Composer manifest](https://raw.githubusercontent.com/laravel/framework/v8.83.0/composer.json) (accessed 2026-12-20)

## Detected by

The `php` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Same ecosystem

- [Drupal core 8 end of life](php.drupal.end-of-life-8.html)
- [Drupal core 9 end of life](php.drupal.end-of-life-9.html)
- [illuminate/auth 8 upstream security support ended](php.framework.laravel.illuminate.auth.8.support.html)
- [illuminate/broadcasting 8 upstream security support ended](php.framework.laravel.illuminate.broadcasting.8.support.html)
- [illuminate/bus 8 upstream security support ended](php.framework.laravel.illuminate.bus.8.support.html)
- [illuminate/cache 8 upstream security support ended](php.framework.laravel.illuminate.cache.8.support.html)
- [illuminate/collections 8 upstream security support ended](php.framework.laravel.illuminate.collections.8.support.html)
- [illuminate/config 8 upstream security support ended](php.framework.laravel.illuminate.config.8.support.html)


## Data

This page is generated from [`registry/php.json`](https://github.com/velella-sh/offing/blob/main/registry/php.json), rule `php.framework.laravel.illuminate.notifications.8.support`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/php.framework.laravel.illuminate.notifications.8.support.html",
      "url": "https://velella.sh/offing/rules/php.framework.laravel.illuminate.notifications.8.support.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/php.framework.laravel.illuminate.notifications.8.support.html",
      "headline": "illuminate/notifications 8 upstream security support ended — dates, impact, migration",
      "description": "Laravel 8 upstream security support has ended for this package.",
      "inLanguage": "en",
      "dateModified": "2026-12-20",
      "keywords": [
        "end-of-support",
        "php",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "illuminate/notifications 8 upstream security support ended",
        "identifier": "pkg:composer/illuminate/notifications"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Laravel 8 security support table",
          "url": "https://raw.githubusercontent.com/laravel/docs/8.x/releases.md"
        },
        {
          "@type": "CreativeWork",
          "name": "Laravel 8.83.0 Composer manifest",
          "url": "https://raw.githubusercontent.com/laravel/framework/v8.83.0/composer.json"
        }
      ],
      "isBasedOn": "https://github.com/velella-sh/offing/blob/main/registry/php.json",
      "publisher": {
        "@type": "Organization",
        "name": "Offing",
        "url": "https://velella.sh/offing"
      }
    },
    {
      "@type": "FAQPage",
      "@id": "https://velella.sh/offing/rules/php.framework.laravel.illuminate.notifications.8.support.html#faq",
      "url": "https://velella.sh/offing/rules/php.framework.laravel.illuminate.notifications.8.support.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:composer/illuminate/notifications?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of support as of 2023-01-24. Affected versions: vers:composer/>=8.0.0|\u003c9.0.0-0. Source: Laravel 8 security support table (https://raw.githubusercontent.com/laravel/docs/8.x/releases.md)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:composer/illuminate/notifications?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:composer/illuminate/notifications."
          }
        }
      ]
    }
  ]
}
</script>
