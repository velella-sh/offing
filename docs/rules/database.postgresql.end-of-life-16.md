---
title: "PostgreSQL 16 reaches end of life on 2028-11-09 — dates, impact, migration"
description: "The PostgreSQL Global Development Group lists 2028-11-09 as the final release date for major version 16. Community bug and security fixes end after that release."
layout: doc
permalink: "/rules/database.postgresql.end-of-life-16.html"
canonical_url: "https://velella.sh/offing/rules/database.postgresql.end-of-life-16.html"
image: "/assets/og/database.postgresql.end-of-life-16.svg"
review_date: "2026-12-05"
last_modified_at: "2026-12-05"
json_twin: "/rules/database.postgresql.end-of-life-16.json"
---

# PostgreSQL 16 reaches end of life on 2028-11-09

**Scheduled end of life** as of 2028-11-09. Source: [PostgreSQL versioning policy](https://www.postgresql.org/support/versioning/).

Check a version:

```bash
offing check pkg:generic/postgresql
```

The PostgreSQL Global Development Group lists 2028-11-09 as the final release date for major version 16. Community bug and security fixes end after that release.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Scheduled end of life |
| Severity | low |
| Ecosystem | `database` |
| Component | `pkg:generic/postgresql` |
| Affected versions | `vers:semver/>=16.0.0\|<17.0.0` |
| Date from the source | 2028-11-09 |
| Evidence last seen | 2026-12-05 |
| Reviewed | 2026-12-05 by claude-agent |
| Review due | 2027-03-05 (90 days after the last review) |
| Rule ID | `database.postgresql.end-of-life-16` |

## Sources

- [PostgreSQL versioning policy](https://www.postgresql.org/support/versioning/) (accessed 2026-12-05)

## Detected by

The `database` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [PostgreSQL 10 is no longer a supported major version](database.postgresql.end-of-life-10.html)
- [PostgreSQL 11 is no longer a supported major version](database.postgresql.end-of-life-11.html)
- [PostgreSQL 12 is no longer a supported major version](database.postgresql.end-of-life-12.html)
- [PostgreSQL 13 is no longer a supported major version](database.postgresql.end-of-life-13.html)
- [PostgreSQL 14 is end-of-life](database.postgresql.end-of-life-14.html)
- [PostgreSQL 15 reaches end of life on 2027-11-11](database.postgresql.end-of-life-15.html)
- [PostgreSQL 17 reaches end of life on 2029-11-08](database.postgresql.end-of-life-17.html)
- [PostgreSQL 18 reaches end of life on 2030-11-14](database.postgresql.end-of-life-18.html)
- [PostgreSQL 19 reaches end of life on 2031-11-19](database.postgresql.end-of-life-19.html)
- [PostgreSQL 9.6 and older (6.3 to 9.6) is end-of-life](database.postgresql.end-of-life-9.6-and-older.html)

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

This page is generated from [`registry/database.json`](https://github.com/velella-sh/offing/blob/main/registry/database.json), rule `database.postgresql.end-of-life-16`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/database.postgresql.end-of-life-16.html",
      "url": "https://velella.sh/offing/rules/database.postgresql.end-of-life-16.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/database.postgresql.end-of-life-16.html",
      "headline": "PostgreSQL 16 reaches end of life on 2028-11-09 — dates, impact, migration",
      "description": "The PostgreSQL Global Development Group lists 2028-11-09 as the final release date for major version 16. Community bug and security fixes end after that release.",
      "inLanguage": "en",
      "dateModified": "2026-12-05",
      "keywords": [
        "scheduled-end-of-life",
        "database",
        "low"
      ],
      "about": {
        "@type": "Thing",
        "name": "PostgreSQL 16 reaches end of life on 2028-11-09",
        "identifier": "pkg:generic/postgresql"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "PostgreSQL versioning policy",
          "url": "https://www.postgresql.org/support/versioning/"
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
      "@id": "https://velella.sh/offing/rules/database.postgresql.end-of-life-16.html#faq",
      "url": "https://velella.sh/offing/rules/database.postgresql.end-of-life-16.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:generic/postgresql?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Scheduled end of life as of 2028-11-09. Affected versions: vers:semver/>=16.0.0|\u003c17.0.0. Source: PostgreSQL versioning policy (https://www.postgresql.org/support/versioning/)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:generic/postgresql?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:generic/postgresql."
          }
        }
      ]
    }
  ]
}
</script>
