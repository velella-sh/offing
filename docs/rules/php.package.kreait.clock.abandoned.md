---
title: "kreait/clock is abandoned — dates, impact, migration"
description: "Packagist marks kreait/clock as abandoned and no longer maintained, and the author suggests using beste/clock instead."
layout: doc
permalink: "/rules/php.package.kreait.clock.abandoned.html"
canonical_url: "https://velella.sh/offing/rules/php.package.kreait.clock.abandoned.html"
image: "/assets/og/php.package.kreait.clock.abandoned.svg"
review_date: "2026-12-09"
last_modified_at: "2026-12-09"
json_twin: "/rules/php.package.kreait.clock.abandoned.json"
---

# kreait/clock is abandoned

**Deprecated.** The source gives no day. Replacement: beste/clock. Source: [kreait/clock official Packagist package metadata](https://packagist.org/packages/kreait/clock.json).

Check a version:

```bash
offing check pkg:composer/kreait/clock
```

Packagist marks kreait/clock as abandoned and no longer maintained, and the author suggests using beste/clock instead.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | high |
| Ecosystem | `php` |
| Component | `pkg:composer/kreait/clock` |
| Affected versions | `vers:composer/*` |
| Date from the source | The source gives no day |
| Replacement | beste/clock |
| Evidence last seen | 2026-12-06 |
| Reviewed | 2026-12-09 by ebb-gates@6, drafted by the `php-2` importer |
| Review due | 2027-03-09 (90 days after the last review) |
| Rule ID | `php.package.kreait.clock.abandoned` |

## Sources

- [kreait/clock official Packagist package metadata](https://packagist.org/packages/kreait/clock.json) (accessed 2026-12-09)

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

This page is generated from [`registry/php.json`](https://github.com/velella-sh/offing/blob/main/registry/php.json), rule `php.package.kreait.clock.abandoned`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/php.package.kreait.clock.abandoned.html",
      "url": "https://velella.sh/offing/rules/php.package.kreait.clock.abandoned.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/php.package.kreait.clock.abandoned.html",
      "headline": "kreait/clock is abandoned — dates, impact, migration",
      "description": "Packagist marks kreait/clock as abandoned and no longer maintained, and the author suggests using beste/clock instead.",
      "inLanguage": "en",
      "dateModified": "2026-12-09",
      "keywords": [
        "deprecated",
        "php",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "kreait/clock is abandoned",
        "identifier": "pkg:composer/kreait/clock"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "kreait/clock official Packagist package metadata",
          "url": "https://packagist.org/packages/kreait/clock.json"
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
      "@id": "https://velella.sh/offing/rules/php.package.kreait.clock.abandoned.html#faq",
      "url": "https://velella.sh/offing/rules/php.package.kreait.clock.abandoned.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:composer/kreait/clock?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:composer/*. Source: kreait/clock official Packagist package metadata (https://packagist.org/packages/kreait/clock.json)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:composer/kreait/clock?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "beste/clock"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:composer/kreait/clock?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:composer/kreait/clock."
          }
        }
      ]
    }
  ]
}
</script>
