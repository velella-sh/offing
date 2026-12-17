---
title: "zendframework/zend-loader is abandoned — dates, impact, migration"
description: "Packagist marks zendframework/zend-loader as abandoned and no longer maintained, and the author suggests using laminas/laminas-loader instead."
layout: doc
permalink: "/rules/php.package.zendframework.zend-loader.abandoned.html"
canonical_url: "https://velella.sh/offing/rules/php.package.zendframework.zend-loader.abandoned.html"
image: "/assets/og/php.package.zendframework.zend-loader.abandoned.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/php.package.zendframework.zend-loader.abandoned.json"
---

# zendframework/zend-loader is abandoned

**Deprecated.** The source gives no day. Replacement: laminas/laminas-loader. Source: [zendframework/zend-loader on Packagist](https://packagist.org/packages/zendframework/zend-loader).

Check a version:

```bash
offing check pkg:composer/zendframework/zend-loader
```

Packagist marks zendframework/zend-loader as abandoned and no longer maintained, and the author suggests using laminas/laminas-loader instead.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | high |
| Ecosystem | `php` |
| Component | `pkg:composer/zendframework/zend-loader` |
| Affected versions | `vers:composer/*` |
| Date from the source | The source gives no day |
| Replacement | laminas/laminas-loader |
| Evidence last seen | 2026-12-06 |
| Reviewed | 2026-12-06 by antigravity-agent, drafted by the `php-2` importer |
| Review due | 2027-03-06 (90 days after the last review) |
| Rule ID | `php.package.zendframework.zend-loader.abandoned` |

## Sources

- [zendframework/zend-loader on Packagist](https://packagist.org/packages/zendframework/zend-loader) (accessed 2026-12-06)
- [zendframework/zend-loader Composer metadata](https://repo.packagist.org/p2/zendframework/zend-loader.json) (accessed 2026-12-06)

## Detected by

The `php` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Same ecosystem

- [10up/wp-minions is abandoned](php.package.10up.wp-minions.abandoned.html)
- [24slides/laravel-saml2 is abandoned](php.package.24slides.laravel-saml2.abandoned.html)
- [2amigos/google-places-library is abandoned](php.package.2amigos.google-places-library.abandoned.html)
- [2amigos/yii2-arrayquery-component is abandoned](php.package.2amigos.yii2-arrayquery-component.abandoned.html)
- [2amigos/yii2-chartjs-widget is abandoned](php.package.2amigos.yii2-chartjs-widget.abandoned.html)
- [2amigos/yii2-ckeditor-widget is abandoned](php.package.2amigos.yii2-ckeditor-widget.abandoned.html)
- [2amigos/yii2-date-picker-widget is abandoned](php.package.2amigos.yii2-date-picker-widget.abandoned.html)
- [2amigos/yii2-date-time-picker-widget is abandoned](php.package.2amigos.yii2-date-time-picker-widget.abandoned.html)


## Data

This page is generated from [`registry/php.json`](https://github.com/velella-sh/offing/blob/main/registry/php.json), rule `php.package.zendframework.zend-loader.abandoned`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/php.package.zendframework.zend-loader.abandoned.html",
      "url": "https://velella.sh/offing/rules/php.package.zendframework.zend-loader.abandoned.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/php.package.zendframework.zend-loader.abandoned.html",
      "headline": "zendframework/zend-loader is abandoned — dates, impact, migration",
      "description": "Packagist marks zendframework/zend-loader as abandoned and no longer maintained, and the author suggests using laminas/laminas-loader instead.",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "deprecated",
        "php",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "zendframework/zend-loader is abandoned",
        "identifier": "pkg:composer/zendframework/zend-loader"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "zendframework/zend-loader on Packagist",
          "url": "https://packagist.org/packages/zendframework/zend-loader"
        },
        {
          "@type": "CreativeWork",
          "name": "zendframework/zend-loader Composer metadata",
          "url": "https://repo.packagist.org/p2/zendframework/zend-loader.json"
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
      "@id": "https://velella.sh/offing/rules/php.package.zendframework.zend-loader.abandoned.html#faq",
      "url": "https://velella.sh/offing/rules/php.package.zendframework.zend-loader.abandoned.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:composer/zendframework/zend-loader?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:composer/*. Source: zendframework/zend-loader on Packagist (https://packagist.org/packages/zendframework/zend-loader)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:composer/zendframework/zend-loader?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "laminas/laminas-loader"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:composer/zendframework/zend-loader?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:composer/zendframework/zend-loader."
          }
        }
      ]
    }
  ]
}
</script>
