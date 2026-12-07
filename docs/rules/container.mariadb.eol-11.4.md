---
title: "MariaDB 11.4 image release line reaches end of life on 2029-05-29 — dates, impact, migration"
description: "The MariaDB Foundation maintenance policy lists 2029-05-29 as the community end of life for MariaDB 11.4."
layout: doc
permalink: "/rules/container.mariadb.eol-11.4.html"
canonical_url: "https://velella.sh/offing/rules/container.mariadb.eol-11.4.html"
image: "/assets/og/container.mariadb.eol-11.4.svg"
review_date: "2026-12-05"
last_modified_at: "2026-12-05"
json_twin: "/rules/container.mariadb.eol-11.4.json"
---

# MariaDB 11.4 image release line reaches end of life on 2029-05-29

**Scheduled end of life** as of 2029-05-29. Source: [MariaDB Foundation maintenance policy](https://mariadb.org/about/#maintenance-policy).

Check a version:

```bash
offing check pkg:docker/library/mariadb
```

The MariaDB Foundation maintenance policy lists 2029-05-29 as the community end of life for MariaDB 11.4.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Scheduled end of life |
| Severity | low |
| Ecosystem | `container` |
| Component | `pkg:docker/library/mariadb` |
| Affected versions | `vers:semver/>=11.4.0\|<11.5.0` |
| Date from the source | 2029-05-29 |
| Evidence last seen | 2026-12-05 |
| Reviewed | 2026-12-05 by claude-agent |
| Review due | 2027-12-05 (365 days after the last review) |
| Rule ID | `container.mariadb.eol-11.4` |

## Sources

- [MariaDB Foundation maintenance policy](https://mariadb.org/about/#maintenance-policy) (accessed 2026-12-05)

## Detected by

The [`container`](../detectors/container.md) detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [MariaDB image release lines 10.10 and older are end-of-life](container.mariadb.eol-10.10-and-older.html)
- [MariaDB 10.11 image release line reaches end of life on 2028-02-16](container.mariadb.eol-10.11.html)
- [MariaDB 11.8 image release line reaches end of life on 2028-06-04](container.mariadb.eol-11.8.html)
- [MariaDB 12.3 image release line reaches end of life on 2029-06-12](container.mariadb.eol-12.3.html)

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

This page is generated from [`registry/container.json`](https://github.com/velella-sh/offing/blob/main/registry/container.json), rule `container.mariadb.eol-11.4`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/container.mariadb.eol-11.4.html",
      "url": "https://velella.sh/offing/rules/container.mariadb.eol-11.4.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/container.mariadb.eol-11.4.html",
      "headline": "MariaDB 11.4 image release line reaches end of life on 2029-05-29 — dates, impact, migration",
      "description": "The MariaDB Foundation maintenance policy lists 2029-05-29 as the community end of life for MariaDB 11.4.",
      "inLanguage": "en",
      "dateModified": "2026-12-05",
      "keywords": [
        "scheduled-end-of-life",
        "container",
        "low"
      ],
      "about": {
        "@type": "Thing",
        "name": "MariaDB 11.4 image release line reaches end of life on 2029-05-29",
        "identifier": "pkg:docker/library/mariadb"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "MariaDB Foundation maintenance policy",
          "url": "https://mariadb.org/about/#maintenance-policy"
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
      "@id": "https://velella.sh/offing/rules/container.mariadb.eol-11.4.html#faq",
      "url": "https://velella.sh/offing/rules/container.mariadb.eol-11.4.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:docker/library/mariadb?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Scheduled end of life as of 2029-05-29. Affected versions: vers:semver/>=11.4.0|\u003c11.5.0. Source: MariaDB Foundation maintenance policy (https://mariadb.org/about/#maintenance-policy)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:docker/library/mariadb?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:docker/library/mariadb."
          }
        }
      ]
    }
  ]
}
</script>
