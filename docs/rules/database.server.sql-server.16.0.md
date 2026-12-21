---
title: "Microsoft SQL Server 2022 end of Extended Support for the product — dates, impact, migration"
description: "Microsoft SQL Server 2022 lifecycle publishes 2033-01-11 for the end of Extended Support for the product of Microsoft SQL Server 2022."
layout: doc
permalink: "/rules/database.server.sql-server.16.0.html"
canonical_url: "https://velella.sh/offing/rules/database.server.sql-server.16.0.html"
image: "/assets/og/database.server.sql-server.16.0.svg"
review_date: "2026-12-20"
last_modified_at: "2026-12-20"
json_twin: "/rules/database.server.sql-server.16.0.json"
---

# Microsoft SQL Server 2022 end of Extended Support for the product

**Scheduled end of life** as of 2033-01-11. Source: [Microsoft SQL Server 2022 lifecycle](https://learn.microsoft.com/en-us/lifecycle/products/sql-server-2022).

Check a version:

```bash
offing check pkg:generic/sql-server
```

Microsoft SQL Server 2022 lifecycle publishes 2033-01-11 for the end of Extended Support for the product of Microsoft SQL Server 2022.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Scheduled end of life |
| Severity | low |
| Ecosystem | `database` |
| Component | `pkg:generic/sql-server` |
| Affected versions | `vers:intdot/>=16.0\|<16.1` |
| Date from the source | 2033-01-11 |
| Evidence last seen | 2026-12-20 |
| Reviewed | 2026-12-20 by ebb-gates@32, drafted by the `server-software-database` importer |
| Review due | 2027-03-20 (90 days after the last review) |
| Rule ID | `database.server.sql-server.16.0` |

## Sources

- [Microsoft SQL Server 2022 lifecycle](https://learn.microsoft.com/en-us/lifecycle/products/sql-server-2022) (accessed 2026-12-20)
- [Microsoft SQL Server build versions](https://support.microsoft.com/en-us/servicing/sql/kb321185-download-and-install-latest-updates) (accessed 2026-12-20)

## Detected by

The `database` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [Microsoft SQL Server 2014 end of Extended Support for the product](database.server.sql-server.12.0.html)
- [Microsoft SQL Server 2016 end of Extended Support for the product](database.server.sql-server.13.0.html)
- [Microsoft SQL Server 2017 end of Extended Support for the product](database.server.sql-server.14.0.html)
- [Microsoft SQL Server 2019 end of Extended Support for the product](database.server.sql-server.15.0.html)
- [Microsoft SQL Server 2025 end of Extended Support for the product](database.server.sql-server.17.0.html)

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

This page is generated from [`registry/database.json`](https://github.com/velella-sh/offing/blob/main/registry/database.json), rule `database.server.sql-server.16.0`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/database.server.sql-server.16.0.html",
      "url": "https://velella.sh/offing/rules/database.server.sql-server.16.0.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/database.server.sql-server.16.0.html",
      "headline": "Microsoft SQL Server 2022 end of Extended Support for the product — dates, impact, migration",
      "description": "Microsoft SQL Server 2022 lifecycle publishes 2033-01-11 for the end of Extended Support for the product of Microsoft SQL Server 2022.",
      "inLanguage": "en",
      "dateModified": "2026-12-20",
      "keywords": [
        "scheduled-end-of-life",
        "database",
        "low"
      ],
      "about": {
        "@type": "Thing",
        "name": "Microsoft SQL Server 2022 end of Extended Support for the product",
        "identifier": "pkg:generic/sql-server"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Microsoft SQL Server 2022 lifecycle",
          "url": "https://learn.microsoft.com/en-us/lifecycle/products/sql-server-2022"
        },
        {
          "@type": "CreativeWork",
          "name": "Microsoft SQL Server build versions",
          "url": "https://support.microsoft.com/en-us/servicing/sql/kb321185-download-and-install-latest-updates"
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
      "@id": "https://velella.sh/offing/rules/database.server.sql-server.16.0.html#faq",
      "url": "https://velella.sh/offing/rules/database.server.sql-server.16.0.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:generic/sql-server?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Scheduled end of life as of 2033-01-11. Affected versions: vers:intdot/>=16.0|\u003c16.1. Source: Microsoft SQL Server 2022 lifecycle (https://learn.microsoft.com/en-us/lifecycle/products/sql-server-2022)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:generic/sql-server?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:generic/sql-server."
          }
        }
      ]
    }
  ]
}
</script>
