---
title: "laragear/webauthn is abandoned — dates, impact, migration"
description: "Packagist marks laragear/webauthn as abandoned and no longer maintained, and the author suggests using laravel/passkeys instead."
layout: doc
permalink: "/rules/php.package.laragear.webauthn.abandoned.html"
canonical_url: "https://velella.sh/offing/rules/php.package.laragear.webauthn.abandoned.html"
image: "/assets/og/php.package.laragear.webauthn.abandoned.svg"
review_date: "2026-12-09"
last_modified_at: "2026-12-09"
json_twin: "/rules/php.package.laragear.webauthn.abandoned.json"
---

# laragear/webauthn is abandoned

**Deprecated.** The source gives no day. Replacement: laravel/passkeys. Source: [laragear/webauthn official Packagist package metadata](https://packagist.org/packages/laragear/webauthn.json).

Check a version:

```bash
offing check pkg:composer/laragear/webauthn
```

Packagist marks laragear/webauthn as abandoned and no longer maintained, and the author suggests using laravel/passkeys instead.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | high |
| Ecosystem | `php` |
| Component | `pkg:composer/laragear/webauthn` |
| Affected versions | `vers:composer/*` |
| Date from the source | The source gives no day |
| Replacement | laravel/passkeys |
| Evidence last seen | 2026-12-06 |
| Reviewed | 2026-12-09 by ebb-gates@6, drafted by the `php-2` importer |
| Review due | 2027-03-09 (90 days after the last review) |
| Rule ID | `php.package.laragear.webauthn.abandoned` |

## Sources

- [laragear/webauthn official Packagist package metadata](https://packagist.org/packages/laragear/webauthn.json) (accessed 2026-12-09)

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

This page is generated from [`registry/php.json`](https://github.com/velella-sh/offing/blob/main/registry/php.json), rule `php.package.laragear.webauthn.abandoned`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/php.package.laragear.webauthn.abandoned.html",
      "url": "https://velella.sh/offing/rules/php.package.laragear.webauthn.abandoned.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/php.package.laragear.webauthn.abandoned.html",
      "headline": "laragear/webauthn is abandoned — dates, impact, migration",
      "description": "Packagist marks laragear/webauthn as abandoned and no longer maintained, and the author suggests using laravel/passkeys instead.",
      "inLanguage": "en",
      "dateModified": "2026-12-09",
      "keywords": [
        "deprecated",
        "php",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "laragear/webauthn is abandoned",
        "identifier": "pkg:composer/laragear/webauthn"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "laragear/webauthn official Packagist package metadata",
          "url": "https://packagist.org/packages/laragear/webauthn.json"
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
      "@id": "https://velella.sh/offing/rules/php.package.laragear.webauthn.abandoned.html#faq",
      "url": "https://velella.sh/offing/rules/php.package.laragear.webauthn.abandoned.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:composer/laragear/webauthn?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:composer/*. Source: laragear/webauthn official Packagist package metadata (https://packagist.org/packages/laragear/webauthn.json)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:composer/laragear/webauthn?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "laravel/passkeys"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:composer/laragear/webauthn?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:composer/laragear/webauthn."
          }
        }
      ]
    }
  ]
}
</script>
