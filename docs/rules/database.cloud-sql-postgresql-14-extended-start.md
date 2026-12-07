---
title: "Cloud SQL PostgreSQL 14 enters Extended Support — dates, impact, migration"
description: "Google lists February 1, 2027 as the start of Extended Support for Cloud SQL PostgreSQL 14."
layout: doc
permalink: "/rules/database.cloud-sql-postgresql-14-extended-start.html"
canonical_url: "https://velella.sh/offing/rules/database.cloud-sql-postgresql-14-extended-start.html"
image: "/assets/og/database.cloud-sql-postgresql-14-extended-start.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/database.cloud-sql-postgresql-14-extended-start.json"
---

# Cloud SQL PostgreSQL 14 enters Extended Support

**End of active support** as of 2027-02-01. Source: [Cloud SQL database version policies](https://docs.cloud.google.com/sql/docs/postgres/db-versions).

Check a version:

```bash
offing check pkg:generic/google-cloud-sql-postgresql
```

Google lists February 1, 2027 as the start of Extended Support for Cloud SQL PostgreSQL 14.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of active support |
| Severity | low |
| Ecosystem | `database` |
| Component | `pkg:generic/google-cloud-sql-postgresql` |
| Affected versions | `vers:semver/>=14.0.0\|<15.0.0` |
| Date from the source | 2027-02-01 |
| Evidence last seen | 2026-12-06 |
| Reviewed | 2026-12-06 by claude-agent |
| Review due | 2027-03-06 (90 days after the last review) |
| Rule ID | `database.cloud-sql-postgresql-14-extended-start` |

## Sources

- [Cloud SQL database version policies](https://docs.cloud.google.com/sql/docs/postgres/db-versions) (accessed 2026-12-06)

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

This page is generated from [`registry/database.json`](https://github.com/velella-sh/offing/blob/main/registry/database.json), rule `database.cloud-sql-postgresql-14-extended-start`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/database.cloud-sql-postgresql-14-extended-start.html",
      "url": "https://velella.sh/offing/rules/database.cloud-sql-postgresql-14-extended-start.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/database.cloud-sql-postgresql-14-extended-start.html",
      "headline": "Cloud SQL PostgreSQL 14 enters Extended Support — dates, impact, migration",
      "description": "Google lists February 1, 2027 as the start of Extended Support for Cloud SQL PostgreSQL 14.",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "end-of-active-support",
        "database",
        "low"
      ],
      "about": {
        "@type": "Thing",
        "name": "Cloud SQL PostgreSQL 14 enters Extended Support",
        "identifier": "pkg:generic/google-cloud-sql-postgresql"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Cloud SQL database version policies",
          "url": "https://docs.cloud.google.com/sql/docs/postgres/db-versions"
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
      "@id": "https://velella.sh/offing/rules/database.cloud-sql-postgresql-14-extended-start.html#faq",
      "url": "https://velella.sh/offing/rules/database.cloud-sql-postgresql-14-extended-start.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:generic/google-cloud-sql-postgresql?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of active support as of 2027-02-01. Affected versions: vers:semver/>=14.0.0|\u003c15.0.0. Source: Cloud SQL database version policies (https://docs.cloud.google.com/sql/docs/postgres/db-versions)."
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
