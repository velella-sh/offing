---
title: "sensio/framework-extra-bundle is abandoned — dates, impact, migration"
description: "Packagist marks sensio/framework-extra-bundle as abandoned and no longer maintained, and the author points to Symfony."
layout: doc
permalink: "/rules/php.package.sensio.framework-extra-bundle.abandoned.html"
canonical_url: "https://velella.sh/offing/rules/php.package.sensio.framework-extra-bundle.abandoned.html"
image: "/assets/og/php.package.sensio.framework-extra-bundle.abandoned.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/php.package.sensio.framework-extra-bundle.abandoned.json"
---

# sensio/framework-extra-bundle is abandoned

**Deprecated.** The source gives no day. Replacement: Use Symfony instead. Source: [sensio/framework-extra-bundle on Packagist](https://packagist.org/packages/sensio/framework-extra-bundle).

Check a version:

```bash
offing check pkg:composer/sensio/framework-extra-bundle
```

Packagist marks sensio/framework-extra-bundle as abandoned and no longer maintained, and the author points to Symfony.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | high |
| Ecosystem | `php` |
| Component | `pkg:composer/sensio/framework-extra-bundle` |
| Affected versions | `vers:composer/*` |
| Date from the source | The source gives no day |
| Replacement | Use Symfony instead |
| Evidence last seen | 2026-12-06 |
| Reviewed | 2026-12-06 by antigravity-agent, drafted by the `php-2` importer |
| Review due | 2027-03-06 (90 days after the last review) |
| Rule ID | `php.package.sensio.framework-extra-bundle.abandoned` |

## Sources

- [sensio/framework-extra-bundle on Packagist](https://packagist.org/packages/sensio/framework-extra-bundle) (accessed 2026-12-06)
- [sensio/framework-extra-bundle Composer metadata](https://repo.packagist.org/p2/sensio/framework-extra-bundle.json) (accessed 2026-12-06)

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

This page is generated from [`registry/php.json`](https://github.com/velella-sh/offing/blob/main/registry/php.json), rule `php.package.sensio.framework-extra-bundle.abandoned`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/php.package.sensio.framework-extra-bundle.abandoned.html",
      "url": "https://velella.sh/offing/rules/php.package.sensio.framework-extra-bundle.abandoned.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/php.package.sensio.framework-extra-bundle.abandoned.html",
      "headline": "sensio/framework-extra-bundle is abandoned — dates, impact, migration",
      "description": "Packagist marks sensio/framework-extra-bundle as abandoned and no longer maintained, and the author points to Symfony.",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "deprecated",
        "php",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "sensio/framework-extra-bundle is abandoned",
        "identifier": "pkg:composer/sensio/framework-extra-bundle"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "sensio/framework-extra-bundle on Packagist",
          "url": "https://packagist.org/packages/sensio/framework-extra-bundle"
        },
        {
          "@type": "CreativeWork",
          "name": "sensio/framework-extra-bundle Composer metadata",
          "url": "https://repo.packagist.org/p2/sensio/framework-extra-bundle.json"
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
      "@id": "https://velella.sh/offing/rules/php.package.sensio.framework-extra-bundle.abandoned.html#faq",
      "url": "https://velella.sh/offing/rules/php.package.sensio.framework-extra-bundle.abandoned.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:composer/sensio/framework-extra-bundle?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:composer/*. Source: sensio/framework-extra-bundle on Packagist (https://packagist.org/packages/sensio/framework-extra-bundle)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:composer/sensio/framework-extra-bundle?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Use Symfony instead"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:composer/sensio/framework-extra-bundle?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:composer/sensio/framework-extra-bundle."
          }
        }
      ]
    }
  ]
}
</script>
