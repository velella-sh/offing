---
title: "sensiolabs/security-checker is abandoned — dates, impact, migration"
description: "Packagist marks sensiolabs/security-checker as abandoned and no longer maintained, and the author points to https://github.com/fabpot/local-php-security-checker."
layout: doc
permalink: "/rules/php.package.sensiolabs.security-checker.abandoned.html"
canonical_url: "https://velella.sh/offing/rules/php.package.sensiolabs.security-checker.abandoned.html"
image: "/assets/og/php.package.sensiolabs.security-checker.abandoned.svg"
review_date: "2026-12-05"
last_modified_at: "2026-12-05"
json_twin: "/rules/php.package.sensiolabs.security-checker.abandoned.json"
---

# sensiolabs/security-checker is abandoned

**Deprecated.** The source gives no day. Replacement: https://github.com/fabpot/local-php-security-checker. Source: [sensiolabs/security-checker on Packagist](https://packagist.org/packages/sensiolabs/security-checker).

Check a version:

```bash
offing check pkg:composer/sensiolabs/security-checker
```

Packagist marks sensiolabs/security-checker as abandoned and no longer maintained, and the author points to https://github.com/fabpot/local-php-security-checker.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | high |
| Ecosystem | `php` |
| Component | `pkg:composer/sensiolabs/security-checker` |
| Affected versions | `vers:composer/*` |
| Date from the source | The source gives no day |
| Replacement | https://github.com/fabpot/local-php-security-checker |
| Evidence last seen | 2026-10-20 |
| Reviewed | 2026-12-05 by codex-agent |
| Review due | 2027-03-05 (90 days after the last review) |
| Rule ID | `php.package.sensiolabs.security-checker.abandoned` |

## Sources

- [sensiolabs/security-checker on Packagist](https://packagist.org/packages/sensiolabs/security-checker) (accessed 2026-12-05)
- [sensiolabs/security-checker Composer metadata](https://repo.packagist.org/p2/sensiolabs/security-checker.json) (accessed 2026-10-20)
- [SensioLabs retirement and Symfony CLI instructions](https://github.com/sensiolabs/security-checker/blob/master/README.md) (accessed 2026-12-05)
- [SensioLabs Security Checker publisher's retirement notice](https://github.com/sensiolabs/security-checker/blob/789ae9a586bef6ec8261cad09c771627e57d13c2/README.md) (accessed 2026-12-05)

## Migration

**Constraints**

- Keep composer.json and composer.lock consistent after removing sensiolabs/security-checker, and check that no other package still requires it.
- Preserve existing behavior while replacing the abandoned package; review its public API usage before choosing a replacement.

**Steps**

1. **Replace the abandoned package.** Remove sensiolabs/security-checker from composer.json and adopt the tool the author points to (https://github.com/fabpot/local-php-security-checker), then run `composer update`.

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

This page is generated from [`registry/php.json`](https://github.com/velella-sh/offing/blob/main/registry/php.json), rule `php.package.sensiolabs.security-checker.abandoned`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/php.package.sensiolabs.security-checker.abandoned.html",
      "url": "https://velella.sh/offing/rules/php.package.sensiolabs.security-checker.abandoned.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/php.package.sensiolabs.security-checker.abandoned.html",
      "headline": "sensiolabs/security-checker is abandoned — dates, impact, migration",
      "description": "Packagist marks sensiolabs/security-checker as abandoned and no longer maintained, and the author points to https://github.com/fabpot/local-php-security-checker.",
      "inLanguage": "en",
      "dateModified": "2026-12-05",
      "keywords": [
        "deprecated",
        "php",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "sensiolabs/security-checker is abandoned",
        "identifier": "pkg:composer/sensiolabs/security-checker"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "sensiolabs/security-checker on Packagist",
          "url": "https://packagist.org/packages/sensiolabs/security-checker"
        },
        {
          "@type": "CreativeWork",
          "name": "sensiolabs/security-checker Composer metadata",
          "url": "https://repo.packagist.org/p2/sensiolabs/security-checker.json"
        },
        {
          "@type": "CreativeWork",
          "name": "SensioLabs retirement and Symfony CLI instructions",
          "url": "https://github.com/sensiolabs/security-checker/blob/master/README.md"
        },
        {
          "@type": "CreativeWork",
          "name": "SensioLabs Security Checker publisher's retirement notice",
          "url": "https://github.com/sensiolabs/security-checker/blob/789ae9a586bef6ec8261cad09c771627e57d13c2/README.md"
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
      "@id": "https://velella.sh/offing/rules/php.package.sensiolabs.security-checker.abandoned.html#faq",
      "url": "https://velella.sh/offing/rules/php.package.sensiolabs.security-checker.abandoned.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:composer/sensiolabs/security-checker?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:composer/*. Source: sensiolabs/security-checker on Packagist (https://packagist.org/packages/sensiolabs/security-checker)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:composer/sensiolabs/security-checker?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "https://github.com/fabpot/local-php-security-checker"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:composer/sensiolabs/security-checker?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:composer/sensiolabs/security-checker."
          }
        }
      ]
    }
  ]
}
</script>
