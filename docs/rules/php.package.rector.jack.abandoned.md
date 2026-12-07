---
title: "rector/jack is abandoned — dates, impact, migration"
description: "Packagist marks rector/jack as abandoned and no longer maintained, and the author suggests using rector/swiss-knife instead."
layout: doc
permalink: "/rules/php.package.rector.jack.abandoned.html"
canonical_url: "https://velella.sh/offing/rules/php.package.rector.jack.abandoned.html"
image: "/assets/og/php.package.rector.jack.abandoned.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/php.package.rector.jack.abandoned.json"
---

# rector/jack is abandoned

**Deprecated.** The source gives no day. Replacement: rector/swiss-knife. Source: [rector/jack on Packagist](https://packagist.org/packages/rector/jack).

Check a version:

```bash
offing check pkg:composer/rector/jack
```

Packagist marks rector/jack as abandoned and no longer maintained, and the author suggests using rector/swiss-knife instead.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | high |
| Ecosystem | `php` |
| Component | `pkg:composer/rector/jack` |
| Affected versions | `vers:composer/*` |
| Date from the source | The source gives no day |
| Replacement | rector/swiss-knife |
| Evidence last seen | 2026-12-06 |
| Reviewed | 2026-12-06 by claude-agent, drafted by the `php-2` importer |
| Review due | 2027-03-06 (90 days after the last review) |
| Rule ID | `php.package.rector.jack.abandoned` |

## Sources

- [rector/jack on Packagist](https://packagist.org/packages/rector/jack) (accessed 2026-12-06)
- [rector/jack Composer metadata](https://repo.packagist.org/p2/rector/jack.json) (accessed 2026-12-06)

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

This page is generated from [`registry/php.json`](https://github.com/velella-sh/offing/blob/main/registry/php.json), rule `php.package.rector.jack.abandoned`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/php.package.rector.jack.abandoned.html",
      "url": "https://velella.sh/offing/rules/php.package.rector.jack.abandoned.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/php.package.rector.jack.abandoned.html",
      "headline": "rector/jack is abandoned — dates, impact, migration",
      "description": "Packagist marks rector/jack as abandoned and no longer maintained, and the author suggests using rector/swiss-knife instead.",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "deprecated",
        "php",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "rector/jack is abandoned",
        "identifier": "pkg:composer/rector/jack"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "rector/jack on Packagist",
          "url": "https://packagist.org/packages/rector/jack"
        },
        {
          "@type": "CreativeWork",
          "name": "rector/jack Composer metadata",
          "url": "https://repo.packagist.org/p2/rector/jack.json"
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
      "@id": "https://velella.sh/offing/rules/php.package.rector.jack.abandoned.html#faq",
      "url": "https://velella.sh/offing/rules/php.package.rector.jack.abandoned.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:composer/rector/jack?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:composer/*. Source: rector/jack on Packagist (https://packagist.org/packages/rector/jack)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:composer/rector/jack?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "rector/swiss-knife"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:composer/rector/jack?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:composer/rector/jack."
          }
        }
      ]
    }
  ]
}
</script>
