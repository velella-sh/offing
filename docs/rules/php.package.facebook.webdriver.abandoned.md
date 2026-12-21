---
title: "facebook/webdriver is abandoned — dates, impact, migration"
description: "Packagist marks facebook/webdriver as abandoned, and the author suggests using php-webdriver/webdriver instead."
layout: doc
permalink: "/rules/php.package.facebook.webdriver.abandoned.html"
canonical_url: "https://velella.sh/offing/rules/php.package.facebook.webdriver.abandoned.html"
image: "/assets/og/php.package.facebook.webdriver.abandoned.svg"
review_date: "2026-12-19"
last_modified_at: "2026-12-19"
json_twin: "/rules/php.package.facebook.webdriver.abandoned.json"
---

# facebook/webdriver is abandoned

**Deprecated.** The source gives no day. Replacement: php-webdriver/webdriver. Source: [facebook/webdriver official Packagist package metadata](https://packagist.org/packages/facebook/webdriver.json).

Check a version:

```bash
offing check pkg:composer/facebook/webdriver
```

Packagist marks facebook/webdriver as abandoned, and the author suggests using php-webdriver/webdriver instead.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | high |
| Ecosystem | `php` |
| Component | `pkg:composer/facebook/webdriver` |
| Affected versions | `vers:composer/*` |
| Date from the source | The source gives no day |
| Replacement | php-webdriver/webdriver |
| Evidence last seen | 2026-12-06 |
| Reviewed | 2026-12-19 by ebb-gates@23, drafted by the `php-2` importer |
| Review due | 2027-03-19 (90 days after the last review) |
| Rule ID | `php.package.facebook.webdriver.abandoned` |

## Sources

- [facebook/webdriver official Packagist package metadata](https://packagist.org/packages/facebook/webdriver.json) (accessed 2026-12-19)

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

This page is generated from [`registry/php.json`](https://github.com/velella-sh/offing/blob/main/registry/php.json), rule `php.package.facebook.webdriver.abandoned`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/php.package.facebook.webdriver.abandoned.html",
      "url": "https://velella.sh/offing/rules/php.package.facebook.webdriver.abandoned.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/php.package.facebook.webdriver.abandoned.html",
      "headline": "facebook/webdriver is abandoned — dates, impact, migration",
      "description": "Packagist marks facebook/webdriver as abandoned, and the author suggests using php-webdriver/webdriver instead.",
      "inLanguage": "en",
      "dateModified": "2026-12-19",
      "keywords": [
        "deprecated",
        "php",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "facebook/webdriver is abandoned",
        "identifier": "pkg:composer/facebook/webdriver"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "facebook/webdriver official Packagist package metadata",
          "url": "https://packagist.org/packages/facebook/webdriver.json"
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
      "@id": "https://velella.sh/offing/rules/php.package.facebook.webdriver.abandoned.html#faq",
      "url": "https://velella.sh/offing/rules/php.package.facebook.webdriver.abandoned.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:composer/facebook/webdriver?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:composer/*. Source: facebook/webdriver official Packagist package metadata (https://packagist.org/packages/facebook/webdriver.json)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:composer/facebook/webdriver?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "php-webdriver/webdriver"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:composer/facebook/webdriver?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:composer/facebook/webdriver."
          }
        }
      ]
    }
  ]
}
</script>
