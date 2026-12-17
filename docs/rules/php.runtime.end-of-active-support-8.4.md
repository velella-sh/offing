---
title: "PHP 8.4 active support ends on 2026-12-31 — dates, impact, migration"
description: "The PHP supported versions table schedules the end of active support for PHP 8.4 on 2026-12-31. After that date the branch receives security fixes only until 2028-12-31."
layout: doc
permalink: "/rules/php.runtime.end-of-active-support-8.4.html"
canonical_url: "https://velella.sh/offing/rules/php.runtime.end-of-active-support-8.4.html"
image: "/assets/og/php.runtime.end-of-active-support-8.4.svg"
review_date: "2026-12-13"
last_modified_at: "2026-12-13"
json_twin: "/rules/php.runtime.end-of-active-support-8.4.json"
---

# PHP 8.4 active support ends on 2026-12-31

**End of active support** as of 2026-12-31. Replacement: PHP 8.5 or later. Source: [PHP supported versions](https://www.php.net/supported-versions.php).

Check a version:

```bash
offing check pkg:generic/php
```

The PHP supported versions table schedules the end of active support for PHP 8.4 on 2026-12-31. After that date the branch receives security fixes only until 2028-12-31.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of active support |
| Severity | low |
| Ecosystem | `php` |
| Component | `pkg:generic/php` |
| Affected versions | `vers:semver/>=8.4.0\|<8.5.0` |
| Date from the source | 2026-12-31 |
| Replacement | PHP 8.5 or later |
| Evidence last seen | 2026-11-15 |
| Reviewed | 2026-12-13 by ebb-gates@15 |
| Review due | 2027-03-13 (90 days after the last review) |
| Rule ID | `php.runtime.end-of-active-support-8.4` |

## Sources

- [PHP supported versions](https://www.php.net/supported-versions.php) (accessed 2026-12-13)
- [PHP unsupported branches](https://www.php.net/eol.php) (accessed 2026-12-13)

## Migration

**Constraints**

- Keep .php-version, .tool-versions, composer.json require.php and config.platform.php, composer.lock platform.php, CI matrices, and container images on one supported PHP release line.
- Confirm Composer packages and extensions build on the target PHP and reinstall dependencies after changing the runtime.

**Steps**

1. **Raise the PHP version.** Change the reported declaration from PHP 8.4 to a supported release (see the replacement), using the project's existing version manager.
2. **Align other PHP version surfaces.** Update CI setup-php versions, Dockerfile `php:` images, composer.json require.php and config.platform.php, and composer.lock platform.php so they agree.

**Verification**

- `php --version`: Confirm the active runtime is the intended release.
- `composer validate && composer install`: Validate and reinstall dependencies on the new PHP.
- `composer validate && vendor/bin/phpunit`: Validate the Composer project and run the PHPUnit suite on the new PHP.

## Detected by

The `php` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [PHP 8.2 active support ended on 2024-12-31](php.runtime.end-of-active-support-8.2.html)
- [PHP 8.3 active support ended on 2025-12-31](php.runtime.end-of-active-support-8.3.html)
- [PHP 8.5 active support ends on 2027-12-31](php.runtime.end-of-active-support-8.5.html)
- [PHP 7.0 is end-of-life](php.runtime.eol-7.0.html)
- [PHP 7.1 is end-of-life](php.runtime.eol-7.1.html)
- [PHP 7.2 is end-of-life](php.runtime.eol-7.2.html)
- [PHP 7.3 is end-of-life](php.runtime.eol-7.3.html)
- [PHP 7.4 is end-of-life](php.runtime.eol-7.4.html)
- [PHP 8.0 is end-of-life](php.runtime.eol-8.0.html)
- [PHP 8.1 is end-of-life](php.runtime.eol-8.1.html)
- [PHP 8.2 reaches end of security support on 2026-12-31](php.runtime.eol-8.2.html)
- [PHP 8.3 reaches end of security support on 2027-12-31](php.runtime.eol-8.3.html)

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

This page is generated from [`registry/php.json`](https://github.com/velella-sh/offing/blob/main/registry/php.json), rule `php.runtime.end-of-active-support-8.4`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/php.runtime.end-of-active-support-8.4.html",
      "url": "https://velella.sh/offing/rules/php.runtime.end-of-active-support-8.4.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/php.runtime.end-of-active-support-8.4.html",
      "headline": "PHP 8.4 active support ends on 2026-12-31 — dates, impact, migration",
      "description": "The PHP supported versions table schedules the end of active support for PHP 8.4 on 2026-12-31. After that date the branch receives security fixes only until 2028-12-31.",
      "inLanguage": "en",
      "dateModified": "2026-12-13",
      "keywords": [
        "end-of-active-support",
        "php",
        "low"
      ],
      "about": {
        "@type": "Thing",
        "name": "PHP 8.4 active support ends on 2026-12-31",
        "identifier": "pkg:generic/php"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "PHP supported versions",
          "url": "https://www.php.net/supported-versions.php"
        },
        {
          "@type": "CreativeWork",
          "name": "PHP unsupported branches",
          "url": "https://www.php.net/eol.php"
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
      "@id": "https://velella.sh/offing/rules/php.runtime.end-of-active-support-8.4.html#faq",
      "url": "https://velella.sh/offing/rules/php.runtime.end-of-active-support-8.4.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:generic/php?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of active support as of 2026-12-31. Affected versions: vers:semver/>=8.4.0|\u003c8.5.0. Source: PHP supported versions (https://www.php.net/supported-versions.php)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:generic/php?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "PHP 8.5 or later"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:generic/php?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:generic/php."
          }
        }
      ]
    }
  ]
}
</script>
