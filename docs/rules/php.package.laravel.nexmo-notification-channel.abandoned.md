---
title: "laravel/nexmo-notification-channel is abandoned — dates, impact, migration"
description: "Packagist marks laravel/nexmo-notification-channel as abandoned and no longer maintained, and the author suggests using laravel/vonage-notification-channel instead."
layout: doc
permalink: "/rules/php.package.laravel.nexmo-notification-channel.abandoned.html"
canonical_url: "https://velella.sh/offing/rules/php.package.laravel.nexmo-notification-channel.abandoned.html"
image: "/assets/og/php.package.laravel.nexmo-notification-channel.abandoned.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/php.package.laravel.nexmo-notification-channel.abandoned.json"
---

# laravel/nexmo-notification-channel is abandoned

**Deprecated.** The source gives no day. Replacement: laravel/vonage-notification-channel. Source: [laravel/nexmo-notification-channel on Packagist](https://packagist.org/packages/laravel/nexmo-notification-channel).

Check a version:

```bash
offing check pkg:composer/laravel/nexmo-notification-channel
```

Packagist marks laravel/nexmo-notification-channel as abandoned and no longer maintained, and the author suggests using laravel/vonage-notification-channel instead.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | high |
| Ecosystem | `php` |
| Component | `pkg:composer/laravel/nexmo-notification-channel` |
| Affected versions | `vers:composer/*` |
| Date from the source | The source gives no day |
| Replacement | laravel/vonage-notification-channel |
| Evidence last seen | 2026-12-06 |
| Reviewed | 2026-12-06 by claude-agent, drafted by the `php-2` importer |
| Review due | 2027-03-06 (90 days after the last review) |
| Rule ID | `php.package.laravel.nexmo-notification-channel.abandoned` |

## Sources

- [laravel/nexmo-notification-channel on Packagist](https://packagist.org/packages/laravel/nexmo-notification-channel) (accessed 2026-12-06)
- [laravel/nexmo-notification-channel Composer metadata](https://repo.packagist.org/p2/laravel/nexmo-notification-channel.json) (accessed 2026-12-06)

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

This page is generated from [`registry/php.json`](https://github.com/velella-sh/offing/blob/main/registry/php.json), rule `php.package.laravel.nexmo-notification-channel.abandoned`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/php.package.laravel.nexmo-notification-channel.abandoned.html",
      "url": "https://velella.sh/offing/rules/php.package.laravel.nexmo-notification-channel.abandoned.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/php.package.laravel.nexmo-notification-channel.abandoned.html",
      "headline": "laravel/nexmo-notification-channel is abandoned — dates, impact, migration",
      "description": "Packagist marks laravel/nexmo-notification-channel as abandoned and no longer maintained, and the author suggests using laravel/vonage-notification-channel instead.",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "deprecated",
        "php",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "laravel/nexmo-notification-channel is abandoned",
        "identifier": "pkg:composer/laravel/nexmo-notification-channel"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "laravel/nexmo-notification-channel on Packagist",
          "url": "https://packagist.org/packages/laravel/nexmo-notification-channel"
        },
        {
          "@type": "CreativeWork",
          "name": "laravel/nexmo-notification-channel Composer metadata",
          "url": "https://repo.packagist.org/p2/laravel/nexmo-notification-channel.json"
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
      "@id": "https://velella.sh/offing/rules/php.package.laravel.nexmo-notification-channel.abandoned.html#faq",
      "url": "https://velella.sh/offing/rules/php.package.laravel.nexmo-notification-channel.abandoned.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:composer/laravel/nexmo-notification-channel?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:composer/*. Source: laravel/nexmo-notification-channel on Packagist (https://packagist.org/packages/laravel/nexmo-notification-channel)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:composer/laravel/nexmo-notification-channel?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "laravel/vonage-notification-channel"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:composer/laravel/nexmo-notification-channel?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:composer/laravel/nexmo-notification-channel."
          }
        }
      ]
    }
  ]
}
</script>
