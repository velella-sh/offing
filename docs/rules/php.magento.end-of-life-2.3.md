---
title: "Magento Open Source 2.3 end of support — dates, impact, migration"
description: "The maintainer's documentation notice confirms that the 2.3 release line reached end of support and supplies no date."
layout: doc
permalink: "/rules/php.magento.end-of-life-2.3.html"
canonical_url: "https://velella.sh/offing/rules/php.magento.end-of-life-2.3.html"
image: "/assets/og/php.magento.end-of-life-2.3.svg"
review_date: "2026-12-20"
last_modified_at: "2026-12-20"
json_twin: "/rules/php.magento.end-of-life-2.3.json"
---

# Magento Open Source 2.3 end of support

**End of support.** The source gives no day. Source: [Adobe Commerce and Magento Open Source 2.3 documentation notice](https://raw.githubusercontent.com/magento/devdocs/master/README.md).

Check a version:

```bash
offing check pkg:github/magento/magento2
```

The maintainer's documentation notice confirms that the 2.3 release line reached end of support and supplies no date.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of support |
| Severity | high |
| Ecosystem | `php` |
| Component | `pkg:github/magento/magento2` |
| Affected versions | `vers:semver/>=2.3.0\|<2.4.0-0` |
| Date from the source | The source gives no day |
| Evidence last seen | 2026-12-20 |
| Reviewed | 2026-12-20 by ebb-gates@31, drafted by the `dev-tools` importer |
| Review due | 2027-03-20 (90 days after the last review) |
| Rule ID | `php.magento.end-of-life-2.3` |

## Sources

- [Adobe Commerce and Magento Open Source 2.3 documentation notice](https://raw.githubusercontent.com/magento/devdocs/master/README.md) (accessed 2026-12-20)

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

This page is generated from [`registry/php.json`](https://github.com/velella-sh/offing/blob/main/registry/php.json), rule `php.magento.end-of-life-2.3`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/php.magento.end-of-life-2.3.html",
      "url": "https://velella.sh/offing/rules/php.magento.end-of-life-2.3.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/php.magento.end-of-life-2.3.html",
      "headline": "Magento Open Source 2.3 end of support — dates, impact, migration",
      "description": "The maintainer's documentation notice confirms that the 2.3 release line reached end of support and supplies no date.",
      "inLanguage": "en",
      "dateModified": "2026-12-20",
      "keywords": [
        "end-of-support",
        "php",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "Magento Open Source 2.3 end of support",
        "identifier": "pkg:github/magento/magento2"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Adobe Commerce and Magento Open Source 2.3 documentation notice",
          "url": "https://raw.githubusercontent.com/magento/devdocs/master/README.md"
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
      "@id": "https://velella.sh/offing/rules/php.magento.end-of-life-2.3.html#faq",
      "url": "https://velella.sh/offing/rules/php.magento.end-of-life-2.3.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:github/magento/magento2?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of support. The source gives no day. Affected versions: vers:semver/>=2.3.0|\u003c2.4.0-0. Source: Adobe Commerce and Magento Open Source 2.3 documentation notice (https://raw.githubusercontent.com/magento/devdocs/master/README.md)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:github/magento/magento2?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:github/magento/magento2."
          }
        }
      ]
    }
  ]
}
</script>
