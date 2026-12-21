---
title: "roots/wp-password-bcrypt is abandoned — dates, impact, migration"
description: "Packagist marks roots/wp-password-bcrypt as abandoned."
layout: doc
permalink: "/rules/php.package.roots.wp-password-bcrypt.abandoned.html"
canonical_url: "https://velella.sh/offing/rules/php.package.roots.wp-password-bcrypt.abandoned.html"
image: "/assets/og/php.package.roots.wp-password-bcrypt.abandoned.svg"
review_date: "2026-12-21"
last_modified_at: "2026-12-21"
json_twin: "/rules/php.package.roots.wp-password-bcrypt.abandoned.json"
---

# roots/wp-password-bcrypt is abandoned

**Deprecated.** The source gives no day. Source: [roots/wp-password-bcrypt official Packagist package metadata](https://packagist.org/packages/roots/wp-password-bcrypt.json).

Check a version:

```bash
offing check pkg:composer/roots/wp-password-bcrypt
```

Packagist marks roots/wp-password-bcrypt as abandoned.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | high |
| Ecosystem | `php` |
| Component | `pkg:composer/roots/wp-password-bcrypt` |
| Affected versions | `vers:composer/*` |
| Date from the source | The source gives no day |
| Evidence last seen | 2026-12-06 |
| Reviewed | 2026-12-21 by ebb-gates@33, drafted by the `php-2` importer |
| Review due | 2027-03-21 (90 days after the last review) |
| Rule ID | `php.package.roots.wp-password-bcrypt.abandoned` |

## Sources

- [roots/wp-password-bcrypt official Packagist package metadata](https://packagist.org/packages/roots/wp-password-bcrypt.json) (accessed 2026-12-21)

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

This page is generated from [`registry/php.json`](https://github.com/velella-sh/offing/blob/main/registry/php.json), rule `php.package.roots.wp-password-bcrypt.abandoned`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/php.package.roots.wp-password-bcrypt.abandoned.html",
      "url": "https://velella.sh/offing/rules/php.package.roots.wp-password-bcrypt.abandoned.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/php.package.roots.wp-password-bcrypt.abandoned.html",
      "headline": "roots/wp-password-bcrypt is abandoned — dates, impact, migration",
      "description": "Packagist marks roots/wp-password-bcrypt as abandoned.",
      "inLanguage": "en",
      "dateModified": "2026-12-21",
      "keywords": [
        "deprecated",
        "php",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "roots/wp-password-bcrypt is abandoned",
        "identifier": "pkg:composer/roots/wp-password-bcrypt"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "roots/wp-password-bcrypt official Packagist package metadata",
          "url": "https://packagist.org/packages/roots/wp-password-bcrypt.json"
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
      "@id": "https://velella.sh/offing/rules/php.package.roots.wp-password-bcrypt.abandoned.html#faq",
      "url": "https://velella.sh/offing/rules/php.package.roots.wp-password-bcrypt.abandoned.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:composer/roots/wp-password-bcrypt?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:composer/*. Source: roots/wp-password-bcrypt official Packagist package metadata (https://packagist.org/packages/roots/wp-password-bcrypt.json)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:composer/roots/wp-password-bcrypt?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:composer/roots/wp-password-bcrypt."
          }
        }
      ]
    }
  ]
}
</script>
