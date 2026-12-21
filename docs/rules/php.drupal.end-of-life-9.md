---
title: "Drupal core 9 end of life — dates, impact, migration"
description: "The Drupal core release schedule marks major 9 end-of-life on 2023-11-01."
layout: doc
permalink: "/rules/php.drupal.end-of-life-9.html"
canonical_url: "https://velella.sh/offing/rules/php.drupal.end-of-life-9.html"
image: "/assets/og/php.drupal.end-of-life-9.svg"
review_date: "2026-12-20"
last_modified_at: "2026-12-20"
json_twin: "/rules/php.drupal.end-of-life-9.json"
---

# Drupal core 9 end of life

**End of life** as of 2023-11-01. Source: [Drupal core release schedule](https://www.drupal.org/about/core/policies/core-release-cycles/schedule).

Check a version:

```bash
offing check pkg:composer/drupal/core
```

The Drupal core release schedule marks major 9 end-of-life on 2023-11-01.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of life |
| Severity | high |
| Ecosystem | `php` |
| Component | `pkg:composer/drupal/core` |
| Affected versions | `vers:composer/>=9.0.0\|<10.0.0-0` |
| Date from the source | 2023-11-01 |
| Evidence last seen | 2026-12-20 |
| Reviewed | 2026-12-20 by ebb-gates@31, drafted by the `dev-tools` importer |
| Review due | 2027-03-20 (90 days after the last review) |
| Rule ID | `php.drupal.end-of-life-9` |

## Sources

- [Drupal core release schedule](https://www.drupal.org/about/core/policies/core-release-cycles/schedule) (accessed 2026-12-20)

## Detected by

The `php` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [Drupal core 8 end of life](php.drupal.end-of-life-8.html)

### Same ecosystem

- [illuminate/auth 8 upstream security support ended](php.framework.laravel.illuminate.auth.8.support.html)
- [illuminate/broadcasting 8 upstream security support ended](php.framework.laravel.illuminate.broadcasting.8.support.html)
- [illuminate/bus 8 upstream security support ended](php.framework.laravel.illuminate.bus.8.support.html)
- [illuminate/cache 8 upstream security support ended](php.framework.laravel.illuminate.cache.8.support.html)
- [illuminate/collections 8 upstream security support ended](php.framework.laravel.illuminate.collections.8.support.html)
- [illuminate/config 8 upstream security support ended](php.framework.laravel.illuminate.config.8.support.html)
- [illuminate/console 8 upstream security support ended](php.framework.laravel.illuminate.console.8.support.html)
- [illuminate/container 8 upstream security support ended](php.framework.laravel.illuminate.container.8.support.html)


## Data

This page is generated from [`registry/php.json`](https://github.com/velella-sh/offing/blob/main/registry/php.json), rule `php.drupal.end-of-life-9`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/php.drupal.end-of-life-9.html",
      "url": "https://velella.sh/offing/rules/php.drupal.end-of-life-9.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/php.drupal.end-of-life-9.html",
      "headline": "Drupal core 9 end of life — dates, impact, migration",
      "description": "The Drupal core release schedule marks major 9 end-of-life on 2023-11-01.",
      "inLanguage": "en",
      "dateModified": "2026-12-20",
      "keywords": [
        "end-of-life",
        "php",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "Drupal core 9 end of life",
        "identifier": "pkg:composer/drupal/core"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Drupal core release schedule",
          "url": "https://www.drupal.org/about/core/policies/core-release-cycles/schedule"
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
      "@id": "https://velella.sh/offing/rules/php.drupal.end-of-life-9.html#faq",
      "url": "https://velella.sh/offing/rules/php.drupal.end-of-life-9.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:composer/drupal/core?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of life as of 2023-11-01. Affected versions: vers:composer/>=9.0.0|\u003c10.0.0-0. Source: Drupal core release schedule (https://www.drupal.org/about/core/policies/core-release-cycles/schedule)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:composer/drupal/core?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:composer/drupal/core."
          }
        }
      ]
    }
  ]
}
</script>
