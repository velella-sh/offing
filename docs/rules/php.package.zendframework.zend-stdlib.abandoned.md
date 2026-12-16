---
title: "zendframework/zend-stdlib is abandoned — dates, impact, migration"
description: "Packagist marks zendframework/zend-stdlib as abandoned and no longer maintained, and the author suggests using laminas/laminas-stdlib instead."
layout: doc
permalink: "/rules/php.package.zendframework.zend-stdlib.abandoned.html"
canonical_url: "https://velella.sh/offing/rules/php.package.zendframework.zend-stdlib.abandoned.html"
image: "/assets/og/php.package.zendframework.zend-stdlib.abandoned.svg"
review_date: "2026-12-05"
last_modified_at: "2026-12-05"
json_twin: "/rules/php.package.zendframework.zend-stdlib.abandoned.json"
---

# zendframework/zend-stdlib is abandoned

**Deprecated** as of 2019-12-31. Replacement: laminas/laminas-stdlib. Source: [zendframework/zend-stdlib on Packagist](https://packagist.org/packages/zendframework/zend-stdlib).

Check a version:

```bash
offing check pkg:composer/zendframework/zend-stdlib
```

Packagist marks zendframework/zend-stdlib as abandoned and no longer maintained, and the author suggests using laminas/laminas-stdlib instead. The Laminas Project announced that Zend Framework packages were archived and marked abandoned on Packagist when the project moved to Laminas.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | high |
| Ecosystem | `php` |
| Component | `pkg:composer/zendframework/zend-stdlib` |
| Affected versions | `vers:composer/*` |
| Date from the source | 2019-12-31 |
| Replacement | laminas/laminas-stdlib |
| Evidence last seen | 2026-10-19 |
| Reviewed | 2026-12-05 by arminazimi |
| Review due | 2027-03-05 (90 days after the last review) |
| Rule ID | `php.package.zendframework.zend-stdlib.abandoned` |

## Sources

- [zendframework/zend-stdlib on Packagist](https://packagist.org/packages/zendframework/zend-stdlib) (accessed 2026-12-05)
- [Endings and Beginnings: Goodbye, and Please Welcome the Laminas Project!](https://www.zendframework.com/blog/2020-01-24-laminas-launch.html) (accessed 2026-10-19)

## Migration

**Constraints**

- Preserve array and parameter helper behavior while moving from Zend\Stdlib to Laminas\Stdlib.
- Keep composer.json, composer.lock, and any package that still requires zendframework/zend-stdlib consistent after the replacement.

**Steps**

1. **Replace the dependency.** Remove zendframework/zend-stdlib from composer.json and require laminas/laminas-stdlib, then run `composer update`.
2. **Migrate Zend\Stdlib usages.** Replace reported Zend\Stdlib use statements, ArrayUtils calls, and Parameters constructors with the Laminas\Stdlib equivalents.

**Verification**

- `composer validate && composer show laminas/laminas-stdlib`: Confirm the Composer project is valid and laminas/laminas-stdlib is installed.
- `composer validate && vendor/bin/phpunit`: Validate the Composer project and run the PHPUnit suite with the replacement package.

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

This page is generated from [`registry/php.json`](https://github.com/velella-sh/offing/blob/main/registry/php.json), rule `php.package.zendframework.zend-stdlib.abandoned`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/php.package.zendframework.zend-stdlib.abandoned.html",
      "url": "https://velella.sh/offing/rules/php.package.zendframework.zend-stdlib.abandoned.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/php.package.zendframework.zend-stdlib.abandoned.html",
      "headline": "zendframework/zend-stdlib is abandoned — dates, impact, migration",
      "description": "Packagist marks zendframework/zend-stdlib as abandoned and no longer maintained, and the author suggests using laminas/laminas-stdlib instead.",
      "inLanguage": "en",
      "dateModified": "2026-12-05",
      "keywords": [
        "deprecated",
        "php",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "zendframework/zend-stdlib is abandoned",
        "identifier": "pkg:composer/zendframework/zend-stdlib"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "zendframework/zend-stdlib on Packagist",
          "url": "https://packagist.org/packages/zendframework/zend-stdlib"
        },
        {
          "@type": "CreativeWork",
          "name": "Endings and Beginnings: Goodbye, and Please Welcome the Laminas Project!",
          "url": "https://www.zendframework.com/blog/2020-01-24-laminas-launch.html"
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
      "@id": "https://velella.sh/offing/rules/php.package.zendframework.zend-stdlib.abandoned.html#faq",
      "url": "https://velella.sh/offing/rules/php.package.zendframework.zend-stdlib.abandoned.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:composer/zendframework/zend-stdlib?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated as of 2019-12-31. Affected versions: vers:composer/*. Source: zendframework/zend-stdlib on Packagist (https://packagist.org/packages/zendframework/zend-stdlib)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:composer/zendframework/zend-stdlib?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "laminas/laminas-stdlib"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:composer/zendframework/zend-stdlib?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:composer/zendframework/zend-stdlib."
          }
        }
      ]
    }
  ]
}
</script>
