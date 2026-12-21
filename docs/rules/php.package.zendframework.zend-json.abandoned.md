---
title: "zendframework/zend-json is abandoned — dates, impact, migration"
description: "Packagist marks zendframework/zend-json as abandoned and no longer maintained, and the author suggests using laminas/laminas-json instead."
layout: doc
permalink: "/rules/php.package.zendframework.zend-json.abandoned.html"
canonical_url: "https://velella.sh/offing/rules/php.package.zendframework.zend-json.abandoned.html"
image: "/assets/og/php.package.zendframework.zend-json.abandoned.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/php.package.zendframework.zend-json.abandoned.json"
---

# zendframework/zend-json is abandoned

**Deprecated.** The source gives no day. Replacement: laminas/laminas-json. Source: [zendframework/zend-json on Packagist](https://packagist.org/packages/zendframework/zend-json).

Check a version:

```bash
offing check pkg:composer/zendframework/zend-json
```

Packagist marks zendframework/zend-json as abandoned and no longer maintained, and the author suggests using laminas/laminas-json instead.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | high |
| Ecosystem | `php` |
| Component | `pkg:composer/zendframework/zend-json` |
| Affected versions | `vers:composer/*` |
| Date from the source | The source gives no day |
| Replacement | laminas/laminas-json |
| Evidence last seen | 2026-12-06 |
| Reviewed | 2026-12-06 by antigravity-agent, drafted by the `php-2` importer |
| Review due | 2027-03-06 (90 days after the last review) |
| Rule ID | `php.package.zendframework.zend-json.abandoned` |

## Sources

- [zendframework/zend-json on Packagist](https://packagist.org/packages/zendframework/zend-json) (accessed 2026-12-06)
- [zendframework/zend-json Composer metadata](https://repo.packagist.org/p2/zendframework/zend-json.json) (accessed 2026-12-06)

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

This page is generated from [`registry/php.json`](https://github.com/velella-sh/offing/blob/main/registry/php.json), rule `php.package.zendframework.zend-json.abandoned`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/php.package.zendframework.zend-json.abandoned.html",
      "url": "https://velella.sh/offing/rules/php.package.zendframework.zend-json.abandoned.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/php.package.zendframework.zend-json.abandoned.html",
      "headline": "zendframework/zend-json is abandoned — dates, impact, migration",
      "description": "Packagist marks zendframework/zend-json as abandoned and no longer maintained, and the author suggests using laminas/laminas-json instead.",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "deprecated",
        "php",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "zendframework/zend-json is abandoned",
        "identifier": "pkg:composer/zendframework/zend-json"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "zendframework/zend-json on Packagist",
          "url": "https://packagist.org/packages/zendframework/zend-json"
        },
        {
          "@type": "CreativeWork",
          "name": "zendframework/zend-json Composer metadata",
          "url": "https://repo.packagist.org/p2/zendframework/zend-json.json"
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
      "@id": "https://velella.sh/offing/rules/php.package.zendframework.zend-json.abandoned.html#faq",
      "url": "https://velella.sh/offing/rules/php.package.zendframework.zend-json.abandoned.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:composer/zendframework/zend-json?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:composer/*. Source: zendframework/zend-json on Packagist (https://packagist.org/packages/zendframework/zend-json)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:composer/zendframework/zend-json?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "laminas/laminas-json"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:composer/zendframework/zend-json?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:composer/zendframework/zend-json."
          }
        }
      ]
    }
  ]
}
</script>
