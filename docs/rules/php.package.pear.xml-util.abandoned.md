---
title: "pear/xml_util is abandoned — dates, impact, migration"
description: "Packagist marks pear/xml_util as abandoned and no longer maintained."
layout: doc
permalink: "/rules/php.package.pear.xml-util.abandoned.html"
canonical_url: "https://velella.sh/offing/rules/php.package.pear.xml-util.abandoned.html"
image: "/assets/og/php.package.pear.xml-util.abandoned.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/php.package.pear.xml-util.abandoned.json"
---

# pear/xml_util is abandoned

**Deprecated.** The source gives no day. Source: [pear/xml_util on Packagist](https://packagist.org/packages/pear/xml_util).

Check a version:

```bash
offing check pkg:composer/pear/xml_util
```

Packagist marks pear/xml_util as abandoned and no longer maintained.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | high |
| Ecosystem | `php` |
| Component | `pkg:composer/pear/xml_util` |
| Affected versions | `vers:composer/*` |
| Date from the source | The source gives no day |
| Evidence last seen | 2026-12-06 |
| Reviewed | 2026-12-06 by claude-agent, drafted by the `php-2` importer |
| Review due | 2027-03-06 (90 days after the last review) |
| Rule ID | `php.package.pear.xml-util.abandoned` |

## Sources

- [pear/xml_util on Packagist](https://packagist.org/packages/pear/xml_util) (accessed 2026-12-06)
- [pear/xml_util Composer metadata](https://repo.packagist.org/p2/pear/xml_util.json) (accessed 2026-12-06)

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

This page is generated from [`registry/php.json`](https://github.com/velella-sh/offing/blob/main/registry/php.json), rule `php.package.pear.xml-util.abandoned`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/php.package.pear.xml-util.abandoned.html",
      "url": "https://velella.sh/offing/rules/php.package.pear.xml-util.abandoned.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/php.package.pear.xml-util.abandoned.html",
      "headline": "pear/xml_util is abandoned — dates, impact, migration",
      "description": "Packagist marks pear/xml_util as abandoned and no longer maintained.",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "deprecated",
        "php",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "pear/xml_util is abandoned",
        "identifier": "pkg:composer/pear/xml_util"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "pear/xml_util on Packagist",
          "url": "https://packagist.org/packages/pear/xml_util"
        },
        {
          "@type": "CreativeWork",
          "name": "pear/xml_util Composer metadata",
          "url": "https://repo.packagist.org/p2/pear/xml_util.json"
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
      "@id": "https://velella.sh/offing/rules/php.package.pear.xml-util.abandoned.html#faq",
      "url": "https://velella.sh/offing/rules/php.package.pear.xml-util.abandoned.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:composer/pear/xml_util?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:composer/*. Source: pear/xml_util on Packagist (https://packagist.org/packages/pear/xml_util)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:composer/pear/xml_util?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:composer/pear/xml_util."
          }
        }
      ]
    }
  ]
}
</script>
