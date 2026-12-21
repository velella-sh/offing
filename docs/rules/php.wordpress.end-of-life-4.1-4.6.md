---
title: "WordPress core 4.1–4.6 end of life — dates, impact, migration"
description: "The WordPress Security Team ended courtesy security updates for the 4.1 through 4.6 release lines in July 2025."
layout: doc
permalink: "/rules/php.wordpress.end-of-life-4.1-4.6.html"
canonical_url: "https://velella.sh/offing/rules/php.wordpress.end-of-life-4.1-4.6.html"
image: "/assets/og/php.wordpress.end-of-life-4.1-4.6.svg"
review_date: "2026-12-20"
last_modified_at: "2026-12-20"
json_twin: "/rules/php.wordpress.end-of-life-4.1-4.6.json"
---

# WordPress core 4.1–4.6 end of life

**End of life** as of 2025-07-31. Source: [WordPress 4.1 through 4.6 security update notice](https://make.wordpress.org/security/2025/06/18/security-updates-will-cease-for-wordpress-versions-4-1-through-4-6/).

Check a version:

```bash
offing check pkg:github/wordpress/wordpress-develop
```

The WordPress Security Team ended courtesy security updates for the 4.1 through 4.6 release lines in July 2025.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of life |
| Severity | high |
| Ecosystem | `php` |
| Component | `pkg:github/wordpress/wordpress-develop` |
| Affected versions | `vers:semver/>=4.1.0\|<4.7.0-0` |
| Date from the source | 2025-07-31 |
| Evidence last seen | 2026-12-20 |
| Reviewed | 2026-12-20 by ebb-gates@31, drafted by the `dev-tools` importer |
| Review due | 2027-03-20 (90 days after the last review) |
| Rule ID | `php.wordpress.end-of-life-4.1-4.6` |

## Sources

- [WordPress 4.1 through 4.6 security update notice](https://make.wordpress.org/security/2025/06/18/security-updates-will-cease-for-wordpress-versions-4-1-through-4-6/) (accessed 2026-12-20)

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

This page is generated from [`registry/php.json`](https://github.com/velella-sh/offing/blob/main/registry/php.json), rule `php.wordpress.end-of-life-4.1-4.6`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/php.wordpress.end-of-life-4.1-4.6.html",
      "url": "https://velella.sh/offing/rules/php.wordpress.end-of-life-4.1-4.6.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/php.wordpress.end-of-life-4.1-4.6.html",
      "headline": "WordPress core 4.1–4.6 end of life — dates, impact, migration",
      "description": "The WordPress Security Team ended courtesy security updates for the 4.1 through 4.6 release lines in July 2025.",
      "inLanguage": "en",
      "dateModified": "2026-12-20",
      "keywords": [
        "end-of-life",
        "php",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "WordPress core 4.1–4.6 end of life",
        "identifier": "pkg:github/wordpress/wordpress-develop"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "WordPress 4.1 through 4.6 security update notice",
          "url": "https://make.wordpress.org/security/2025/06/18/security-updates-will-cease-for-wordpress-versions-4-1-through-4-6/"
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
      "@id": "https://velella.sh/offing/rules/php.wordpress.end-of-life-4.1-4.6.html#faq",
      "url": "https://velella.sh/offing/rules/php.wordpress.end-of-life-4.1-4.6.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:github/wordpress/wordpress-develop?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of life as of 2025-07-31. Affected versions: vers:semver/>=4.1.0|\u003c4.7.0-0. Source: WordPress 4.1 through 4.6 security update notice (https://make.wordpress.org/security/2025/06/18/security-updates-will-cease-for-wordpress-versions-4-1-through-4-6/)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:github/wordpress/wordpress-develop?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:github/wordpress/wordpress-develop."
          }
        }
      ]
    }
  ]
}
</script>
