---
title: "paypal/merchant-sdk-php is abandoned — dates, impact, migration"
description: "Packagist marks paypal/merchant-sdk-php as abandoned, and the author suggests using paypal/paypal-server-sdk instead."
layout: doc
permalink: "/rules/php.package.paypal.merchant-sdk-php.abandoned.html"
canonical_url: "https://velella.sh/offing/rules/php.package.paypal.merchant-sdk-php.abandoned.html"
image: "/assets/og/php.package.paypal.merchant-sdk-php.abandoned.svg"
review_date: "2026-12-19"
last_modified_at: "2026-12-19"
json_twin: "/rules/php.package.paypal.merchant-sdk-php.abandoned.json"
---

# paypal/merchant-sdk-php is abandoned

**Deprecated.** The source gives no day. Replacement: paypal/paypal-server-sdk. Source: [paypal/merchant-sdk-php official Packagist package metadata](https://packagist.org/packages/paypal/merchant-sdk-php.json).

Check a version:

```bash
offing check pkg:composer/paypal/merchant-sdk-php
```

Packagist marks paypal/merchant-sdk-php as abandoned, and the author suggests using paypal/paypal-server-sdk instead.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | high |
| Ecosystem | `php` |
| Component | `pkg:composer/paypal/merchant-sdk-php` |
| Affected versions | `vers:composer/*` |
| Date from the source | The source gives no day |
| Replacement | paypal/paypal-server-sdk |
| Evidence last seen | 2026-12-06 |
| Reviewed | 2026-12-19 by ebb-gates@23, drafted by the `php-2` importer |
| Review due | 2027-03-19 (90 days after the last review) |
| Rule ID | `php.package.paypal.merchant-sdk-php.abandoned` |

## Sources

- [paypal/merchant-sdk-php official Packagist package metadata](https://packagist.org/packages/paypal/merchant-sdk-php.json) (accessed 2026-12-19)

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

This page is generated from [`registry/php.json`](https://github.com/velella-sh/offing/blob/main/registry/php.json), rule `php.package.paypal.merchant-sdk-php.abandoned`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/php.package.paypal.merchant-sdk-php.abandoned.html",
      "url": "https://velella.sh/offing/rules/php.package.paypal.merchant-sdk-php.abandoned.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/php.package.paypal.merchant-sdk-php.abandoned.html",
      "headline": "paypal/merchant-sdk-php is abandoned — dates, impact, migration",
      "description": "Packagist marks paypal/merchant-sdk-php as abandoned, and the author suggests using paypal/paypal-server-sdk instead.",
      "inLanguage": "en",
      "dateModified": "2026-12-19",
      "keywords": [
        "deprecated",
        "php",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "paypal/merchant-sdk-php is abandoned",
        "identifier": "pkg:composer/paypal/merchant-sdk-php"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "paypal/merchant-sdk-php official Packagist package metadata",
          "url": "https://packagist.org/packages/paypal/merchant-sdk-php.json"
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
      "@id": "https://velella.sh/offing/rules/php.package.paypal.merchant-sdk-php.abandoned.html#faq",
      "url": "https://velella.sh/offing/rules/php.package.paypal.merchant-sdk-php.abandoned.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:composer/paypal/merchant-sdk-php?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:composer/*. Source: paypal/merchant-sdk-php official Packagist package metadata (https://packagist.org/packages/paypal/merchant-sdk-php.json)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:composer/paypal/merchant-sdk-php?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "paypal/paypal-server-sdk"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:composer/paypal/merchant-sdk-php?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:composer/paypal/merchant-sdk-php."
          }
        }
      ]
    }
  ]
}
</script>
