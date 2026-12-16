---
title: "laravel/cloud-cli is abandoned — dates, impact, migration"
description: "Packagist marks laravel/cloud-cli as abandoned and no longer maintained, and the author points to https://www.npmjs.com/package/@laravel/cloud-cli."
layout: doc
permalink: "/rules/php.package.laravel.cloud-cli.abandoned.html"
canonical_url: "https://velella.sh/offing/rules/php.package.laravel.cloud-cli.abandoned.html"
image: "/assets/og/php.package.laravel.cloud-cli.abandoned.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/php.package.laravel.cloud-cli.abandoned.json"
---

# laravel/cloud-cli is abandoned

**Deprecated.** The source gives no day. Replacement: https://www.npmjs.com/package/@laravel/cloud-cli. Source: [laravel/cloud-cli on Packagist](https://packagist.org/packages/laravel/cloud-cli).

Check a version:

```bash
offing check pkg:composer/laravel/cloud-cli
```

Packagist marks laravel/cloud-cli as abandoned and no longer maintained, and the author points to https://www.npmjs.com/package/@laravel/cloud-cli.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | high |
| Ecosystem | `php` |
| Component | `pkg:composer/laravel/cloud-cli` |
| Affected versions | `vers:composer/*` |
| Date from the source | The source gives no day |
| Replacement | https://www.npmjs.com/package/@laravel/cloud-cli |
| Evidence last seen | 2026-12-06 |
| Reviewed | 2026-12-06 by antigravity-agent, drafted by the `php-2` importer |
| Review due | 2027-03-06 (90 days after the last review) |
| Rule ID | `php.package.laravel.cloud-cli.abandoned` |

## Sources

- [laravel/cloud-cli on Packagist](https://packagist.org/packages/laravel/cloud-cli) (accessed 2026-12-06)
- [laravel/cloud-cli Composer metadata](https://repo.packagist.org/p2/laravel/cloud-cli.json) (accessed 2026-12-06)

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

This page is generated from [`registry/php.json`](https://github.com/velella-sh/offing/blob/main/registry/php.json), rule `php.package.laravel.cloud-cli.abandoned`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/php.package.laravel.cloud-cli.abandoned.html",
      "url": "https://velella.sh/offing/rules/php.package.laravel.cloud-cli.abandoned.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/php.package.laravel.cloud-cli.abandoned.html",
      "headline": "laravel/cloud-cli is abandoned — dates, impact, migration",
      "description": "Packagist marks laravel/cloud-cli as abandoned and no longer maintained, and the author points to https://www.npmjs.com/package/@laravel/cloud-cli.",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "deprecated",
        "php",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "laravel/cloud-cli is abandoned",
        "identifier": "pkg:composer/laravel/cloud-cli"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "laravel/cloud-cli on Packagist",
          "url": "https://packagist.org/packages/laravel/cloud-cli"
        },
        {
          "@type": "CreativeWork",
          "name": "laravel/cloud-cli Composer metadata",
          "url": "https://repo.packagist.org/p2/laravel/cloud-cli.json"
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
      "@id": "https://velella.sh/offing/rules/php.package.laravel.cloud-cli.abandoned.html#faq",
      "url": "https://velella.sh/offing/rules/php.package.laravel.cloud-cli.abandoned.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:composer/laravel/cloud-cli?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:composer/*. Source: laravel/cloud-cli on Packagist (https://packagist.org/packages/laravel/cloud-cli)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:composer/laravel/cloud-cli?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "https://www.npmjs.com/package/@laravel/cloud-cli"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:composer/laravel/cloud-cli?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:composer/laravel/cloud-cli."
          }
        }
      ]
    }
  ]
}
</script>
