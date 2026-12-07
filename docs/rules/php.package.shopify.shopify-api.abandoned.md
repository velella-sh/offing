---
title: "shopify/shopify-api is abandoned — dates, impact, migration"
description: "Packagist marks shopify/shopify-api as abandoned and no longer maintained, and the author suggests using shopify/shopify-app-php instead."
layout: doc
permalink: "/rules/php.package.shopify.shopify-api.abandoned.html"
canonical_url: "https://velella.sh/offing/rules/php.package.shopify.shopify-api.abandoned.html"
image: "/assets/og/php.package.shopify.shopify-api.abandoned.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/php.package.shopify.shopify-api.abandoned.json"
---

# shopify/shopify-api is abandoned

**Deprecated.** The source gives no day. Replacement: shopify/shopify-app-php. Source: [shopify/shopify-api on Packagist](https://packagist.org/packages/shopify/shopify-api).

Check a version:

```bash
offing check pkg:composer/shopify/shopify-api
```

Packagist marks shopify/shopify-api as abandoned and no longer maintained, and the author suggests using shopify/shopify-app-php instead.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | high |
| Ecosystem | `php` |
| Component | `pkg:composer/shopify/shopify-api` |
| Affected versions | `vers:composer/*` |
| Date from the source | The source gives no day |
| Replacement | shopify/shopify-app-php |
| Evidence last seen | 2026-12-06 |
| Reviewed | 2026-12-06 by claude-agent, drafted by the `php-2` importer |
| Review due | 2027-03-06 (90 days after the last review) |
| Rule ID | `php.package.shopify.shopify-api.abandoned` |

## Sources

- [shopify/shopify-api on Packagist](https://packagist.org/packages/shopify/shopify-api) (accessed 2026-12-06)
- [shopify/shopify-api Composer metadata](https://repo.packagist.org/p2/shopify/shopify-api.json) (accessed 2026-12-06)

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

This page is generated from [`registry/php.json`](https://github.com/velella-sh/offing/blob/main/registry/php.json), rule `php.package.shopify.shopify-api.abandoned`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/php.package.shopify.shopify-api.abandoned.html",
      "url": "https://velella.sh/offing/rules/php.package.shopify.shopify-api.abandoned.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/php.package.shopify.shopify-api.abandoned.html",
      "headline": "shopify/shopify-api is abandoned — dates, impact, migration",
      "description": "Packagist marks shopify/shopify-api as abandoned and no longer maintained, and the author suggests using shopify/shopify-app-php instead.",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "deprecated",
        "php",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "shopify/shopify-api is abandoned",
        "identifier": "pkg:composer/shopify/shopify-api"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "shopify/shopify-api on Packagist",
          "url": "https://packagist.org/packages/shopify/shopify-api"
        },
        {
          "@type": "CreativeWork",
          "name": "shopify/shopify-api Composer metadata",
          "url": "https://repo.packagist.org/p2/shopify/shopify-api.json"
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
      "@id": "https://velella.sh/offing/rules/php.package.shopify.shopify-api.abandoned.html#faq",
      "url": "https://velella.sh/offing/rules/php.package.shopify.shopify-api.abandoned.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:composer/shopify/shopify-api?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:composer/*. Source: shopify/shopify-api on Packagist (https://packagist.org/packages/shopify/shopify-api)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:composer/shopify/shopify-api?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "shopify/shopify-app-php"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:composer/shopify/shopify-api?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:composer/shopify/shopify-api."
          }
        }
      ]
    }
  ]
}
</script>
