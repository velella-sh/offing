---
title: "Cloud SQL for PostgreSQL 13 reaches deprecation — dates, impact, migration"
description: "Cloud SQL for PostgreSQL lists 2029-02-01 as the deprecation for 13."
layout: doc
permalink: "/rules/database.managed.google-cloud-sql-postgresql.13.0.0.deprecated.html"
canonical_url: "https://velella.sh/offing/rules/database.managed.google-cloud-sql-postgresql.13.0.0.deprecated.html"
image: "/assets/og/database.managed.google-cloud-sql-postgresql.13.0.0.deprecated.svg"
review_date: "2026-12-20"
last_modified_at: "2026-12-20"
json_twin: "/rules/database.managed.google-cloud-sql-postgresql.13.0.0.deprecated.json"
---

# Cloud SQL for PostgreSQL 13 reaches deprecation

**Deprecated** as of 2029-02-01. Source: [Cloud SQL for PostgreSQL calendar, 13: deprecation](https://docs.cloud.google.com/sql/docs/db-versions).

Check a version:

```bash
offing check pkg:generic/google-cloud-sql-postgresql
```

Cloud SQL for PostgreSQL lists 2029-02-01 as the deprecation for 13.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | low |
| Ecosystem | `database` |
| Component | `pkg:generic/google-cloud-sql-postgresql` |
| Affected versions | `vers:semver/>=13.0.0\|<14.0.0` |
| Date from the source | 2029-02-01 |
| Evidence last seen | 2026-12-20 |
| Reviewed | 2026-12-20 by ebb-gates@29, drafted by the `managed-google-database` importer |
| Review due | 2027-03-20 (90 days after the last review) |
| Rule ID | `database.managed.google-cloud-sql-postgresql.13.0.0.deprecated` |

## Sources

- [Cloud SQL for PostgreSQL calendar, 13: deprecation](https://docs.cloud.google.com/sql/docs/db-versions) (accessed 2026-12-20)

## Detected by

The `database` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [Cloud SQL for PostgreSQL 10 reaches deprecation](database.managed.google-cloud-sql-postgresql.10.0.0.deprecated.html)
- [Cloud SQL for PostgreSQL 11 reaches deprecation](database.managed.google-cloud-sql-postgresql.11.0.0.deprecated.html)
- [Cloud SQL for PostgreSQL 12 reaches deprecation](database.managed.google-cloud-sql-postgresql.12.0.0.deprecated.html)
- [Cloud SQL for PostgreSQL 15 reaches deprecation](database.managed.google-cloud-sql-postgresql.15.0.0.deprecated.html)
- [Cloud SQL for PostgreSQL 16 reaches deprecation](database.managed.google-cloud-sql-postgresql.16.0.0.deprecated.html)
- [Cloud SQL for PostgreSQL 17 reaches deprecation](database.managed.google-cloud-sql-postgresql.17.0.0.deprecated.html)
- [Cloud SQL for PostgreSQL 9.6 reaches deprecation](database.managed.google-cloud-sql-postgresql.9.6.0.deprecated.html)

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

This page is generated from [`registry/database.json`](https://github.com/velella-sh/offing/blob/main/registry/database.json), rule `database.managed.google-cloud-sql-postgresql.13.0.0.deprecated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/database.managed.google-cloud-sql-postgresql.13.0.0.deprecated.html",
      "url": "https://velella.sh/offing/rules/database.managed.google-cloud-sql-postgresql.13.0.0.deprecated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/database.managed.google-cloud-sql-postgresql.13.0.0.deprecated.html",
      "headline": "Cloud SQL for PostgreSQL 13 reaches deprecation — dates, impact, migration",
      "description": "Cloud SQL for PostgreSQL lists 2029-02-01 as the deprecation for 13.",
      "inLanguage": "en",
      "dateModified": "2026-12-20",
      "keywords": [
        "deprecated",
        "database",
        "low"
      ],
      "about": {
        "@type": "Thing",
        "name": "Cloud SQL for PostgreSQL 13 reaches deprecation",
        "identifier": "pkg:generic/google-cloud-sql-postgresql"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Cloud SQL for PostgreSQL calendar, 13: deprecation",
          "url": "https://docs.cloud.google.com/sql/docs/db-versions"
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
      "@id": "https://velella.sh/offing/rules/database.managed.google-cloud-sql-postgresql.13.0.0.deprecated.html#faq",
      "url": "https://velella.sh/offing/rules/database.managed.google-cloud-sql-postgresql.13.0.0.deprecated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:generic/google-cloud-sql-postgresql?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated as of 2029-02-01. Affected versions: vers:semver/>=13.0.0|\u003c14.0.0. Source: Cloud SQL for PostgreSQL calendar, 13: deprecation (https://docs.cloud.google.com/sql/docs/db-versions)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:generic/google-cloud-sql-postgresql?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:generic/google-cloud-sql-postgresql."
          }
        }
      ]
    }
  ]
}
</script>
