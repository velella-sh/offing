---
title: "php official image release line 7.4 has ended — dates, impact, migration"
description: "The vendor marks the product release used by these tags as end-of-life on 2022-11-28. Docker Official Images declares the affected tags at the recorded commit."
layout: doc
permalink: "/rules/container.php.tags-7.4.html"
canonical_url: "https://velella.sh/offing/rules/container.php.tags-7.4.html"
image: "/assets/og/container.php.tags-7.4.svg"
review_date: "2026-12-05"
last_modified_at: "2026-12-05"
json_twin: "/rules/container.php.tags-7.4.json"
---

# php official image release line 7.4 has ended

**End of life** as of 2022-11-28. Source: [PHP unsupported branches](https://www.php.net/eol.php).

Check a version:

```bash
offing check pkg:docker/library/php
```

The vendor marks the product release used by these tags as end-of-life on 2022-11-28. Docker Official Images declares the affected tags at the recorded commit.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of life |
| Severity | high |
| Ecosystem | `container` |
| Component | `pkg:docker/library/php` |
| Affected versions | `vers:semver/7.4-alpine\|7.4-alpine3.15\|7.4-alpine3.16\|7.4-apache\|7.4-apache-bullseye\|7.4-apache-buster\|7.4-bullseye\|7.4-buster\|7.4-cli\|7.4-cli-alpine\|7.4-cli-alpine3.15\|7.4-cli-alpine3.16\|7.4-cli-bullseye\|7.4-cli-buster\|7.4-fpm\|7.4-fpm-alpine\|7.4-fpm-alpine3.15\|7.4-fpm-alpine3.16\|7.4-fpm-bullseye\|7.4-fpm-buster\|7.4-zts\|7.4-zts-alpine\|7.4-zts-alpine3.15\|7.4-zts-alpine3.16\|7.4-zts-bullseye\|7.4-zts-buster\|7.4\|7.4.33-alpine\|7.4.33-alpine3.15\|7.4.33-alpine3.16\|7.4.33-apache\|7.4.33-apache-bullseye\|7.4.33-apache-buster\|7.4.33-bullseye\|7.4.33-buster\|7.4.33-cli\|7.4.33-cli-alpine\|7.4.33-cli-alpine3.15\|7.4.33-cli-alpine3.16\|7.4.33-cli-bullseye\|7.4.33-cli-buster\|7.4.33-fpm\|7.4.33-fpm-alpine\|7.4.33-fpm-alpine3.15\|7.4.33-fpm-alpine3.16\|7.4.33-fpm-bullseye\|7.4.33-fpm-buster\|7.4.33-zts\|7.4.33-zts-alpine\|7.4.33-zts-alpine3.15\|7.4.33-zts-alpine3.16\|7.4.33-zts-bullseye\|7.4.33-zts-buster\|7.4.33` |
| Date from the source | 2022-11-28 |
| Evidence last seen | 2026-12-05 |
| Reviewed | 2026-12-05 by codex-agent |
| Review due | 2027-12-05 (365 days after the last review) |
| Rule ID | `container.php.tags-7.4` |

## Sources

- [PHP unsupported branches](https://www.php.net/eol.php) (accessed 2026-12-05)
- [Docker Official Images library/php](https://github.com/docker-library/official-images/blob/bbe1bb203650f5386cdeb78c0adbf403e1b90a15/library/php) (accessed 2026-12-05)

## Detected by

The [`container`](../detectors/container.md) detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [php official image release line 8.0 has ended](container.php.tags-8.0.html)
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

This page is generated from [`registry/container.json`](https://github.com/velella-sh/offing/blob/main/registry/container.json), rule `container.php.tags-7.4`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/container.php.tags-7.4.html",
      "url": "https://velella.sh/offing/rules/container.php.tags-7.4.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/container.php.tags-7.4.html",
      "headline": "php official image release line 7.4 has ended — dates, impact, migration",
      "description": "The vendor marks the product release used by these tags as end-of-life on 2022-11-28. Docker Official Images declares the affected tags at the recorded commit.",
      "inLanguage": "en",
      "dateModified": "2026-12-05",
      "keywords": [
        "end-of-life",
        "container",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "php official image release line 7.4 has ended",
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
          "url": "https://github.com/docker-library/official-images/blob/bbe1bb203650f5386cdeb78c0adbf403e1b90a15/library/php"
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
      "@id": "https://velella.sh/offing/rules/container.php.tags-7.4.html#faq",
      "url": "https://velella.sh/offing/rules/container.php.tags-7.4.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:docker/library/php?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of life as of 2022-11-28. Affected versions: vers:semver/7.4-alpine|7.4-alpine3.15|7.4-alpine3.16|7.4-apache|7.4-apache-bullseye|7.4-apache-buster|7.4-bullseye|7.4-buster|7.4-cli|7.4-cli-alpine|7.4-cli-alpine3.15|7.4-cli-alpine3.16|7.4-cli-bullseye|7.4-cli-buster|7.4-fpm|7.4-fpm-alpine|7.4-fpm-alpine3.15|7.4-fpm-alpine3.16|7.4-fpm-bullseye|7.4-fpm-buster|7.4-zts|7.4-zts-alpine|7.4-zts-alpine3.15|7.4-zts-alpine3.16|7.4-zts-bullseye|7.4-zts-buster|7.4|7.4.33-alpine|7.4.33-alpine3.15|7.4.33-alpine3.16|7.4.33-apache|7.4.33-apache-bullseye|7.4.33-apache-buster|7.4.33-bullseye|7.4.33-buster|7.4.33-cli|7.4.33-cli-alpine|7.4.33-cli-alpine3.15|7.4.33-cli-alpine3.16|7.4.33-cli-bullseye|7.4.33-cli-buster|7.4.33-fpm|7.4.33-fpm-alpine|7.4.33-fpm-alpine3.15|7.4.33-fpm-alpine3.16|7.4.33-fpm-bullseye|7.4.33-fpm-buster|7.4.33-zts|7.4.33-zts-alpine|7.4.33-zts-alpine3.15|7.4.33-zts-alpine3.16|7.4.33-zts-bullseye|7.4.33-zts-buster|7.4.33. Source: PHP unsupported branches (https://www.php.net/eol.php)."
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
