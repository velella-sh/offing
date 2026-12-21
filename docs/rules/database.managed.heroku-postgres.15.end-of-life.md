---
title: "Heroku Postgres 15 reaches end of life — dates, impact, migration"
description: "Heroku Postgres lists 2027-02-28 as the end of life for 15."
layout: doc
permalink: "/rules/database.managed.heroku-postgres.15.end-of-life.html"
canonical_url: "https://velella.sh/offing/rules/database.managed.heroku-postgres.15.end-of-life.html"
image: "/assets/og/database.managed.heroku-postgres.15.end-of-life.svg"
review_date: "2026-12-20"
last_modified_at: "2026-12-20"
json_twin: "/rules/database.managed.heroku-postgres.15.end-of-life.json"
---

# Heroku Postgres 15 reaches end of life

**Scheduled end of life** as of 2027-02-28. Source: [Heroku Postgres calendar, 15: end of life](https://devcenter.heroku.com/articles/heroku-postgres-version-support).

Check a version:

```bash
offing check pkg:generic/heroku-postgres
```

Heroku Postgres lists 2027-02-28 as the end of life for 15.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Scheduled end of life |
| Severity | low |
| Ecosystem | `database` |
| Component | `pkg:generic/heroku-postgres` |
| Affected versions | `vers:intdot/>=15\|<16` |
| Date from the source | 2027-02-28 |
| Evidence last seen | 2026-12-20 |
| Reviewed | 2026-12-20 by ebb-gates@29, drafted by the `managed-heroku-database` importer |
| Review due | 2027-03-20 (90 days after the last review) |
| Rule ID | `database.managed.heroku-postgres.15.end-of-life` |

## Sources

- [Heroku Postgres calendar, 15: end of life](https://devcenter.heroku.com/articles/heroku-postgres-version-support) (accessed 2026-12-20)

## Detected by

The `database` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [Heroku Postgres 13 reaches end of life](database.managed.heroku-postgres.13.end-of-life.html)
- [Heroku Postgres 14 reaches end of life](database.managed.heroku-postgres.14.end-of-life.html)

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

This page is generated from [`registry/database.json`](https://github.com/velella-sh/offing/blob/main/registry/database.json), rule `database.managed.heroku-postgres.15.end-of-life`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/database.managed.heroku-postgres.15.end-of-life.html",
      "url": "https://velella.sh/offing/rules/database.managed.heroku-postgres.15.end-of-life.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/database.managed.heroku-postgres.15.end-of-life.html",
      "headline": "Heroku Postgres 15 reaches end of life — dates, impact, migration",
      "description": "Heroku Postgres lists 2027-02-28 as the end of life for 15.",
      "inLanguage": "en",
      "dateModified": "2026-12-20",
      "keywords": [
        "scheduled-end-of-life",
        "database",
        "low"
      ],
      "about": {
        "@type": "Thing",
        "name": "Heroku Postgres 15 reaches end of life",
        "identifier": "pkg:generic/heroku-postgres"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Heroku Postgres calendar, 15: end of life",
          "url": "https://devcenter.heroku.com/articles/heroku-postgres-version-support"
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
      "@id": "https://velella.sh/offing/rules/database.managed.heroku-postgres.15.end-of-life.html#faq",
      "url": "https://velella.sh/offing/rules/database.managed.heroku-postgres.15.end-of-life.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:generic/heroku-postgres?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Scheduled end of life as of 2027-02-28. Affected versions: vers:intdot/>=15|\u003c16. Source: Heroku Postgres calendar, 15: end of life (https://devcenter.heroku.com/articles/heroku-postgres-version-support)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:generic/heroku-postgres?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:generic/heroku-postgres."
          }
        }
      ]
    }
  ]
}
</script>
