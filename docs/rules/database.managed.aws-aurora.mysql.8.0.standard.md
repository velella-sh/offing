---
title: "Amazon Aurora MySQL 8.0 reaches the end of standard support — dates, impact, migration"
description: "Amazon Aurora MySQL lists 2028-04-30 as the standard support boundary for 8.0."
layout: doc
permalink: "/rules/database.managed.aws-aurora.mysql.8.0.standard.html"
canonical_url: "https://velella.sh/offing/rules/database.managed.aws-aurora.mysql.8.0.standard.html"
image: "/assets/og/database.managed.aws-aurora.mysql.8.0.standard.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/database.managed.aws-aurora.mysql.8.0.standard.json"
---

# Amazon Aurora MySQL 8.0 reaches the end of standard support

**Scheduled end of life** as of 2028-04-30. Source: [Amazon Aurora MySQL calendar, 8.0: standard support](https://docs.aws.amazon.com/AmazonRDS/latest/AuroraMySQLReleaseNotes/AuroraMySQL.release-calendars.html).

Check a version:

```bash
offing check pkg:generic/aws-aurora/mysql
```

Amazon Aurora MySQL lists 2028-04-30 as the standard support boundary for 8.0.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Scheduled end of life |
| Severity | low |
| Ecosystem | `database` |
| Component | `pkg:generic/aws-aurora/mysql` |
| Affected versions | `vers:intdot/>=8.0\|<8.1` |
| Date from the source | 2028-04-30 |
| Evidence last seen | 2026-12-05 |
| Reviewed | 2026-12-06 by gemini-agent, drafted by the `managed-aws-database` importer |
| Review due | 2027-03-06 (90 days after the last review) |
| Rule ID | `database.managed.aws-aurora.mysql.8.0.standard` |

## Sources

- [Amazon Aurora MySQL calendar, 8.0: standard support](https://docs.aws.amazon.com/AmazonRDS/latest/AuroraMySQLReleaseNotes/AuroraMySQL.release-calendars.html) (accessed 2026-12-06)

## Detected by

The `database` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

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

This page is generated from [`registry/database.json`](https://github.com/velella-sh/offing/blob/main/registry/database.json), rule `database.managed.aws-aurora.mysql.8.0.standard`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/database.managed.aws-aurora.mysql.8.0.standard.html",
      "url": "https://velella.sh/offing/rules/database.managed.aws-aurora.mysql.8.0.standard.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/database.managed.aws-aurora.mysql.8.0.standard.html",
      "headline": "Amazon Aurora MySQL 8.0 reaches the end of standard support — dates, impact, migration",
      "description": "Amazon Aurora MySQL lists 2028-04-30 as the standard support boundary for 8.0.",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "scheduled-end-of-life",
        "database",
        "low"
      ],
      "about": {
        "@type": "Thing",
        "name": "Amazon Aurora MySQL 8.0 reaches the end of standard support",
        "identifier": "pkg:generic/aws-aurora/mysql"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Amazon Aurora MySQL calendar, 8.0: standard support",
          "url": "https://docs.aws.amazon.com/AmazonRDS/latest/AuroraMySQLReleaseNotes/AuroraMySQL.release-calendars.html"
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
      "@id": "https://velella.sh/offing/rules/database.managed.aws-aurora.mysql.8.0.standard.html#faq",
      "url": "https://velella.sh/offing/rules/database.managed.aws-aurora.mysql.8.0.standard.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:generic/aws-aurora/mysql?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Scheduled end of life as of 2028-04-30. Affected versions: vers:intdot/>=8.0|\u003c8.1. Source: Amazon Aurora MySQL calendar, 8.0: standard support (https://docs.aws.amazon.com/AmazonRDS/latest/AuroraMySQLReleaseNotes/AuroraMySQL.release-calendars.html)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:generic/aws-aurora/mysql?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:generic/aws-aurora/mysql."
          }
        }
      ]
    }
  ]
}
</script>
