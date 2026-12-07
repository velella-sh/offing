---
title: "MariaDB 10.6 Community maintenance ended — dates, impact, migration"
description: "The MariaDB Foundation lists July 6, 2026 as the Community maintenance end for MariaDB Server 10.6. Distributions can have separate support policies."
layout: doc
permalink: "/rules/database.mariadb-community-10.6.html"
canonical_url: "https://velella.sh/offing/rules/database.mariadb-community-10.6.html"
image: "/assets/og/database.mariadb-community-10.6.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/database.mariadb-community-10.6.json"
---

# MariaDB 10.6 Community maintenance ended

**End of support** as of 2026-07-06. Source: [MariaDB Foundation Community maintenance policy](https://mariadb.org/about/).

Check a version:

```bash
offing check pkg:generic/mariadb
```

The MariaDB Foundation lists July 6, 2026 as the Community maintenance end for MariaDB Server 10.6. Distributions can have separate support policies.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of support |
| Severity | high |
| Ecosystem | `database` |
| Component | `pkg:generic/mariadb` |
| Affected versions | `vers:semver/>=10.6.0\|<10.7.0-0` |
| Date from the source | 2026-07-06 |
| Evidence last seen | 2026-12-06 |
| Reviewed | 2026-12-06 by claude-agent |
| Review due | 2027-03-06 (90 days after the last review) |
| Rule ID | `database.mariadb-community-10.6` |

## Sources

- [MariaDB Foundation Community maintenance policy](https://mariadb.org/about/) (accessed 2026-12-06)

## Detected by

The `database` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [MariaDB 10.11 Community maintenance end](database.mariadb-community-10.11.html)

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

This page is generated from [`registry/database.json`](https://github.com/velella-sh/offing/blob/main/registry/database.json), rule `database.mariadb-community-10.6`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/database.mariadb-community-10.6.html",
      "url": "https://velella.sh/offing/rules/database.mariadb-community-10.6.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/database.mariadb-community-10.6.html",
      "headline": "MariaDB 10.6 Community maintenance ended — dates, impact, migration",
      "description": "The MariaDB Foundation lists July 6, 2026 as the Community maintenance end for MariaDB Server 10.6. Distributions can have separate support policies.",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "end-of-support",
        "database",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "MariaDB 10.6 Community maintenance ended",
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
      "@id": "https://velella.sh/offing/rules/database.mariadb-community-10.6.html#faq",
      "url": "https://velella.sh/offing/rules/database.mariadb-community-10.6.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:generic/mariadb?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of support as of 2026-07-06. Affected versions: vers:semver/>=10.6.0|\u003c10.7.0-0. Source: MariaDB Foundation Community maintenance policy (https://mariadb.org/about/)."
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
