---
title: "PostgreSQL image release line 17 reaches end of life on 2029-11-08 — dates, impact, migration"
description: "The PostgreSQL versioning policy lists 2029-11-08 as the final release date for major version 17, which the official postgres image tags follow."
layout: doc
permalink: "/rules/container.postgres.eol-17.html"
canonical_url: "https://velella.sh/offing/rules/container.postgres.eol-17.html"
image: "/assets/og/container.postgres.eol-17.svg"
review_date: "2026-12-05"
last_modified_at: "2026-12-05"
json_twin: "/rules/container.postgres.eol-17.json"
---

# PostgreSQL image release line 17 reaches end of life on 2029-11-08

**Scheduled end of life** as of 2029-11-08. Source: [PostgreSQL versioning policy](https://www.postgresql.org/support/versioning/).

Check a version:

```bash
offing check pkg:docker/library/postgres
```

The PostgreSQL versioning policy lists 2029-11-08 as the final release date for major version 17, which the official postgres image tags follow.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Scheduled end of life |
| Severity | low |
| Ecosystem | `container` |
| Component | `pkg:docker/library/postgres` |
| Affected versions | `vers:semver/>=17.0.0\|<18.0.0` |
| Date from the source | 2029-11-08 |
| Evidence last seen | 2026-12-05 |
| Reviewed | 2026-12-05 by claude-agent |
| Review due | 2027-12-05 (365 days after the last review) |
| Rule ID | `container.postgres.eol-17` |

## Sources

- [PostgreSQL versioning policy](https://www.postgresql.org/support/versioning/) (accessed 2026-12-05)

## Detected by

The [`container`](../detectors/container.md) detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [PostgreSQL image major versions 13 and older are end-of-life](container.postgres.eol-13-and-older.html)
- [PostgreSQL image release line 14 reaches end-of-life on 2026-11-12](container.postgres.eol-14-and-older.html)
- [PostgreSQL image release line 15 reaches end of life on 2027-11-11](container.postgres.eol-15.html)
- [PostgreSQL image release line 16 reaches end of life on 2028-11-09](container.postgres.eol-16.html)
- [PostgreSQL image release line 18 reaches end of life on 2030-11-14](container.postgres.eol-18.html)
- [PostgreSQL image release line 19 reaches end of life on 2031-11-19](container.postgres.eol-19.html)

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

This page is generated from [`registry/container.json`](https://github.com/velella-sh/offing/blob/main/registry/container.json), rule `container.postgres.eol-17`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/container.postgres.eol-17.html",
      "url": "https://velella.sh/offing/rules/container.postgres.eol-17.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/container.postgres.eol-17.html",
      "headline": "PostgreSQL image release line 17 reaches end of life on 2029-11-08 — dates, impact, migration",
      "description": "The PostgreSQL versioning policy lists 2029-11-08 as the final release date for major version 17, which the official postgres image tags follow.",
      "inLanguage": "en",
      "dateModified": "2026-12-05",
      "keywords": [
        "scheduled-end-of-life",
        "container",
        "low"
      ],
      "about": {
        "@type": "Thing",
        "name": "PostgreSQL image release line 17 reaches end of life on 2029-11-08",
        "identifier": "pkg:docker/library/postgres"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "PostgreSQL versioning policy",
          "url": "https://www.postgresql.org/support/versioning/"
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
      "@id": "https://velella.sh/offing/rules/container.postgres.eol-17.html#faq",
      "url": "https://velella.sh/offing/rules/container.postgres.eol-17.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:docker/library/postgres?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Scheduled end of life as of 2029-11-08. Affected versions: vers:semver/>=17.0.0|\u003c18.0.0. Source: PostgreSQL versioning policy (https://www.postgresql.org/support/versioning/)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:docker/library/postgres?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:docker/library/postgres."
          }
        }
      ]
    }
  ]
}
</script>
