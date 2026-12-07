---
title: "Amazon Aurora PostgreSQL 16 reaches the end of standard support — dates, impact, migration"
description: "Amazon Aurora PostgreSQL lists 2029-02-28 as the standard support boundary for 16."
layout: doc
permalink: "/rules/database.managed.aws-aurora.postgresql.16.standard.html"
canonical_url: "https://velella.sh/offing/rules/database.managed.aws-aurora.postgresql.16.standard.html"
image: "/assets/og/database.managed.aws-aurora.postgresql.16.standard.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/database.managed.aws-aurora.postgresql.16.standard.json"
---

# Amazon Aurora PostgreSQL 16 reaches the end of standard support

**Scheduled end of life** as of 2029-02-28. Replacement: Plan an upgrade to Amazon Aurora PostgreSQL 17.. Source: [Amazon Aurora PostgreSQL calendar, 16: standard support](https://docs.aws.amazon.com/AmazonRDS/latest/AuroraPostgreSQLReleaseNotes/aurorapostgresql-release-calendar.html).

Check a version:

```bash
offing check pkg:generic/aws-aurora/postgresql
```

Amazon Aurora PostgreSQL lists 2029-02-28 as the standard support boundary for 16.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Scheduled end of life |
| Severity | low |
| Ecosystem | `database` |
| Component | `pkg:generic/aws-aurora/postgresql` |
| Affected versions | `vers:intdot/>=16\|<17` |
| Date from the source | 2029-02-28 |
| Replacement | Plan an upgrade to Amazon Aurora PostgreSQL 17. |
| Evidence last seen | 2026-12-05 |
| Reviewed | 2026-12-06 by gemini-agent, drafted by the `managed-aws-database` importer |
| Review due | 2027-03-06 (90 days after the last review) |
| Rule ID | `database.managed.aws-aurora.postgresql.16.standard` |

## Sources

- [Amazon Aurora PostgreSQL calendar, 16: standard support](https://docs.aws.amazon.com/AmazonRDS/latest/AuroraPostgreSQLReleaseNotes/aurorapostgresql-release-calendar.html) (accessed 2026-12-06)

## Detected by

The `database` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [Amazon Aurora PostgreSQL 11.21 reaches the end of standard support](database.managed.aws-aurora.postgresql.11.21.standard.html)
- [Amazon Aurora PostgreSQL 11.9 reaches the end of standard support](database.managed.aws-aurora.postgresql.11.9.standard.html)
- [Amazon Aurora PostgreSQL 12.22 reaches the end of standard support](database.managed.aws-aurora.postgresql.12.22.standard.html)
- [Amazon Aurora PostgreSQL 12.9 reaches the end of standard support](database.managed.aws-aurora.postgresql.12.9.standard.html)
- [Amazon Aurora PostgreSQL 13.23 reaches the end of standard support](database.managed.aws-aurora.postgresql.13.23.standard.html)
- [Amazon Aurora PostgreSQL 13.9 reaches the end of standard support](database.managed.aws-aurora.postgresql.13.9.standard.html)
- [Amazon Aurora PostgreSQL 14.17 reaches the end of standard support](database.managed.aws-aurora.postgresql.14.17.standard.html)
- [Amazon Aurora PostgreSQL 14.18 reaches the end of standard support](database.managed.aws-aurora.postgresql.14.18.standard.html)
- [Amazon Aurora PostgreSQL 14.19 reaches the end of standard support](database.managed.aws-aurora.postgresql.14.19.standard.html)
- [Amazon Aurora PostgreSQL 14.20 reaches the end of standard support](database.managed.aws-aurora.postgresql.14.20.standard.html)
- [Amazon Aurora PostgreSQL 14.22 reaches the end of standard support](database.managed.aws-aurora.postgresql.14.22.standard.html)
- [Amazon Aurora PostgreSQL 14.23 reaches the end of standard support](database.managed.aws-aurora.postgresql.14.23.standard.html)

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

This page is generated from [`registry/database.json`](https://github.com/velella-sh/offing/blob/main/registry/database.json), rule `database.managed.aws-aurora.postgresql.16.standard`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/database.managed.aws-aurora.postgresql.16.standard.html",
      "url": "https://velella.sh/offing/rules/database.managed.aws-aurora.postgresql.16.standard.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/database.managed.aws-aurora.postgresql.16.standard.html",
      "headline": "Amazon Aurora PostgreSQL 16 reaches the end of standard support — dates, impact, migration",
      "description": "Amazon Aurora PostgreSQL lists 2029-02-28 as the standard support boundary for 16.",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "scheduled-end-of-life",
        "database",
        "low"
      ],
      "about": {
        "@type": "Thing",
        "name": "Amazon Aurora PostgreSQL 16 reaches the end of standard support",
        "identifier": "pkg:generic/aws-aurora/postgresql"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Amazon Aurora PostgreSQL calendar, 16: standard support",
          "url": "https://docs.aws.amazon.com/AmazonRDS/latest/AuroraPostgreSQLReleaseNotes/aurorapostgresql-release-calendar.html"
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
      "@id": "https://velella.sh/offing/rules/database.managed.aws-aurora.postgresql.16.standard.html#faq",
      "url": "https://velella.sh/offing/rules/database.managed.aws-aurora.postgresql.16.standard.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:generic/aws-aurora/postgresql?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Scheduled end of life as of 2029-02-28. Affected versions: vers:intdot/>=16|\u003c17. Source: Amazon Aurora PostgreSQL calendar, 16: standard support (https://docs.aws.amazon.com/AmazonRDS/latest/AuroraPostgreSQLReleaseNotes/aurorapostgresql-release-calendar.html)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:generic/aws-aurora/postgresql?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Plan an upgrade to Amazon Aurora PostgreSQL 17."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:generic/aws-aurora/postgresql?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:generic/aws-aurora/postgresql."
          }
        }
      ]
    }
  ]
}
</script>
