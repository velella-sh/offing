---
title: "php official image release line 8.1 has ended — dates, impact, migration"
description: "The vendor marks the product release used by these tags as end-of-life on 2025-12-31. Docker Official Images declares the affected tags at the recorded commit."
layout: doc
permalink: "/rules/container.php.tags-8.1.html"
canonical_url: "https://velella.sh/offing/rules/container.php.tags-8.1.html"
image: "/assets/og/container.php.tags-8.1.svg"
review_date: "2026-12-05"
last_modified_at: "2026-12-05"
json_twin: "/rules/container.php.tags-8.1.json"
---

# php official image release line 8.1 has ended

**End of life** as of 2025-12-31. Source: [PHP unsupported branches](https://www.php.net/eol.php).

Check a version:

```bash
offing check pkg:docker/library/php
```

The vendor marks the product release used by these tags as end-of-life on 2025-12-31. Docker Official Images declares the affected tags at the recorded commit.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of life |
| Severity | high |
| Ecosystem | `container` |
| Component | `pkg:docker/library/php` |
| Affected versions | `vers:semver/8.1-alpine\|8.1-alpine3.21\|8.1-alpine3.22\|8.1-apache\|8.1-apache-bookworm\|8.1-apache-trixie\|8.1-bookworm\|8.1-cli\|8.1-cli-alpine\|8.1-cli-alpine3.21\|8.1-cli-alpine3.22\|8.1-cli-bookworm\|8.1-cli-trixie\|8.1-fpm\|8.1-fpm-alpine\|8.1-fpm-alpine3.21\|8.1-fpm-alpine3.22\|8.1-fpm-bookworm\|8.1-fpm-trixie\|8.1-trixie\|8.1-zts\|8.1-zts-alpine\|8.1-zts-alpine3.21\|8.1-zts-alpine3.22\|8.1-zts-bookworm\|8.1-zts-trixie\|8.1\|8.1.34-alpine\|8.1.34-alpine3.21\|8.1.34-alpine3.22\|8.1.34-apache\|8.1.34-apache-bookworm\|8.1.34-apache-trixie\|8.1.34-bookworm\|8.1.34-cli\|8.1.34-cli-alpine\|8.1.34-cli-alpine3.21\|8.1.34-cli-alpine3.22\|8.1.34-cli-bookworm\|8.1.34-cli-trixie\|8.1.34-fpm\|8.1.34-fpm-alpine\|8.1.34-fpm-alpine3.21\|8.1.34-fpm-alpine3.22\|8.1.34-fpm-bookworm\|8.1.34-fpm-trixie\|8.1.34-trixie\|8.1.34-zts\|8.1.34-zts-alpine\|8.1.34-zts-alpine3.21\|8.1.34-zts-alpine3.22\|8.1.34-zts-bookworm\|8.1.34-zts-trixie\|8.1.34` |
| Date from the source | 2025-12-31 |
| Evidence last seen | 2026-12-05 |
| Reviewed | 2026-12-05 by codex-agent |
| Review due | 2027-12-05 (365 days after the last review) |
| Rule ID | `container.php.tags-8.1` |

## Sources

- [PHP unsupported branches](https://www.php.net/eol.php) (accessed 2026-12-05)
- [Docker Official Images library/php](https://github.com/docker-library/official-images/blob/f9e6cd79fab8a5c8902dd675b80968c711138f77/library/php) (accessed 2026-12-05)

## Detected by

The [`container`](../detectors/container.md) detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [php official image release line 7.4 has ended](container.php.tags-7.4.html)
- [php official image release line 8.0 has ended](container.php.tags-8.0.html)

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

This page is generated from [`registry/container.json`](https://github.com/velella-sh/offing/blob/main/registry/container.json), rule `container.php.tags-8.1`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/container.php.tags-8.1.html",
      "url": "https://velella.sh/offing/rules/container.php.tags-8.1.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/container.php.tags-8.1.html",
      "headline": "php official image release line 8.1 has ended — dates, impact, migration",
      "description": "The vendor marks the product release used by these tags as end-of-life on 2025-12-31. Docker Official Images declares the affected tags at the recorded commit.",
      "inLanguage": "en",
      "dateModified": "2026-12-05",
      "keywords": [
        "end-of-life",
        "container",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "php official image release line 8.1 has ended",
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
          "url": "https://github.com/docker-library/official-images/blob/f9e6cd79fab8a5c8902dd675b80968c711138f77/library/php"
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
      "@id": "https://velella.sh/offing/rules/container.php.tags-8.1.html#faq",
      "url": "https://velella.sh/offing/rules/container.php.tags-8.1.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:docker/library/php?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of life as of 2025-12-31. Affected versions: vers:semver/8.1-alpine|8.1-alpine3.21|8.1-alpine3.22|8.1-apache|8.1-apache-bookworm|8.1-apache-trixie|8.1-bookworm|8.1-cli|8.1-cli-alpine|8.1-cli-alpine3.21|8.1-cli-alpine3.22|8.1-cli-bookworm|8.1-cli-trixie|8.1-fpm|8.1-fpm-alpine|8.1-fpm-alpine3.21|8.1-fpm-alpine3.22|8.1-fpm-bookworm|8.1-fpm-trixie|8.1-trixie|8.1-zts|8.1-zts-alpine|8.1-zts-alpine3.21|8.1-zts-alpine3.22|8.1-zts-bookworm|8.1-zts-trixie|8.1|8.1.34-alpine|8.1.34-alpine3.21|8.1.34-alpine3.22|8.1.34-apache|8.1.34-apache-bookworm|8.1.34-apache-trixie|8.1.34-bookworm|8.1.34-cli|8.1.34-cli-alpine|8.1.34-cli-alpine3.21|8.1.34-cli-alpine3.22|8.1.34-cli-bookworm|8.1.34-cli-trixie|8.1.34-fpm|8.1.34-fpm-alpine|8.1.34-fpm-alpine3.21|8.1.34-fpm-alpine3.22|8.1.34-fpm-bookworm|8.1.34-fpm-trixie|8.1.34-trixie|8.1.34-zts|8.1.34-zts-alpine|8.1.34-zts-alpine3.21|8.1.34-zts-alpine3.22|8.1.34-zts-bookworm|8.1.34-zts-trixie|8.1.34. Source: PHP unsupported branches (https://www.php.net/eol.php)."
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
