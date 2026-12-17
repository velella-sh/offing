---
title: "doctrine/cache is abandoned — dates, impact, migration"
description: "Packagist marks doctrine/cache as abandoned and no longer maintained."
layout: doc
permalink: "/rules/php.package.doctrine.cache.abandoned.html"
canonical_url: "https://velella.sh/offing/rules/php.package.doctrine.cache.abandoned.html"
image: "/assets/og/php.package.doctrine.cache.abandoned.svg"
review_date: "2026-12-09"
last_modified_at: "2026-12-09"
json_twin: "/rules/php.package.doctrine.cache.abandoned.json"
---

# doctrine/cache is abandoned

**Deprecated.** The source gives no day. Replacement: Use a PSR-6 or PSR-16 cache library. Doctrine demonstrates symfony/cache with a PSR-6 adapter.. Source: [doctrine/cache official Packagist package metadata](https://packagist.org/packages/doctrine/cache.json).

Check a version:

```bash
offing check pkg:composer/doctrine/cache
```

Packagist marks doctrine/cache as abandoned and no longer maintained.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | high |
| Ecosystem | `php` |
| Component | `pkg:composer/doctrine/cache` |
| Affected versions | `vers:composer/*` |
| Date from the source | The source gives no day |
| Replacement | Use a PSR-6 or PSR-16 cache library. Doctrine demonstrates symfony/cache with a PSR-6 adapter. |
| Evidence last seen | 2026-10-20 |
| Reviewed | 2026-12-09 by ebb-gates@6 |
| Review due | 2027-03-09 (90 days after the last review) |
| Rule ID | `php.package.doctrine.cache.abandoned` |

## Sources

- [doctrine/cache official Packagist package metadata](https://packagist.org/packages/doctrine/cache.json) (accessed 2026-12-09)
- [Doctrine Cache deprecation notice](https://www.doctrine-project.org/projects/doctrine-cache/en/2.2/index) (accessed 2026-12-09)

## Migration

**Constraints**

- Keep composer.json and composer.lock consistent after removing doctrine/cache, and check that no other package still requires it.
- Preserve existing behavior while replacing the abandoned package; review its public API usage before choosing a replacement.

**Steps**

1. **Replace the abandoned package.** Remove doctrine/cache from composer.json and replace it with a maintained alternative that fits how the project uses it, then run `composer update`.

**Verification**

- `composer validate && composer install`: Confirm the Composer project is valid and installs without the abandoned package.
- `composer validate && vendor/bin/phpunit`: Validate the Composer project and run the PHPUnit suite after the replacement.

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

This page is generated from [`registry/php.json`](https://github.com/velella-sh/offing/blob/main/registry/php.json), rule `php.package.doctrine.cache.abandoned`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/php.package.doctrine.cache.abandoned.html",
      "url": "https://velella.sh/offing/rules/php.package.doctrine.cache.abandoned.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/php.package.doctrine.cache.abandoned.html",
      "headline": "doctrine/cache is abandoned — dates, impact, migration",
      "description": "Packagist marks doctrine/cache as abandoned and no longer maintained.",
      "inLanguage": "en",
      "dateModified": "2026-12-09",
      "keywords": [
        "deprecated",
        "php",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "doctrine/cache is abandoned",
        "identifier": "pkg:composer/doctrine/cache"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "doctrine/cache official Packagist package metadata",
          "url": "https://packagist.org/packages/doctrine/cache.json"
        },
        {
          "@type": "CreativeWork",
          "name": "Doctrine Cache deprecation notice",
          "url": "https://www.doctrine-project.org/projects/doctrine-cache/en/2.2/index"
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
      "@id": "https://velella.sh/offing/rules/php.package.doctrine.cache.abandoned.html#faq",
      "url": "https://velella.sh/offing/rules/php.package.doctrine.cache.abandoned.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:composer/doctrine/cache?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:composer/*. Source: doctrine/cache official Packagist package metadata (https://packagist.org/packages/doctrine/cache.json)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:composer/doctrine/cache?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Use a PSR-6 or PSR-16 cache library. Doctrine demonstrates symfony/cache with a PSR-6 adapter."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:composer/doctrine/cache?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:composer/doctrine/cache."
          }
        }
      ]
    }
  ]
}
</script>
