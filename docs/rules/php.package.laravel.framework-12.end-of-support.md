---
title: "Laravel 12 security support ends — dates, impact, migration"
description: "Laravel lists 2027-02-24 as the end of security fixes for Laravel 12."
layout: doc
permalink: "/rules/php.package.laravel.framework-12.end-of-support.html"
canonical_url: "https://velella.sh/offing/rules/php.package.laravel.framework-12.end-of-support.html"
image: "/assets/og/php.package.laravel.framework-12.end-of-support.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/php.package.laravel.framework-12.end-of-support.json"
---

# Laravel 12 security support ends

**Scheduled end of life** as of 2027-02-24. Source: [Laravel support policy](https://laravel.com/docs/13.x/releases#support-policy).

Check a version:

```bash
offing check pkg:composer/laravel/framework
```

Laravel lists 2027-02-24 as the end of security fixes for Laravel 12.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Scheduled end of life |
| Severity | low |
| Ecosystem | `php` |
| Component | `pkg:composer/laravel/framework` |
| Affected versions | `vers:composer/>=12.0.0\|<13.0.0-0` |
| Date from the source | 2027-02-24 |
| Evidence last seen | 2026-12-02 |
| Reviewed | 2026-12-06 by claude-agent |
| Review due | 2027-03-06 (90 days after the last review) |
| Rule ID | `php.package.laravel.framework-12.end-of-support` |

## Sources

- [Laravel support policy](https://laravel.com/docs/13.x/releases#support-policy) (accessed 2026-12-06)

## Detected by

The `php` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [Laravel 10 is no longer supported](php.package.laravel.framework-10.end-of-support.html)
- [Laravel 11 is no longer supported](php.package.laravel.framework-11.end-of-support.html)
- [Laravel 12 bug-fix support ended](php.package.laravel.framework-12.end-of-active-support.html)
- [Laravel 13 security support ends](php.package.laravel.framework-13.end-of-support.html)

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

This page is generated from [`registry/php.json`](https://github.com/velella-sh/offing/blob/main/registry/php.json), rule `php.package.laravel.framework-12.end-of-support`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/php.package.laravel.framework-12.end-of-support.html",
      "url": "https://velella.sh/offing/rules/php.package.laravel.framework-12.end-of-support.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/php.package.laravel.framework-12.end-of-support.html",
      "headline": "Laravel 12 security support ends — dates, impact, migration",
      "description": "Laravel lists 2027-02-24 as the end of security fixes for Laravel 12.",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "scheduled-end-of-life",
        "php",
        "low"
      ],
      "about": {
        "@type": "Thing",
        "name": "Laravel 12 security support ends",
        "identifier": "pkg:composer/laravel/framework"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Laravel support policy",
          "url": "https://laravel.com/docs/13.x/releases#support-policy"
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
      "@id": "https://velella.sh/offing/rules/php.package.laravel.framework-12.end-of-support.html#faq",
      "url": "https://velella.sh/offing/rules/php.package.laravel.framework-12.end-of-support.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:composer/laravel/framework?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Scheduled end of life as of 2027-02-24. Affected versions: vers:composer/>=12.0.0|\u003c13.0.0-0. Source: Laravel support policy (https://laravel.com/docs/13.x/releases#support-policy)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:composer/laravel/framework?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:composer/laravel/framework."
          }
        }
      ]
    }
  ]
}
</script>
