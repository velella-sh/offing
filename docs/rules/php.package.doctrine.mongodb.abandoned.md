---
title: "doctrine/mongodb is abandoned — dates, impact, migration"
description: "Packagist marks doctrine/mongodb as abandoned and no longer maintained."
layout: doc
permalink: "/rules/php.package.doctrine.mongodb.abandoned.html"
canonical_url: "https://velella.sh/offing/rules/php.package.doctrine.mongodb.abandoned.html"
image: "/assets/og/php.package.doctrine.mongodb.abandoned.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/php.package.doctrine.mongodb.abandoned.json"
---

# doctrine/mongodb is abandoned

**Deprecated.** The source gives no day. Source: [doctrine/mongodb on Packagist](https://packagist.org/packages/doctrine/mongodb).

Check a version:

```bash
offing check pkg:composer/doctrine/mongodb
```

Packagist marks doctrine/mongodb as abandoned and no longer maintained.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | high |
| Ecosystem | `php` |
| Component | `pkg:composer/doctrine/mongodb` |
| Affected versions | `vers:composer/*` |
| Date from the source | The source gives no day |
| Evidence last seen | 2026-12-06 |
| Reviewed | 2026-12-06 by claude-agent, drafted by the `php-2` importer |
| Review due | 2027-03-06 (90 days after the last review) |
| Rule ID | `php.package.doctrine.mongodb.abandoned` |

## Sources

- [doctrine/mongodb on Packagist](https://packagist.org/packages/doctrine/mongodb) (accessed 2026-12-06)
- [doctrine/mongodb Composer metadata](https://repo.packagist.org/p2/doctrine/mongodb.json) (accessed 2026-12-06)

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

This page is generated from [`registry/php.json`](https://github.com/velella-sh/offing/blob/main/registry/php.json), rule `php.package.doctrine.mongodb.abandoned`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/php.package.doctrine.mongodb.abandoned.html",
      "url": "https://velella.sh/offing/rules/php.package.doctrine.mongodb.abandoned.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/php.package.doctrine.mongodb.abandoned.html",
      "headline": "doctrine/mongodb is abandoned — dates, impact, migration",
      "description": "Packagist marks doctrine/mongodb as abandoned and no longer maintained.",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "deprecated",
        "php",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "doctrine/mongodb is abandoned",
        "identifier": "pkg:composer/doctrine/mongodb"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "doctrine/mongodb on Packagist",
          "url": "https://packagist.org/packages/doctrine/mongodb"
        },
        {
          "@type": "CreativeWork",
          "name": "doctrine/mongodb Composer metadata",
          "url": "https://repo.packagist.org/p2/doctrine/mongodb.json"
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
      "@id": "https://velella.sh/offing/rules/php.package.doctrine.mongodb.abandoned.html#faq",
      "url": "https://velella.sh/offing/rules/php.package.doctrine.mongodb.abandoned.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:composer/doctrine/mongodb?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:composer/*. Source: doctrine/mongodb on Packagist (https://packagist.org/packages/doctrine/mongodb)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:composer/doctrine/mongodb?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:composer/doctrine/mongodb."
          }
        }
      ]
    }
  ]
}
</script>
