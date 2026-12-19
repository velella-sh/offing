---
title: "Redis 8.2 reaches end of life on 2030-09-01 — dates, impact, migration"
description: "The Redis Open Source version management page lists September 1, 2030 as the EOL date for Redis 8.2."
layout: doc
permalink: "/rules/database.redis.end-of-life-8.2.html"
canonical_url: "https://velella.sh/offing/rules/database.redis.end-of-life-8.2.html"
image: "/assets/og/database.redis.end-of-life-8.2.svg"
review_date: "2026-12-09"
last_modified_at: "2026-12-09"
json_twin: "/rules/database.redis.end-of-life-8.2.json"
---

# Redis 8.2 reaches end of life on 2030-09-01

**Scheduled end of life** as of 2030-09-01. Replacement: Redis 8.8. Source: [Redis Open Source supported versions](https://redis.io/docs/latest/operate/oss_and_stack/install/version-mgmt/).

Check a version:

```bash
offing check pkg:github/redis/redis
```

The Redis Open Source version management page lists September 1, 2030 as the EOL date for Redis 8.2.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Scheduled end of life |
| Severity | low |
| Ecosystem | `database` |
| Component | `pkg:github/redis/redis` |
| Affected versions | `vers:semver/>=8.2.0\|<8.3.0` |
| Date from the source | 2030-09-01 |
| Replacement | Redis 8.8 |
| Evidence last seen | 2026-12-05 |
| Reviewed | 2026-12-09 by ebb-gates@16 |
| Review due | 2027-03-09 (90 days after the last review) |
| Rule ID | `database.redis.end-of-life-8.2` |

## Sources

- [Redis Open Source supported versions](https://redis.io/docs/latest/operate/oss_and_stack/install/version-mgmt/) (accessed 2026-12-09)

## Detected by

The `database` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [Redis 5.0 is end-of-life](database.redis.end-of-life-5.0.html)
- [Redis 6.0 is end-of-life](database.redis.end-of-life-6.0.html)
- [Redis 6.2 reaches end of life on 2027-04-01](database.redis.end-of-life-6.2.html)
- [Redis 7.0 is end-of-life](database.redis.end-of-life-7.0.html)
- [Redis 7.2 reaches end of life on 2029-12-01](database.redis.end-of-life-7.2.html)
- [Redis 7.4 reaches end of life on 2029-12-01](database.redis.end-of-life-7.4.html)
- [Redis 8.0 is end-of-life](database.redis.end-of-life-8.0.html)
- [Redis 8.4 is end-of-life](database.redis.end-of-life-8.4.html)
- [Redis 8.6 is end-of-life](database.redis.end-of-life-8.6.html)
- [Redis 8.8 reaches end of life on 2027-01-29](database.redis.end-of-life-8.8.html)

### Same ecosystem

- [Aurora PostgreSQL 15.10 Extended Support end](database.aurora-15-extended.html)
- [Aurora PostgreSQL 15 standard support boundary](database.aurora-15-standard.html)
- [Aurora MySQL version 1 is past end of standard support](database.aws-aurora-mysql.end-of-support-5.6.html)
- [Aurora MySQL version 2 is past end of standard support](database.aws-aurora-mysql.end-of-support-5.7.html)
- [Aurora PostgreSQL 11 is past end of standard support](database.aws-aurora-postgresql.end-of-support-11.html)
- [Aurora PostgreSQL 12 is past end of standard support](database.aws-aurora-postgresql.end-of-support-12.html)
- [Aurora PostgreSQL 13 is past end of standard support](database.aws-aurora-postgresql.end-of-support-13.html)
- [Aurora PostgreSQL 14 reaches end of standard support on 2027-02-28](database.aws-aurora-postgresql.scheduled-end-of-support-14.html)


## Data

This page is generated from [`registry/database.json`](https://github.com/velella-sh/offing/blob/main/registry/database.json), rule `database.redis.end-of-life-8.2`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/database.redis.end-of-life-8.2.html",
      "url": "https://velella.sh/offing/rules/database.redis.end-of-life-8.2.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/database.redis.end-of-life-8.2.html",
      "headline": "Redis 8.2 reaches end of life on 2030-09-01 — dates, impact, migration",
      "description": "The Redis Open Source version management page lists September 1, 2030 as the EOL date for Redis 8.2.",
      "inLanguage": "en",
      "dateModified": "2026-12-09",
      "keywords": [
        "scheduled-end-of-life",
        "database",
        "low"
      ],
      "about": {
        "@type": "Thing",
        "name": "Redis 8.2 reaches end of life on 2030-09-01",
        "identifier": "pkg:github/redis/redis"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Redis Open Source supported versions",
          "url": "https://redis.io/docs/latest/operate/oss_and_stack/install/version-mgmt/"
        }
      ],
      "isBasedOn": "https://github.com/velella-sh/offing/blob/main/registry/database.json",
      "publisher": {
        "@type": "Organization",
        "name": "Offing",
        "url": "https://velella.sh/offing"
      }
    },
    {
      "@type": "FAQPage",
      "@id": "https://velella.sh/offing/rules/database.redis.end-of-life-8.2.html#faq",
      "url": "https://velella.sh/offing/rules/database.redis.end-of-life-8.2.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:github/redis/redis?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Scheduled end of life as of 2030-09-01. Affected versions: vers:semver/>=8.2.0|\u003c8.3.0. Source: Redis Open Source supported versions (https://redis.io/docs/latest/operate/oss_and_stack/install/version-mgmt/)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:github/redis/redis?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Redis 8.8"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:github/redis/redis?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:github/redis/redis."
          }
        }
      ]
    }
  ]
}
</script>
