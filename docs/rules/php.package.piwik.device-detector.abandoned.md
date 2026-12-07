---
title: "piwik/device-detector is abandoned — dates, impact, migration"
description: "Packagist marks piwik/device-detector as abandoned and no longer maintained, and the author suggests using matomo/device-detector instead."
layout: doc
permalink: "/rules/php.package.piwik.device-detector.abandoned.html"
canonical_url: "https://velella.sh/offing/rules/php.package.piwik.device-detector.abandoned.html"
image: "/assets/og/php.package.piwik.device-detector.abandoned.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/php.package.piwik.device-detector.abandoned.json"
---

# piwik/device-detector is abandoned

**Deprecated.** The source gives no day. Replacement: matomo/device-detector. Source: [piwik/device-detector on Packagist](https://packagist.org/packages/piwik/device-detector).

Check a version:

```bash
offing check pkg:composer/piwik/device-detector
```

Packagist marks piwik/device-detector as abandoned and no longer maintained, and the author suggests using matomo/device-detector instead.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | high |
| Ecosystem | `php` |
| Component | `pkg:composer/piwik/device-detector` |
| Affected versions | `vers:composer/*` |
| Date from the source | The source gives no day |
| Replacement | matomo/device-detector |
| Evidence last seen | 2026-12-06 |
| Reviewed | 2026-12-06 by claude-agent, drafted by the `php-2` importer |
| Review due | 2027-03-06 (90 days after the last review) |
| Rule ID | `php.package.piwik.device-detector.abandoned` |

## Sources

- [piwik/device-detector on Packagist](https://packagist.org/packages/piwik/device-detector) (accessed 2026-12-06)
- [piwik/device-detector Composer metadata](https://repo.packagist.org/p2/piwik/device-detector.json) (accessed 2026-12-06)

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

This page is generated from [`registry/php.json`](https://github.com/velella-sh/offing/blob/main/registry/php.json), rule `php.package.piwik.device-detector.abandoned`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/php.package.piwik.device-detector.abandoned.html",
      "url": "https://velella.sh/offing/rules/php.package.piwik.device-detector.abandoned.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/php.package.piwik.device-detector.abandoned.html",
      "headline": "piwik/device-detector is abandoned — dates, impact, migration",
      "description": "Packagist marks piwik/device-detector as abandoned and no longer maintained, and the author suggests using matomo/device-detector instead.",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "deprecated",
        "php",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "piwik/device-detector is abandoned",
        "identifier": "pkg:composer/piwik/device-detector"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "piwik/device-detector on Packagist",
          "url": "https://packagist.org/packages/piwik/device-detector"
        },
        {
          "@type": "CreativeWork",
          "name": "piwik/device-detector Composer metadata",
          "url": "https://repo.packagist.org/p2/piwik/device-detector.json"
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
      "@id": "https://velella.sh/offing/rules/php.package.piwik.device-detector.abandoned.html#faq",
      "url": "https://velella.sh/offing/rules/php.package.piwik.device-detector.abandoned.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:composer/piwik/device-detector?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:composer/*. Source: piwik/device-detector on Packagist (https://packagist.org/packages/piwik/device-detector)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:composer/piwik/device-detector?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "matomo/device-detector"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:composer/piwik/device-detector?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:composer/piwik/device-detector."
          }
        }
      ]
    }
  ]
}
</script>
