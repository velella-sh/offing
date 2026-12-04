---
title: "RDS for PostgreSQL 15 Extended Support ends on 2031-02-28 — dates, impact, migration"
description: "AWS schedules paid Extended Support for enrolled PostgreSQL 15 databases from 2028-03-01 through 2031-02-28 at the major engine version level."
layout: doc
permalink: "/rules/database.aws-rds-postgres.end-of-extended-support-15.html"
canonical_url: "https://velella.sh/offing/rules/database.aws-rds-postgres.end-of-extended-support-15.html"
image: "/assets/og/database.aws-rds-postgres.end-of-extended-support-15.svg"
review_date: "2026-12-02"
last_modified_at: "2026-12-02"
json_twin: "/rules/database.aws-rds-postgres.end-of-extended-support-15.json"
---

# RDS for PostgreSQL 15 Extended Support ends on 2031-02-28

**End of extended support** as of 2031-02-28. Source: [Release calendars for Amazon RDS for PostgreSQL](https://docs.aws.amazon.com/AmazonRDS/latest/PostgreSQLReleaseNotes/postgresql-release-calendar.html).

Check a version:

```bash
offing check pkg:generic/aws-rds/postgres
```

AWS schedules paid Extended Support for enrolled PostgreSQL 15 databases from 2028-03-01 through 2031-02-28 at the major engine version level. AWS has yet to designate a PostgreSQL 15 minor release as eligible.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of extended support |
| Severity | low |
| Ecosystem | `database` |
| Component | `pkg:generic/aws-rds/postgres` |
| Affected versions | `vers:intdot/>=15\|<16` |
| Date from the source | 2031-02-28 |
| Evidence last seen | 2026-12-02 |
| Reviewed | 2026-12-02 by codex-agent |
| Review due | 2027-03-02 (90 days after the last review) |
| Rule ID | `database.aws-rds-postgres.end-of-extended-support-15` |

## Sources

- [Release calendars for Amazon RDS for PostgreSQL](https://docs.aws.amazon.com/AmazonRDS/latest/PostgreSQLReleaseNotes/postgresql-release-calendar.html) (accessed 2026-12-02)
- [Amazon RDS Extended Support with Amazon RDS](https://docs.aws.amazon.com/AmazonRDS/latest/UserGuide/extended-support.html) (accessed 2026-12-02)

## Detected by

The `database` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [RDS for PostgreSQL 10 is past end of standard support](database.aws-rds-postgres.end-of-support-10.html)
- [RDS for PostgreSQL 11 is past end of standard support](database.aws-rds-postgres.end-of-support-11.html)
- [RDS for PostgreSQL 12 is past end of standard support](database.aws-rds-postgres.end-of-support-12.html)
- [RDS for PostgreSQL 13 is past end of standard support](database.aws-rds-postgres.end-of-support-13.html)
- [RDS for PostgreSQL 9.6 is past end of standard support](database.aws-rds-postgres.end-of-support-9.6.html)
- [RDS for PostgreSQL 14 reaches end of standard support on 2027-02-28](database.aws-rds-postgres.scheduled-end-of-support-14.html)
- [RDS for PostgreSQL 15 standard support ends on 2028-02-29](database.aws-rds-postgres.scheduled-end-of-support-15.html)

### Same ecosystem

- [Aurora MySQL version 1 is past end of standard support](database.aws-aurora-mysql.end-of-support-5.6.html)
- [Aurora MySQL version 2 is past end of standard support](database.aws-aurora-mysql.end-of-support-5.7.html)
- [Aurora PostgreSQL 11 is past end of standard support](database.aws-aurora-postgresql.end-of-support-11.html)
- [Aurora PostgreSQL 12 is past end of standard support](database.aws-aurora-postgresql.end-of-support-12.html)
- [Aurora PostgreSQL 13 is past end of standard support](database.aws-aurora-postgresql.end-of-support-13.html)
- [Aurora PostgreSQL 14 reaches end of standard support on 2027-02-28](database.aws-aurora-postgresql.scheduled-end-of-support-14.html)
- [ElastiCache for Redis OSS 4 is past end of standard support](database.aws-elasticache-redis.end-of-support-4.html)
- [ElastiCache for Redis OSS 5 is past end of standard support](database.aws-elasticache-redis.end-of-support-5.html)


## Data

This page is generated from [`registry/database.json`](https://github.com/velella-sh/offing/blob/main/registry/database.json), rule `database.aws-rds-postgres.end-of-extended-support-15`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/database.aws-rds-postgres.end-of-extended-support-15.html",
      "url": "https://velella.sh/offing/rules/database.aws-rds-postgres.end-of-extended-support-15.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/database.aws-rds-postgres.end-of-extended-support-15.html",
      "headline": "RDS for PostgreSQL 15 Extended Support ends on 2031-02-28 — dates, impact, migration",
      "description": "AWS schedules paid Extended Support for enrolled PostgreSQL 15 databases from 2028-03-01 through 2031-02-28 at the major engine version level.",
      "inLanguage": "en",
      "dateModified": "2026-12-02",
      "keywords": [
        "end-of-extended-support",
        "database",
        "low"
      ],
      "about": {
        "@type": "Thing",
        "name": "RDS for PostgreSQL 15 Extended Support ends on 2031-02-28",
        "identifier": "pkg:generic/aws-rds/postgres"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Release calendars for Amazon RDS for PostgreSQL",
          "url": "https://docs.aws.amazon.com/AmazonRDS/latest/PostgreSQLReleaseNotes/postgresql-release-calendar.html"
        },
        {
          "@type": "CreativeWork",
          "name": "Amazon RDS Extended Support with Amazon RDS",
          "url": "https://docs.aws.amazon.com/AmazonRDS/latest/UserGuide/extended-support.html"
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
      "@id": "https://velella.sh/offing/rules/database.aws-rds-postgres.end-of-extended-support-15.html#faq",
      "url": "https://velella.sh/offing/rules/database.aws-rds-postgres.end-of-extended-support-15.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:generic/aws-rds/postgres?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of extended support as of 2031-02-28. Affected versions: vers:intdot/>=15|\u003c16. Source: Release calendars for Amazon RDS for PostgreSQL (https://docs.aws.amazon.com/AmazonRDS/latest/PostgreSQLReleaseNotes/postgresql-release-calendar.html)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:generic/aws-rds/postgres?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:generic/aws-rds/postgres."
          }
        }
      ]
    }
  ]
}
</script>
