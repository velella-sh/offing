---
title: "zendframework/zend-cache is abandoned — dates, impact, migration"
description: "Packagist marks zendframework/zend-cache as abandoned and no longer maintained, and the author suggests using laminas/laminas-cache instead."
layout: doc
permalink: "/rules/php.package.zendframework.zend-cache.abandoned.html"
canonical_url: "https://velella.sh/offing/rules/php.package.zendframework.zend-cache.abandoned.html"
image: "/assets/og/php.package.zendframework.zend-cache.abandoned.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/php.package.zendframework.zend-cache.abandoned.json"
---

# zendframework/zend-cache is abandoned

**Deprecated.** The source gives no day. Replacement: laminas/laminas-cache. Source: [zendframework/zend-cache on Packagist](https://packagist.org/packages/zendframework/zend-cache).

Check a version:

```bash
offing check pkg:composer/zendframework/zend-cache
```

Packagist marks zendframework/zend-cache as abandoned and no longer maintained, and the author suggests using laminas/laminas-cache instead.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | high |
| Ecosystem | `php` |
| Component | `pkg:composer/zendframework/zend-cache` |
| Affected versions | `vers:composer/*` |
| Date from the source | The source gives no day |
| Replacement | laminas/laminas-cache |
| Evidence last seen | 2026-12-06 |
| Reviewed | 2026-12-06 by claude-agent, drafted by the `php-2` importer |
| Review due | 2027-03-06 (90 days after the last review) |
| Rule ID | `php.package.zendframework.zend-cache.abandoned` |

## Sources

- [zendframework/zend-cache on Packagist](https://packagist.org/packages/zendframework/zend-cache) (accessed 2026-12-06)
- [zendframework/zend-cache Composer metadata](https://repo.packagist.org/p2/zendframework/zend-cache.json) (accessed 2026-12-06)

## Detected by

The `php` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Same ecosystem

- [24slides/laravel-saml2 is abandoned](php.package.24slides.laravel-saml2.abandoned.html)
- [acquia/memcache-settings is abandoned](php.package.acquia.memcache-settings.abandoned.html)
- [alleyinteractive/wp-command-palette is abandoned](php.package.alleyinteractive.wp-command-palette.abandoned.html)
- [apache/log4php is abandoned](php.package.apache.log4php.abandoned.html)
- [appwrite/php-clamav is abandoned](php.package.appwrite.php-clamav.abandoned.html)
- [aptoma/twig-markdown is abandoned](php.package.aptoma.twig-markdown.abandoned.html)
- [authy/php is abandoned](php.package.authy.php.abandoned.html)
- [automattic/wp-feature-api is abandoned](php.package.automattic.wp-feature-api.abandoned.html)


## Data

This page is generated from [`registry/php.json`](https://github.com/velella-sh/offing/blob/main/registry/php.json), rule `php.package.zendframework.zend-cache.abandoned`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/php.package.zendframework.zend-cache.abandoned.html",
      "url": "https://velella.sh/offing/rules/php.package.zendframework.zend-cache.abandoned.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/php.package.zendframework.zend-cache.abandoned.html",
      "headline": "zendframework/zend-cache is abandoned — dates, impact, migration",
      "description": "Packagist marks zendframework/zend-cache as abandoned and no longer maintained, and the author suggests using laminas/laminas-cache instead.",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "deprecated",
        "php",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "zendframework/zend-cache is abandoned",
        "identifier": "pkg:composer/zendframework/zend-cache"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "zendframework/zend-cache on Packagist",
          "url": "https://packagist.org/packages/zendframework/zend-cache"
        },
        {
          "@type": "CreativeWork",
          "name": "zendframework/zend-cache Composer metadata",
          "url": "https://repo.packagist.org/p2/zendframework/zend-cache.json"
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
      "@id": "https://velella.sh/offing/rules/php.package.zendframework.zend-cache.abandoned.html#faq",
      "url": "https://velella.sh/offing/rules/php.package.zendframework.zend-cache.abandoned.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:composer/zendframework/zend-cache?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:composer/*. Source: zendframework/zend-cache on Packagist (https://packagist.org/packages/zendframework/zend-cache)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:composer/zendframework/zend-cache?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "laminas/laminas-cache"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:composer/zendframework/zend-cache?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:composer/zendframework/zend-cache."
          }
        }
      ]
    }
  ]
}
</script>
