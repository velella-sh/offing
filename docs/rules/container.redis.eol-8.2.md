---
title: "Redis image release line 8.2 reaches end of life on 2030-09-01 — dates, impact, migration"
description: "The Redis Open Source version management page lists September 1, 2030 as the EOL date for Redis 8.2. Official redis image tags follow these release lines."
layout: doc
permalink: "/rules/container.redis.eol-8.2.html"
canonical_url: "https://velella.sh/offing/rules/container.redis.eol-8.2.html"
image: "/assets/og/container.redis.eol-8.2.svg"
review_date: "2026-12-05"
last_modified_at: "2026-12-05"
json_twin: "/rules/container.redis.eol-8.2.json"
---

# Redis image release line 8.2 reaches end of life on 2030-09-01

**Scheduled end of life** as of 2030-09-01. Source: [Redis Open Source supported versions](https://redis.io/docs/latest/operate/oss_and_stack/install/version-mgmt/).

Check a version:

```bash
offing check pkg:docker/library/redis
```

The Redis Open Source version management page lists September 1, 2030 as the EOL date for Redis 8.2. Official redis image tags follow these release lines.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Scheduled end of life |
| Severity | low |
| Ecosystem | `container` |
| Component | `pkg:docker/library/redis` |
| Affected versions | `vers:semver/>=8.2.0\|<8.3.0` |
| Date from the source | 2030-09-01 |
| Evidence last seen | 2026-12-05 |
| Reviewed | 2026-12-05 by claude-agent |
| Review due | 2027-12-05 (365 days after the last review) |
| Rule ID | `container.redis.eol-8.2` |

## Sources

- [Redis Open Source supported versions](https://redis.io/docs/latest/operate/oss_and_stack/install/version-mgmt/) (accessed 2026-12-05)

## Detected by

The [`container`](../detectors/container.md) detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [Redis image release lines 6.0 and older are end-of-life](container.redis.eol-6.0-and-older.html)
- [Redis image release line 6.2 reaches end-of-life on 2027-04-01](container.redis.eol-6.2-and-older.html)
- [Redis image release line 7.2 reaches end of life on 2029-12-01](container.redis.eol-7.2.html)
- [Redis image release line 7.4 reaches end of life on 2029-12-01](container.redis.eol-7.4.html)
- [Redis image release line 8.0 is end-of-life](container.redis.eol-8.0.html)
- [Redis image release line 8.4 is end-of-life](container.redis.eol-8.4.html)
- [Redis image release line 8.6 is end-of-life](container.redis.eol-8.6.html)
- [Redis image release line 8.8 reaches end of life on 2027-01-29](container.redis.eol-8.8.html)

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

This page is generated from [`registry/container.json`](https://github.com/velella-sh/offing/blob/main/registry/container.json), rule `container.redis.eol-8.2`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/container.redis.eol-8.2.html",
      "url": "https://velella.sh/offing/rules/container.redis.eol-8.2.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/container.redis.eol-8.2.html",
      "headline": "Redis image release line 8.2 reaches end of life on 2030-09-01 — dates, impact, migration",
      "description": "The Redis Open Source version management page lists September 1, 2030 as the EOL date for Redis 8.2. Official redis image tags follow these release lines.",
      "inLanguage": "en",
      "dateModified": "2026-12-05",
      "keywords": [
        "scheduled-end-of-life",
        "container",
        "low"
      ],
      "about": {
        "@type": "Thing",
        "name": "Redis image release line 8.2 reaches end of life on 2030-09-01",
        "identifier": "pkg:docker/library/redis"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Redis Open Source supported versions",
          "url": "https://redis.io/docs/latest/operate/oss_and_stack/install/version-mgmt/"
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
      "@id": "https://velella.sh/offing/rules/container.redis.eol-8.2.html#faq",
      "url": "https://velella.sh/offing/rules/container.redis.eol-8.2.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:docker/library/redis?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Scheduled end of life as of 2030-09-01. Affected versions: vers:semver/>=8.2.0|\u003c8.3.0. Source: Redis Open Source supported versions (https://redis.io/docs/latest/operate/oss_and_stack/install/version-mgmt/)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:docker/library/redis?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:docker/library/redis."
          }
        }
      ]
    }
  ]
}
</script>
