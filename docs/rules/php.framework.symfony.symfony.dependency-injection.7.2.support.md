---
title: "symfony/dependency-injection 7.2 upstream security support ended — dates, impact, migration"
description: "Symfony 7.2 upstream security support has ended for this package."
layout: doc
permalink: "/rules/php.framework.symfony.symfony.dependency-injection.7.2.support.html"
canonical_url: "https://velella.sh/offing/rules/php.framework.symfony.symfony.dependency-injection.7.2.support.html"
image: "/assets/og/php.framework.symfony.symfony.dependency-injection.7.2.support.svg"
review_date: "2026-12-20"
last_modified_at: "2026-12-20"
json_twin: "/rules/php.framework.symfony.symfony.dependency-injection.7.2.support.json"
---

# symfony/dependency-injection 7.2 upstream security support ended

**End of support** as of 2025-07-31. Source: [Symfony 7.2 release status JSON](https://symfony.com/releases/7.2.json).

Check a version:

```bash
offing check pkg:composer/symfony/dependency-injection
```

Symfony 7.2 upstream security support has ended for this package.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of support |
| Severity | high |
| Ecosystem | `php` |
| Component | `pkg:composer/symfony/dependency-injection` |
| Affected versions | `vers:composer/>=7.2.0\|<7.3.0-0` |
| Date from the source | 2025-07-31 |
| Evidence last seen | 2026-12-20 |
| Reviewed | 2026-12-20 by ebb-gates@28, drafted by the `framework-symfony` importer |
| Review due | 2027-03-20 (90 days after the last review) |
| Rule ID | `php.framework.symfony.symfony.dependency-injection.7.2.support` |

## Sources

- [Symfony 7.2 release status JSON](https://symfony.com/releases/7.2.json) (accessed 2026-12-20)
- [Symfony 7.2.9 Composer manifest](https://raw.githubusercontent.com/symfony/symfony/v7.2.9/composer.json) (accessed 2026-12-20)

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

This page is generated from [`registry/php.json`](https://github.com/velella-sh/offing/blob/main/registry/php.json), rule `php.framework.symfony.symfony.dependency-injection.7.2.support`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/php.framework.symfony.symfony.dependency-injection.7.2.support.html",
      "url": "https://velella.sh/offing/rules/php.framework.symfony.symfony.dependency-injection.7.2.support.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/php.framework.symfony.symfony.dependency-injection.7.2.support.html",
      "headline": "symfony/dependency-injection 7.2 upstream security support ended — dates, impact, migration",
      "description": "Symfony 7.2 upstream security support has ended for this package.",
      "inLanguage": "en",
      "dateModified": "2026-12-20",
      "keywords": [
        "end-of-support",
        "php",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "symfony/dependency-injection 7.2 upstream security support ended",
        "identifier": "pkg:composer/symfony/dependency-injection"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Symfony 7.2 release status JSON",
          "url": "https://symfony.com/releases/7.2.json"
        },
        {
          "@type": "CreativeWork",
          "name": "Symfony 7.2.9 Composer manifest",
          "url": "https://raw.githubusercontent.com/symfony/symfony/v7.2.9/composer.json"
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
      "@id": "https://velella.sh/offing/rules/php.framework.symfony.symfony.dependency-injection.7.2.support.html#faq",
      "url": "https://velella.sh/offing/rules/php.framework.symfony.symfony.dependency-injection.7.2.support.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:composer/symfony/dependency-injection?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of support as of 2025-07-31. Affected versions: vers:composer/>=7.2.0|\u003c7.3.0-0. Source: Symfony 7.2 release status JSON (https://symfony.com/releases/7.2.json)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:composer/symfony/dependency-injection?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:composer/symfony/dependency-injection."
          }
        }
      ]
    }
  ]
}
</script>
