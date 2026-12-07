---
title: "Azure Database for MySQL flexible server 8.0 reaches the end of standard support — dates, impact, migration"
description: "Azure Database for MySQL flexible server lists 2027-01-31 as the standard support boundary for 8.0."
layout: doc
permalink: "/rules/database.managed.azure-database-mysql.8.0.0.standard.html"
canonical_url: "https://velella.sh/offing/rules/database.managed.azure-database-mysql.8.0.0.standard.html"
image: "/assets/og/database.managed.azure-database-mysql.8.0.0.standard.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/database.managed.azure-database-mysql.8.0.0.standard.json"
---

# Azure Database for MySQL flexible server 8.0 reaches the end of standard support

**Scheduled end of life** as of 2027-01-31. Source: [Azure Database for MySQL flexible server calendar, 8.0: standard support](https://learn.microsoft.com/en-us/azure/mysql/flexible-server/concepts-supported-versions).

Check a version:

```bash
offing check pkg:generic/azure-database-mysql
```

Azure Database for MySQL flexible server lists 2027-01-31 as the standard support boundary for 8.0.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Scheduled end of life |
| Severity | low |
| Ecosystem | `database` |
| Component | `pkg:generic/azure-database-mysql` |
| Affected versions | `vers:semver/>=8.0.0\|<8.1.0` |
| Date from the source | 2027-01-31 |
| Evidence last seen | 2026-12-05 |
| Reviewed | 2026-12-06 by gemini-agent, drafted by the `managed-azure-database` importer |
| Review due | 2027-03-06 (90 days after the last review) |
| Rule ID | `database.managed.azure-database-mysql.8.0.0.standard` |

## Sources

- [Azure Database for MySQL flexible server calendar, 8.0: standard support](https://learn.microsoft.com/en-us/azure/mysql/flexible-server/concepts-supported-versions) (accessed 2026-12-06)

## Detected by

The `database` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [Azure Database for MySQL flexible server 5.7 reaches the end of extended support](database.managed.azure-database-mysql.5.7.0.extended.html)
- [Azure Database for MySQL flexible server 8.0 reaches the end of extended support](database.managed.azure-database-mysql.8.0.0.extended.html)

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

This page is generated from [`registry/database.json`](https://github.com/velella-sh/offing/blob/main/registry/database.json), rule `database.managed.azure-database-mysql.8.0.0.standard`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/database.managed.azure-database-mysql.8.0.0.standard.html",
      "url": "https://velella.sh/offing/rules/database.managed.azure-database-mysql.8.0.0.standard.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/database.managed.azure-database-mysql.8.0.0.standard.html",
      "headline": "Azure Database for MySQL flexible server 8.0 reaches the end of standard support — dates, impact, migration",
      "description": "Azure Database for MySQL flexible server lists 2027-01-31 as the standard support boundary for 8.0.",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "scheduled-end-of-life",
        "database",
        "low"
      ],
      "about": {
        "@type": "Thing",
        "name": "Azure Database for MySQL flexible server 8.0 reaches the end of standard support",
        "identifier": "pkg:generic/azure-database-mysql"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Azure Database for MySQL flexible server calendar, 8.0: standard support",
          "url": "https://learn.microsoft.com/en-us/azure/mysql/flexible-server/concepts-supported-versions"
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
      "@id": "https://velella.sh/offing/rules/database.managed.azure-database-mysql.8.0.0.standard.html#faq",
      "url": "https://velella.sh/offing/rules/database.managed.azure-database-mysql.8.0.0.standard.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:generic/azure-database-mysql?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Scheduled end of life as of 2027-01-31. Affected versions: vers:semver/>=8.0.0|\u003c8.1.0. Source: Azure Database for MySQL flexible server calendar, 8.0: standard support (https://learn.microsoft.com/en-us/azure/mysql/flexible-server/concepts-supported-versions)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:generic/azure-database-mysql?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:generic/azure-database-mysql."
          }
        }
      ]
    }
  ]
}
</script>
