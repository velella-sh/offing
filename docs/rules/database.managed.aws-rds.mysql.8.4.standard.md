---
title: "Amazon RDS for MySQL 8.4 reaches the end of standard support — dates, impact, migration"
description: "Amazon RDS for MySQL lists 2029-07-31 as the standard support boundary for 8.4."
layout: doc
permalink: "/rules/database.managed.aws-rds.mysql.8.4.standard.html"
canonical_url: "https://velella.sh/offing/rules/database.managed.aws-rds.mysql.8.4.standard.html"
image: "/assets/og/database.managed.aws-rds.mysql.8.4.standard.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/database.managed.aws-rds.mysql.8.4.standard.json"
---

# Amazon RDS for MySQL 8.4 reaches the end of standard support

**Scheduled end of life** as of 2029-07-31. Replacement: Plan an upgrade to Amazon RDS for MySQL 9.7.. Source: [Amazon RDS for MySQL calendar, 8.4: standard support](https://docs.aws.amazon.com/AmazonRDS/latest/UserGuide/MySQL.Concepts.VersionMgmt.html).

Check a version:

```bash
offing check pkg:generic/aws-rds/mysql
```

Amazon RDS for MySQL lists 2029-07-31 as the standard support boundary for 8.4.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Scheduled end of life |
| Severity | low |
| Ecosystem | `database` |
| Component | `pkg:generic/aws-rds/mysql` |
| Affected versions | `vers:intdot/>=8.4\|<8.5` |
| Date from the source | 2029-07-31 |
| Replacement | Plan an upgrade to Amazon RDS for MySQL 9.7. |
| Evidence last seen | 2026-12-05 |
| Reviewed | 2026-12-06 by gemini-agent, drafted by the `managed-aws-database` importer |
| Review due | 2027-03-06 (90 days after the last review) |
| Rule ID | `database.managed.aws-rds.mysql.8.4.standard` |

## Sources

- [Amazon RDS for MySQL calendar, 8.4: standard support](https://docs.aws.amazon.com/AmazonRDS/latest/UserGuide/MySQL.Concepts.VersionMgmt.html) (accessed 2026-12-06)

## Detected by

The `database` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [Amazon RDS for MySQL 5.7 reaches the end of extended support](database.managed.aws-rds.mysql.5.7.extended.html)
- [Amazon RDS for MySQL 8.0.46 reaches the end of standard support](database.managed.aws-rds.mysql.8.0.46.standard.html)
- [Amazon RDS for MySQL 8.0 reaches the end of extended support](database.managed.aws-rds.mysql.8.0.extended.html)
- [Amazon RDS for MySQL 8.4.10 reaches the end of standard support](database.managed.aws-rds.mysql.8.4.10.standard.html)
- [Amazon RDS for MySQL 8.4.11 reaches the end of standard support](database.managed.aws-rds.mysql.8.4.11.standard.html)
- [Amazon RDS for MySQL 8.4.13 reaches the end of standard support](database.managed.aws-rds.mysql.8.4.13.standard.html)
- [Amazon RDS for MySQL 8.4.5 reaches the end of standard support](database.managed.aws-rds.mysql.8.4.5.standard.html)
- [Amazon RDS for MySQL 8.4.6 reaches the end of standard support](database.managed.aws-rds.mysql.8.4.6.standard.html)
- [Amazon RDS for MySQL 8.4.7 reaches the end of standard support](database.managed.aws-rds.mysql.8.4.7.standard.html)
- [Amazon RDS for MySQL 8.4.8 reaches the end of standard support](database.managed.aws-rds.mysql.8.4.8.standard.html)
- [Amazon RDS for MySQL 8.4.9 reaches the end of standard support](database.managed.aws-rds.mysql.8.4.9.standard.html)
- [Amazon RDS for MySQL 8.4 reaches the end of extended support](database.managed.aws-rds.mysql.8.4.extended.html)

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

This page is generated from [`registry/database.json`](https://github.com/velella-sh/offing/blob/main/registry/database.json), rule `database.managed.aws-rds.mysql.8.4.standard`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/database.managed.aws-rds.mysql.8.4.standard.html",
      "url": "https://velella.sh/offing/rules/database.managed.aws-rds.mysql.8.4.standard.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/database.managed.aws-rds.mysql.8.4.standard.html",
      "headline": "Amazon RDS for MySQL 8.4 reaches the end of standard support — dates, impact, migration",
      "description": "Amazon RDS for MySQL lists 2029-07-31 as the standard support boundary for 8.4.",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "scheduled-end-of-life",
        "database",
        "low"
      ],
      "about": {
        "@type": "Thing",
        "name": "Amazon RDS for MySQL 8.4 reaches the end of standard support",
        "identifier": "pkg:generic/aws-rds/mysql"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Amazon RDS for MySQL calendar, 8.4: standard support",
          "url": "https://docs.aws.amazon.com/AmazonRDS/latest/UserGuide/MySQL.Concepts.VersionMgmt.html"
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
      "@id": "https://velella.sh/offing/rules/database.managed.aws-rds.mysql.8.4.standard.html#faq",
      "url": "https://velella.sh/offing/rules/database.managed.aws-rds.mysql.8.4.standard.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:generic/aws-rds/mysql?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Scheduled end of life as of 2029-07-31. Affected versions: vers:intdot/>=8.4|\u003c8.5. Source: Amazon RDS for MySQL calendar, 8.4: standard support (https://docs.aws.amazon.com/AmazonRDS/latest/UserGuide/MySQL.Concepts.VersionMgmt.html)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:generic/aws-rds/mysql?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Plan an upgrade to Amazon RDS for MySQL 9.7."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:generic/aws-rds/mysql?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:generic/aws-rds/mysql."
          }
        }
      ]
    }
  ]
}
</script>
