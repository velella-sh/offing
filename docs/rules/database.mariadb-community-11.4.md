---
title: "MariaDB 11.4 Community maintenance end — dates, impact, migration"
description: "The MariaDB Foundation lists May 29, 2029 as the Community maintenance end for MariaDB Server 11.4. Enterprise and distribution package policies are separate."
layout: doc
permalink: "/rules/database.mariadb-community-11.4.html"
canonical_url: "https://velella.sh/offing/rules/database.mariadb-community-11.4.html"
image: "/assets/og/database.mariadb-community-11.4.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/database.mariadb-community-11.4.json"
---

# MariaDB 11.4 Community maintenance end

**Scheduled end of life** as of 2029-05-29. Source: [MariaDB Foundation Community maintenance policy](https://mariadb.org/about/).

Check a version:

```bash
offing check pkg:generic/mariadb
```

The MariaDB Foundation lists May 29, 2029 as the Community maintenance end for MariaDB Server 11.4. Enterprise and distribution package policies are separate.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Scheduled end of life |
| Severity | low |
| Ecosystem | `database` |
| Component | `pkg:generic/mariadb` |
| Affected versions | `vers:semver/>=11.4.0\|<11.5.0-0` |
| Date from the source | 2029-05-29 |
| Evidence last seen | 2026-12-06 |
| Reviewed | 2026-12-06 by claude-agent |
| Review due | 2027-03-06 (90 days after the last review) |
| Rule ID | `database.mariadb-community-11.4` |

## Sources

- [MariaDB Foundation Community maintenance policy](https://mariadb.org/about/) (accessed 2026-12-06)

## Detected by

The `database` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [MariaDB 11.8 Community binary maintenance end](database.mariadb-community-11.8.html)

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

This page is generated from [`registry/database.json`](https://github.com/velella-sh/offing/blob/main/registry/database.json), rule `database.mariadb-community-11.4`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/database.mariadb-community-11.4.html",
      "url": "https://velella.sh/offing/rules/database.mariadb-community-11.4.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/database.mariadb-community-11.4.html",
      "headline": "MariaDB 11.4 Community maintenance end — dates, impact, migration",
      "description": "The MariaDB Foundation lists May 29, 2029 as the Community maintenance end for MariaDB Server 11.4. Enterprise and distribution package policies are separate.",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "scheduled-end-of-life",
        "database",
        "low"
      ],
      "about": {
        "@type": "Thing",
        "name": "MariaDB 11.4 Community maintenance end",
        "identifier": "pkg:generic/mariadb"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "MariaDB Foundation Community maintenance policy",
          "url": "https://mariadb.org/about/"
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
      "@id": "https://velella.sh/offing/rules/database.mariadb-community-11.4.html#faq",
      "url": "https://velella.sh/offing/rules/database.mariadb-community-11.4.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:generic/mariadb?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Scheduled end of life as of 2029-05-29. Affected versions: vers:semver/>=11.4.0|\u003c11.5.0-0. Source: MariaDB Foundation Community maintenance policy (https://mariadb.org/about/)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:generic/mariadb?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:generic/mariadb."
          }
        }
      ]
    }
  ]
}
</script>
