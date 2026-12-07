---
title: "php official image release line 8.0 has ended — dates, impact, migration"
description: "The vendor marks the product release used by these tags as end-of-life on 2023-11-26. Docker Official Images declares the affected tags at the recorded commit."
layout: doc
permalink: "/rules/container.php.tags-8.0.html"
canonical_url: "https://velella.sh/offing/rules/container.php.tags-8.0.html"
image: "/assets/og/container.php.tags-8.0.svg"
review_date: "2026-12-05"
last_modified_at: "2026-12-05"
json_twin: "/rules/container.php.tags-8.0.json"
---

# php official image release line 8.0 has ended

**End of life** as of 2023-11-26. Source: [PHP unsupported branches](https://www.php.net/eol.php).

Check a version:

```bash
offing check pkg:docker/library/php
```

The vendor marks the product release used by these tags as end-of-life on 2023-11-26. Docker Official Images declares the affected tags at the recorded commit.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of life |
| Severity | high |
| Ecosystem | `container` |
| Component | `pkg:docker/library/php` |
| Affected versions | `vers:semver/8.0.30-alpine\|8.0.30-alpine3.16\|8.0.30-apache\|8.0.30-apache-bullseye\|8.0.30-apache-buster\|8.0.30-bullseye\|8.0.30-buster\|8.0.30-cli\|8.0.30-cli-alpine\|8.0.30-cli-alpine3.16\|8.0.30-cli-bullseye\|8.0.30-cli-buster\|8.0.30-fpm\|8.0.30-fpm-alpine\|8.0.30-fpm-alpine3.16\|8.0.30-fpm-bullseye\|8.0.30-fpm-buster\|8.0.30-zts\|8.0.30-zts-alpine\|8.0.30-zts-alpine3.16\|8.0.30-zts-bullseye\|8.0.30-zts-buster\|8.0.30` |
| Date from the source | 2023-11-26 |
| Evidence last seen | 2026-12-05 |
| Reviewed | 2026-12-05 by codex-agent |
| Review due | 2027-12-05 (365 days after the last review) |
| Rule ID | `container.php.tags-8.0` |

## Sources

- [PHP unsupported branches](https://www.php.net/eol.php) (accessed 2026-12-05)
- [Docker Official Images library/php](https://github.com/docker-library/official-images/blob/fcd3fe4e6fb7448031c2de6582d5966a1003b54e/library/php) (accessed 2026-12-05)

## Detected by

The [`container`](../detectors/container.md) detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [php official image release line 7.4 has ended](container.php.tags-7.4.html)
- [php official image release line 8.1 has ended](container.php.tags-8.1.html)

### Same ecosystem

- [Alpine Linux image release lines 3.20 and older are end-of-life](container.alpine.eol-3.20-and-older.html)
- [Alpine Linux image release line 3.21 is end-of-life](container.alpine.eol-3.21.html)
- [Caddy image release lines 1 and older are end-of-life](container.caddy.eol-1-and-older.html)
- [ClickHouse image release lines 26.2 and older are end-of-life](container.clickhouse.eol-26.2-and-older.html)
- [Couchbase Server image release lines 7.2 and older are end-of-life](container.couchbase.eol-7.2-and-older.html)
- [Apache CouchDB image release lines 3.3 and older are end-of-life](container.couchdb.eol-3.3-and-older.html)
- [Debian image release lines 11 and older are end-of-life](container.debian.eol-11-and-older.html)
- [Debian 12 image long-term support ends on June 30, 2028](container.debian.eol-12.html)


## Data

This page is generated from [`registry/container.json`](https://github.com/velella-sh/offing/blob/main/registry/container.json), rule `container.php.tags-8.0`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/container.php.tags-8.0.html",
      "url": "https://velella.sh/offing/rules/container.php.tags-8.0.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/container.php.tags-8.0.html",
      "headline": "php official image release line 8.0 has ended — dates, impact, migration",
      "description": "The vendor marks the product release used by these tags as end-of-life on 2023-11-26. Docker Official Images declares the affected tags at the recorded commit.",
      "inLanguage": "en",
      "dateModified": "2026-12-05",
      "keywords": [
        "end-of-life",
        "container",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "php official image release line 8.0 has ended",
        "identifier": "pkg:docker/library/php"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "PHP unsupported branches",
          "url": "https://www.php.net/eol.php"
        },
        {
          "@type": "CreativeWork",
          "name": "Docker Official Images library/php",
          "url": "https://github.com/docker-library/official-images/blob/fcd3fe4e6fb7448031c2de6582d5966a1003b54e/library/php"
        }
      ],
      "isBasedOn": "https://github.com/velella-sh/offing/blob/main/registry/container.json",
      "publisher": {
        "@type": "Organization",
        "name": "Offing",
        "url": "https://velella.sh/offing"
      }
    },
    {
      "@type": "FAQPage",
      "@id": "https://velella.sh/offing/rules/container.php.tags-8.0.html#faq",
      "url": "https://velella.sh/offing/rules/container.php.tags-8.0.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:docker/library/php?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of life as of 2023-11-26. Affected versions: vers:semver/8.0.30-alpine|8.0.30-alpine3.16|8.0.30-apache|8.0.30-apache-bullseye|8.0.30-apache-buster|8.0.30-bullseye|8.0.30-buster|8.0.30-cli|8.0.30-cli-alpine|8.0.30-cli-alpine3.16|8.0.30-cli-bullseye|8.0.30-cli-buster|8.0.30-fpm|8.0.30-fpm-alpine|8.0.30-fpm-alpine3.16|8.0.30-fpm-bullseye|8.0.30-fpm-buster|8.0.30-zts|8.0.30-zts-alpine|8.0.30-zts-alpine3.16|8.0.30-zts-bullseye|8.0.30-zts-buster|8.0.30. Source: PHP unsupported branches (https://www.php.net/eol.php)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:docker/library/php?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:docker/library/php."
          }
        }
      ]
    }
  ]
}
</script>
