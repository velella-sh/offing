---
title: "Amazon RDS for PostgreSQL 16 reaches the end of standard support — dates, impact, migration"
description: "Amazon RDS for PostgreSQL lists 2029-02-28 as the standard support boundary for 16."
layout: doc
permalink: "/rules/database.managed.aws-rds.postgres.16.standard.html"
canonical_url: "https://velella.sh/offing/rules/database.managed.aws-rds.postgres.16.standard.html"
image: "/assets/og/database.managed.aws-rds.postgres.16.standard.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/database.managed.aws-rds.postgres.16.standard.json"
---

# Amazon RDS for PostgreSQL 16 reaches the end of standard support

**Scheduled end of life** as of 2029-02-28. Replacement: Plan an upgrade to Amazon RDS for PostgreSQL 17.. Source: [Amazon RDS for PostgreSQL calendar, 16: standard support](https://docs.aws.amazon.com/AmazonRDS/latest/PostgreSQLReleaseNotes/postgresql-release-calendar.html).

Check a version:

```bash
offing check pkg:generic/aws-rds/postgres
```

Amazon RDS for PostgreSQL lists 2029-02-28 as the standard support boundary for 16.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Scheduled end of life |
| Severity | low |
| Ecosystem | `database` |
| Component | `pkg:generic/aws-rds/postgres` |
| Affected versions | `vers:intdot/>=16\|<17` |
| Date from the source | 2029-02-28 |
| Replacement | Plan an upgrade to Amazon RDS for PostgreSQL 17. |
| Evidence last seen | 2026-12-05 |
| Reviewed | 2026-12-06 by gemini-agent, drafted by the `managed-aws-database` importer |
| Review due | 2027-03-06 (90 days after the last review) |
| Rule ID | `database.managed.aws-rds.postgres.16.standard` |

## Sources

- [Amazon RDS for PostgreSQL calendar, 16: standard support](https://docs.aws.amazon.com/AmazonRDS/latest/PostgreSQLReleaseNotes/postgresql-release-calendar.html) (accessed 2026-12-06)

## Detected by

The `database` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [Amazon RDS for PostgreSQL 11.22 reaches the end of standard support](database.managed.aws-rds.postgres.11.22.standard.html)
- [Amazon RDS for PostgreSQL 11 reaches the end of extended support](database.managed.aws-rds.postgres.11.extended.html)
- [Amazon RDS for PostgreSQL 12.22 reaches the end of standard support](database.managed.aws-rds.postgres.12.22.standard.html)
- [Amazon RDS for PostgreSQL 12 reaches the end of extended support](database.managed.aws-rds.postgres.12.extended.html)
- [Amazon RDS for PostgreSQL 13.23 reaches the end of standard support](database.managed.aws-rds.postgres.13.23.standard.html)
- [Amazon RDS for PostgreSQL 13 reaches the end of extended support](database.managed.aws-rds.postgres.13.extended.html)
- [Amazon RDS for PostgreSQL 14.18 reaches the end of standard support](database.managed.aws-rds.postgres.14.18.standard.html)
- [Amazon RDS for PostgreSQL 14.19 reaches the end of standard support](database.managed.aws-rds.postgres.14.19.standard.html)
- [Amazon RDS for PostgreSQL 14.21 reaches the end of standard support](database.managed.aws-rds.postgres.14.21.standard.html)
- [Amazon RDS for PostgreSQL 14.22 reaches the end of standard support](database.managed.aws-rds.postgres.14.22.standard.html)
- [Amazon RDS for PostgreSQL 14.23 reaches the end of standard support](database.managed.aws-rds.postgres.14.23.standard.html)
- [Amazon RDS for PostgreSQL 14.24 reaches the end of standard support](database.managed.aws-rds.postgres.14.24.standard.html)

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

This page is generated from [`registry/database.json`](https://github.com/velella-sh/offing/blob/main/registry/database.json), rule `database.managed.aws-rds.postgres.16.standard`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/database.managed.aws-rds.postgres.16.standard.html",
      "url": "https://velella.sh/offing/rules/database.managed.aws-rds.postgres.16.standard.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/database.managed.aws-rds.postgres.16.standard.html",
      "headline": "Amazon RDS for PostgreSQL 16 reaches the end of standard support — dates, impact, migration",
      "description": "Amazon RDS for PostgreSQL lists 2029-02-28 as the standard support boundary for 16.",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "scheduled-end-of-life",
        "database",
        "low"
      ],
      "about": {
        "@type": "Thing",
        "name": "Amazon RDS for PostgreSQL 16 reaches the end of standard support",
        "identifier": "pkg:generic/aws-rds/postgres"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Amazon RDS for PostgreSQL calendar, 16: standard support",
          "url": "https://docs.aws.amazon.com/AmazonRDS/latest/PostgreSQLReleaseNotes/postgresql-release-calendar.html"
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
      "@id": "https://velella.sh/offing/rules/database.managed.aws-rds.postgres.16.standard.html#faq",
      "url": "https://velella.sh/offing/rules/database.managed.aws-rds.postgres.16.standard.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:generic/aws-rds/postgres?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Scheduled end of life as of 2029-02-28. Affected versions: vers:intdot/>=16|\u003c17. Source: Amazon RDS for PostgreSQL calendar, 16: standard support (https://docs.aws.amazon.com/AmazonRDS/latest/PostgreSQLReleaseNotes/postgresql-release-calendar.html)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:generic/aws-rds/postgres?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Plan an upgrade to Amazon RDS for PostgreSQL 17."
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
