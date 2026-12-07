---
title: "shish/safe is abandoned — dates, impact, migration"
description: "Packagist marks shish/safe as abandoned and no longer maintained."
layout: doc
permalink: "/rules/php.package.shish.safe.abandoned.html"
canonical_url: "https://velella.sh/offing/rules/php.package.shish.safe.abandoned.html"
image: "/assets/og/php.package.shish.safe.abandoned.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/php.package.shish.safe.abandoned.json"
---

# shish/safe is abandoned

**Deprecated.** The source gives no day. Source: [shish/safe on Packagist](https://packagist.org/packages/shish/safe).

Check a version:

```bash
offing check pkg:composer/shish/safe
```

Packagist marks shish/safe as abandoned and no longer maintained.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | high |
| Ecosystem | `php` |
| Component | `pkg:composer/shish/safe` |
| Affected versions | `vers:composer/*` |
| Date from the source | The source gives no day |
| Evidence last seen | 2026-12-06 |
| Reviewed | 2026-12-06 by claude-agent, drafted by the `php-2` importer |
| Review due | 2027-03-06 (90 days after the last review) |
| Rule ID | `php.package.shish.safe.abandoned` |

## Sources

- [shish/safe on Packagist](https://packagist.org/packages/shish/safe) (accessed 2026-12-06)
- [shish/safe Composer metadata](https://repo.packagist.org/p2/shish/safe.json) (accessed 2026-12-06)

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

This page is generated from [`registry/php.json`](https://github.com/velella-sh/offing/blob/main/registry/php.json), rule `php.package.shish.safe.abandoned`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/php.package.shish.safe.abandoned.html",
      "url": "https://velella.sh/offing/rules/php.package.shish.safe.abandoned.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/php.package.shish.safe.abandoned.html",
      "headline": "shish/safe is abandoned — dates, impact, migration",
      "description": "Packagist marks shish/safe as abandoned and no longer maintained.",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "deprecated",
        "php",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "shish/safe is abandoned",
        "identifier": "pkg:composer/shish/safe"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "shish/safe on Packagist",
          "url": "https://packagist.org/packages/shish/safe"
        },
        {
          "@type": "CreativeWork",
          "name": "shish/safe Composer metadata",
          "url": "https://repo.packagist.org/p2/shish/safe.json"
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
      "@id": "https://velella.sh/offing/rules/php.package.shish.safe.abandoned.html#faq",
      "url": "https://velella.sh/offing/rules/php.package.shish.safe.abandoned.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:composer/shish/safe?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:composer/*. Source: shish/safe on Packagist (https://packagist.org/packages/shish/safe)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:composer/shish/safe?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:composer/shish/safe."
          }
        }
      ]
    }
  ]
}
</script>
