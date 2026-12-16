---
title: "symfony/assetic-bundle is abandoned — dates, impact, migration"
description: "Packagist marks symfony/assetic-bundle as abandoned and no longer maintained, and the author suggests using symfony/webpack-encore-pack instead."
layout: doc
permalink: "/rules/php.package.symfony.assetic-bundle.abandoned.html"
canonical_url: "https://velella.sh/offing/rules/php.package.symfony.assetic-bundle.abandoned.html"
image: "/assets/og/php.package.symfony.assetic-bundle.abandoned.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/php.package.symfony.assetic-bundle.abandoned.json"
---

# symfony/assetic-bundle is abandoned

**Deprecated.** The source gives no day. Replacement: symfony/webpack-encore-pack. Source: [symfony/assetic-bundle on Packagist](https://packagist.org/packages/symfony/assetic-bundle).

Check a version:

```bash
offing check pkg:composer/symfony/assetic-bundle
```

Packagist marks symfony/assetic-bundle as abandoned and no longer maintained, and the author suggests using symfony/webpack-encore-pack instead.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | high |
| Ecosystem | `php` |
| Component | `pkg:composer/symfony/assetic-bundle` |
| Affected versions | `vers:composer/*` |
| Date from the source | The source gives no day |
| Replacement | symfony/webpack-encore-pack |
| Evidence last seen | 2026-12-06 |
| Reviewed | 2026-12-06 by claude-agent, drafted by the `php-2` importer |
| Review due | 2027-03-06 (90 days after the last review) |
| Rule ID | `php.package.symfony.assetic-bundle.abandoned` |

## Sources

- [symfony/assetic-bundle on Packagist](https://packagist.org/packages/symfony/assetic-bundle) (accessed 2026-12-06)
- [symfony/assetic-bundle Composer metadata](https://repo.packagist.org/p2/symfony/assetic-bundle.json) (accessed 2026-12-06)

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

This page is generated from [`registry/php.json`](https://github.com/velella-sh/offing/blob/main/registry/php.json), rule `php.package.symfony.assetic-bundle.abandoned`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/php.package.symfony.assetic-bundle.abandoned.html",
      "url": "https://velella.sh/offing/rules/php.package.symfony.assetic-bundle.abandoned.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/php.package.symfony.assetic-bundle.abandoned.html",
      "headline": "symfony/assetic-bundle is abandoned — dates, impact, migration",
      "description": "Packagist marks symfony/assetic-bundle as abandoned and no longer maintained, and the author suggests using symfony/webpack-encore-pack instead.",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "deprecated",
        "php",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "symfony/assetic-bundle is abandoned",
        "identifier": "pkg:composer/symfony/assetic-bundle"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "symfony/assetic-bundle on Packagist",
          "url": "https://packagist.org/packages/symfony/assetic-bundle"
        },
        {
          "@type": "CreativeWork",
          "name": "symfony/assetic-bundle Composer metadata",
          "url": "https://repo.packagist.org/p2/symfony/assetic-bundle.json"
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
      "@id": "https://velella.sh/offing/rules/php.package.symfony.assetic-bundle.abandoned.html#faq",
      "url": "https://velella.sh/offing/rules/php.package.symfony.assetic-bundle.abandoned.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:composer/symfony/assetic-bundle?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:composer/*. Source: symfony/assetic-bundle on Packagist (https://packagist.org/packages/symfony/assetic-bundle)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:composer/symfony/assetic-bundle?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "symfony/webpack-encore-pack"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:composer/symfony/assetic-bundle?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:composer/symfony/assetic-bundle."
          }
        }
      ]
    }
  ]
}
</script>
