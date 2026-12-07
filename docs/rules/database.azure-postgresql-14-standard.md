---
title: "Azure PostgreSQL 14 standard support end — dates, impact, migration"
description: "Microsoft lists January 31, 2027 as the end of standard support for Azure Database for PostgreSQL Flexible Server 14."
layout: doc
permalink: "/rules/database.azure-postgresql-14-standard.html"
canonical_url: "https://velella.sh/offing/rules/database.azure-postgresql-14-standard.html"
image: "/assets/og/database.azure-postgresql-14-standard.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/database.azure-postgresql-14-standard.json"
---

# Azure PostgreSQL 14 standard support end

**Scheduled end of life** as of 2027-01-31. Source: [Azure Database for PostgreSQL version policy](https://learn.microsoft.com/en-us/azure/postgresql/configure-maintain/concepts-version-policy).

Check a version:

```bash
offing check pkg:generic/azure-database-postgresql
```

Microsoft lists January 31, 2027 as the end of standard support for Azure Database for PostgreSQL Flexible Server 14.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Scheduled end of life |
| Severity | low |
| Ecosystem | `database` |
| Component | `pkg:generic/azure-database-postgresql` |
| Affected versions | `vers:semver/>=14.0.0\|<15.0.0` |
| Date from the source | 2027-01-31 |
| Evidence last seen | 2026-12-06 |
| Reviewed | 2026-12-06 by claude-agent |
| Review due | 2027-03-06 (90 days after the last review) |
| Rule ID | `database.azure-postgresql-14-standard` |

## Sources

- [Azure Database for PostgreSQL version policy](https://learn.microsoft.com/en-us/azure/postgresql/configure-maintain/concepts-version-policy) (accessed 2026-12-06)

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

This page is generated from [`registry/database.json`](https://github.com/velella-sh/offing/blob/main/registry/database.json), rule `database.azure-postgresql-14-standard`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/database.azure-postgresql-14-standard.html",
      "url": "https://velella.sh/offing/rules/database.azure-postgresql-14-standard.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/database.azure-postgresql-14-standard.html",
      "headline": "Azure PostgreSQL 14 standard support end — dates, impact, migration",
      "description": "Microsoft lists January 31, 2027 as the end of standard support for Azure Database for PostgreSQL Flexible Server 14.",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "scheduled-end-of-life",
        "database",
        "low"
      ],
      "about": {
        "@type": "Thing",
        "name": "Azure PostgreSQL 14 standard support end",
        "identifier": "pkg:generic/azure-database-postgresql"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Azure Database for PostgreSQL version policy",
          "url": "https://learn.microsoft.com/en-us/azure/postgresql/configure-maintain/concepts-version-policy"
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
      "@id": "https://velella.sh/offing/rules/database.azure-postgresql-14-standard.html#faq",
      "url": "https://velella.sh/offing/rules/database.azure-postgresql-14-standard.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:generic/azure-database-postgresql?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Scheduled end of life as of 2027-01-31. Affected versions: vers:semver/>=14.0.0|\u003c15.0.0. Source: Azure Database for PostgreSQL version policy (https://learn.microsoft.com/en-us/azure/postgresql/configure-maintain/concepts-version-policy)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:generic/azure-database-postgresql?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:generic/azure-database-postgresql."
          }
        }
      ]
    }
  ]
}
</script>
